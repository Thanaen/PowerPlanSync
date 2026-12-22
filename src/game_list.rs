//! Liste des jeux installés entre le processus de suivi et la fenêtre (D20) : ce que la fenêtre
//! affiche, son envoi en trames bornées et ce qu'elle renvoie pour ajouter des jeux. La liste
//! reste en mémoire (FR-029).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::domain::{AppRule, ExecutablePath};
use crate::interface::palette::fold_for_search;
use crate::launchers::{Catalogue, IgnoredReason, InstalledGame, Launcher};
use crate::presentation::{UiAction, short_path};

/// Le plus grand message de la liste, en octets de JSON : loin de la limite du canal, dont le
/// dépassement fermerait la fenêtre (D18).
pub const MAX_PART: usize = 256 << 10;
/// Assez pour 1 000 jeux ordinaires, et bien en deçà des commandes que la file accepte.
const MAX_PARTS: usize = 32;
/// Ce qu'une trame contient en plus des jeux.
const ENVELOPE: usize = 256;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameDisplay {
    /// Désigne ce jeu dans [`GameChoice`], pour cette liste seulement.
    pub id: u32,
    pub name: String,
    pub launcher: Launcher,
    /// Chemins complets, du plus au moins plausible.
    pub files: Vec<String>,
    /// Rang du fichier à proposer. Sans lui, l'utilisateur choisit (FR-028).
    pub proposed: Option<u32>,
    /// Rang du fichier déjà suivi : le jeu est « Déjà dans la liste ».
    pub followed: Option<u32>,
}

impl GameDisplay {
    /// Le chemin abrégé d'un de ses fichiers.
    pub fn short_path(&self, file: u32) -> Option<String> {
        self.files.get(file as usize).map(|path| short_path(path))
    }

    pub fn file_name(&self, file: u32) -> Option<&str> {
        self.files.get(file as usize)?.rsplit('\\').next()
    }
}

/// Un morceau d'une liste, par ordre alphabétique d'un morceau au suivant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GamesPart {
    pub list: u32,
    pub games: Vec<GameDisplay>,
    pub last: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameChoice {
    pub game: u32,
    pub file: GameFile,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameFile {
    /// Rang dans [`GameDisplay::files`].
    Candidate(u32),
    /// **Autre fichier…** : le texte rendu par `UiCommand::EditorExecutable`.
    Other(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameList {
    pub number: u32,
    pub games: Vec<GameDisplay>,
}

/// La recherche vue par la fenêtre. Une nouvelle recherche garde la liste précédente jusqu'à la
/// suivante : à la vue de montrer l'une ou l'autre.
#[derive(Default)]
pub struct GameSearch {
    pub searching: bool,
    pub list: Option<GameList>,
    /// La liste dont tous les morceaux ne sont pas arrivés : jamais affichée.
    partial: Option<GameList>,
}

impl GameSearch {
    /// Rend l'action à envoyer au processus de suivi.
    pub fn ask(&mut self) -> UiAction {
        self.searching = true;
        UiAction::RequestGames
    }

    /// Rend vrai quand une liste vient d'être complétée.
    pub fn receive(&mut self, part: GamesPart) -> bool {
        // Une autre liste a commencé : la fin de la précédente ne viendra plus.
        let mut list = self
            .partial
            .take()
            .filter(|list| list.number == part.list)
            .unwrap_or(GameList {
                number: part.list,
                games: vec![],
            });
        list.games.extend(part.games);
        if part.last {
            self.list = Some(list);
            self.searching = false;
        } else {
            self.partial = Some(list);
        }
        part.last
    }
}

struct ListedFile {
    path: String,
    normalized: ExecutablePath,
}

struct ListedGame {
    name: String,
    launcher: Launcher,
    folder: Option<ExecutablePath>,
    files: Vec<ListedFile>,
    proposed: Option<usize>,
}

/// Les fichiers d'un jeu choisi, prêts pour une règle.
#[derive(Debug, PartialEq, Eq)]
pub struct ChosenGame {
    pub name: String,
    pub executable: ExecutablePath,
    pub alternatives: Vec<ExecutablePath>,
}

/// La liste gardée par le processus de suivi, avec les chemins sous la forme que comparent les
/// règles. Un jeu y est désigné par son rang.
#[derive(Default)]
pub struct Listing(Vec<ListedGame>);

impl ListedGame {
    /// Le fichier d'une règle ajoutée pour ce jeu par **Autre fichier…**. Le nom écarte un outil
    /// rangé dans son dossier, le dossier écarte le même jeu installé par un autre lanceur.
    fn picked_by_hand<'a>(&self, rules: &'a [AppRule]) -> Option<&'a ExecutablePath> {
        let folder = self.folder.as_ref()?;
        rules
            .iter()
            .filter(|rule| rule.label == self.name)
            .map(|rule| &rule.executable)
            .find(|file| {
                let inside = file.0.strip_prefix(folder.0.as_slice());
                inside.is_some_and(|rest| rest.first() == Some(&u16::from(b'\\')))
                    && self.files.iter().all(|known| known.normalized != **file)
            })
    }
}

impl Listing {
    /// `normalize` ouvre chaque fichier : à appeler dans le thread qui lit les lanceurs.
    pub fn new(
        mut games: Vec<InstalledGame>,
        normalize: impl Fn(&Path) -> Option<ExecutablePath>,
    ) -> Self {
        games.sort_by_cached_key(|game| {
            let folded: String = game.name.chars().map(fold_for_search).collect();
            (folded, game.name.clone())
        });
        let listed = games.into_iter().map(|game| {
            let proposed = game.proposed().map(Path::to_path_buf);
            let files: Vec<_> = game
                .candidates
                .iter()
                .filter_map(|path| Some((path, normalize(path)?)))
                .collect();
            ListedGame {
                folder: normalize(&game.directory),
                proposed: files
                    .iter()
                    .position(|(path, _)| proposed.as_ref() == Some(path)),
                files: files
                    .into_iter()
                    .map(|(path, normalized)| ListedFile {
                        path: path.to_string_lossy().into_owned(),
                        normalized,
                    })
                    .collect(),
                name: game.name,
                launcher: game.launcher,
            }
        });
        Self(listed.collect())
    }

    /// Ce que montre la fenêtre, compte tenu des logiciels déjà associés.
    pub fn display(&self, rules: &[AppRule]) -> Vec<GameDisplay> {
        // Deux jeux d'un même dossier ont les mêmes candidats : le fichier proposé pour l'un ne
        // dit rien de l'autre.
        let proposed_elsewhere = |game: usize, file: &ExecutablePath| {
            self.0.iter().enumerate().any(|(index, other)| {
                index != game
                    && other
                        .proposed
                        .is_some_and(|file_index| other.files[file_index].normalized == *file)
            })
        };
        let followed = |game: usize| {
            let ListedGame {
                files, proposed, ..
            } = &self.0[game];
            files.iter().enumerate().position(|(index, file)| {
                rules.iter().any(|rule| rule.executable == file.normalized)
                    && (*proposed == Some(index) || !proposed_elsewhere(game, &file.normalized))
            })
        };
        self.0
            .iter()
            .enumerate()
            .map(|(index, game)| {
                let mut files: Vec<_> = game.files.iter().map(|file| file.path.clone()).collect();
                let followed = followed(index).or_else(|| {
                    files.push(game.picked_by_hand(rules)?.display());
                    Some(files.len() - 1)
                });
                GameDisplay {
                    id: index as u32,
                    name: game.name.clone(),
                    launcher: game.launcher,
                    files,
                    proposed: game.proposed.map(|file| file as u32),
                    followed: followed.map(|file| file as u32),
                }
            })
            .collect()
    }

    /// `check` refuse un candidat disparu depuis la lecture ; `resolve` vérifie un autre fichier.
    pub fn choose(
        &self,
        choice: &GameChoice,
        check: impl Fn(&Path) -> bool,
        resolve: impl Fn(&str) -> Result<ExecutablePath, String>,
    ) -> Result<ChosenGame, String> {
        let game = self.0.get(choice.game as usize).ok_or(STALE_LIST)?;
        let executable = match &choice.file {
            GameFile::Candidate(index) => {
                let file = game.files.get(*index as usize).ok_or(STALE_LIST)?;
                if !check(Path::new(&file.path)) {
                    return Err(format!(
                        "Le fichier de {} est introuvable. Choisissez-en un autre.",
                        game.name
                    ));
                }
                file.normalized.clone()
            }
            GameFile::Other(text) => resolve(text)?,
        };
        let mut alternatives: Vec<ExecutablePath> = vec![];
        for file in &game.files {
            if file.normalized != executable && !alternatives.contains(&file.normalized) {
                alternatives.push(file.normalized.clone());
            }
        }
        Ok(ChosenGame {
            name: game.name.clone(),
            executable,
            alternatives,
        })
    }
}

/// La liste citée n'est plus celle du processus de suivi.
pub const STALE_LIST: &str =
    "La liste des jeux a changé. Vérifiez votre choix, puis ajoutez de nouveau.";

/// Découpe une liste en morceaux de [`MAX_PART`] au plus, le dernier marqué, et compte les jeux
/// qui n'y tiennent pas. Une liste vide donne un morceau vide.
pub fn split(number: u32, games: Vec<GameDisplay>) -> (Vec<GamesPart>, usize) {
    let part = |games| GamesPart {
        list: number,
        games,
        last: false,
    };
    let mut parts = vec![part(vec![])];
    let mut omitted = 0;
    let mut size = ENVELOPE;
    for game in games {
        // Une virgule sépare deux jeux.
        let added = serde_json::to_vec(&game).map_or(usize::MAX, |json| json.len() + 1);
        if added > MAX_PART - ENVELOPE {
            omitted += 1;
            continue;
        }
        if size + added > MAX_PART {
            if parts.len() == MAX_PARTS {
                omitted += 1;
                continue;
            }
            parts.push(part(vec![]));
            size = ENVELOPE;
        }
        size += added;
        parts.last_mut().unwrap().games.push(game);
    }
    parts.last_mut().unwrap().last = true;
    (parts, omitted)
}

/// La ligne du journal pour une lecture : des nombres et des lanceurs, jamais un jeu (FR-029).
pub fn diagnostic(catalogue: &Catalogue) -> String {
    let mut line = format!("{} jeux lus", catalogue.games.len());
    if catalogue.omitted > 0 {
        line += &format!(", {} omis", catalogue.omitted);
    }
    for ignored in &catalogue.ignored {
        let reason = match ignored.reason {
            IgnoredReason::Absent => "absent",
            IgnoredReason::Unreadable => "illisible",
            IgnoredReason::UnknownFormat => "format inconnu",
        };
        line += &format!(", {} {reason}", ignored.launcher.name());
    }
    line
}

/// Les jeux fictifs de `--demo` et des captures : chaque cas de la liste, sans lire un lanceur.
pub fn demo_catalogue() -> Catalogue {
    let game = |name: &str, launcher, folder: &str, declared: bool, files: &[&str]| {
        let directory = PathBuf::from(folder);
        let candidates: Vec<_> = files
            .iter()
            .map(|file| PathBuf::from(format!(r"{folder}\{file}")))
            .collect();
        InstalledGame {
            name: name.into(),
            launcher,
            directory,
            declared: candidates.first().filter(|_| declared).cloned(),
            candidates,
        }
    };
    Catalogue {
        games: vec![
            game(
                "Hollow Bloom",
                Launcher::Steam,
                r"D:\Jeux\Steam\steamapps\common\Hollow Bloom",
                false,
                &["HollowBloom.exe"],
            ),
            game(
                "Échos de Verre",
                Launcher::Steam,
                r"D:\Jeux\Steam\steamapps\common\Echos de Verre",
                false,
                &[r"bin\echos.exe", r"bin\echos_dx11.exe"],
            ),
            game(
                "Rallye Boréal",
                Launcher::Steam,
                r"D:\Jeux\Steam\steamapps\common\Rallye Boreal",
                false,
                &[],
            ),
            game(
                "Station Basalte",
                Launcher::EpicGames,
                r"C:\Jeux\Epic\StationBasalte",
                true,
                &[
                    r"Basalte\Binaries\Win64\Basalte-Win64-Shipping.exe",
                    "Basalte.exe",
                ],
            ),
            game(
                "Cendres du Nord",
                Launcher::Gog,
                r"C:\Jeux\GOG\Cendres du Nord",
                true,
                &["cendres.exe"],
            ),
            game(
                "Le Dernier Phare",
                Launcher::UbisoftConnect,
                r"C:\Jeux\Ubisoft\Le Dernier Phare",
                false,
                &["Phare.exe", "Phare_Vulkan.exe", "PhareEditeur.exe"],
            ),
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{PlanId, RuleId};
    use crate::presentation::UiCommand;
    use crate::window_protocol::{read_frame, write_frame};

    fn normalized(path: &str) -> ExecutablePath {
        ExecutablePath(path.to_uppercase().encode_utf16().collect())
    }

    fn listing(games: Vec<InstalledGame>) -> Listing {
        Listing::new(games, |path| Some(normalized(path.to_str()?)))
    }

    fn rule(path: &str) -> AppRule {
        AppRule {
            id: RuleId(1),
            label: "Témoin".into(),
            executable: normalized(path),
            plan: PlanId(1),
            enabled: false,
            alternatives: vec![],
        }
    }

    fn game(name: &str, declared: Option<&str>, files: &[&str]) -> InstalledGame {
        InstalledGame {
            name: name.into(),
            launcher: Launcher::Gog,
            directory: r"C:\Jeu".into(),
            declared: declared.map(Into::into),
            candidates: files.iter().map(Into::into).collect(),
        }
    }

    fn display(id: u32, files: Vec<String>) -> GameDisplay {
        GameDisplay {
            id,
            name: format!("Jeu {id}"),
            launcher: Launcher::Steam,
            files,
            proposed: None,
            followed: None,
        }
    }

    #[test]
    fn the_demo_list_is_alphabetical_and_shows_every_case() {
        let games = listing(demo_catalogue().games).display(&[]);
        let names: Vec<_> = games.iter().map(|game| game.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Cendres du Nord",
                "Échos de Verre",
                "Hollow Bloom",
                "Le Dernier Phare",
                "Rallye Boréal",
                "Station Basalte"
            ]
        );
        let cases: Vec<_> = games
            .iter()
            .map(|game| (game.proposed, game.files.len()))
            .collect();
        assert_eq!(
            cases,
            [
                (Some(0), 1),
                (None, 2),
                (Some(0), 1),
                (None, 3),
                (None, 0),
                (Some(0), 2)
            ]
        );
        assert_eq!(games[5].file_name(1), Some("Basalte.exe"));
        assert_eq!(
            games[5].short_path(0).unwrap(),
            r"C:\…\Win64\Basalte-Win64-Shipping.exe"
        );
        assert_eq!(games[4].short_path(0), None);
    }

    #[test]
    fn a_game_whose_file_is_followed_is_already_in_the_list() {
        let games = vec![
            game(
                "A",
                Some(r"C:\Jeu\a.exe"),
                &[r"C:\Jeu\a.exe", r"C:\Jeu\b.exe"],
            ),
            game(
                "B",
                Some(r"C:\Jeu\b.exe"),
                &[r"C:\Jeu\b.exe", r"C:\Jeu\a.exe"],
            ),
            game("C", None, &[r"C:\C\c.exe", r"C:\C\c_dx11.exe"]),
        ];
        let followed = |path: &str| {
            listing(games.clone())
                .display(&[rule(path)])
                .iter()
                .map(|game| game.followed)
                .collect::<Vec<_>>()
        };
        assert_eq!(followed(r"c:\jeu\A.exe"), [Some(0), None, None]);
        assert_eq!(followed(r"C:\C\c_dx11.exe"), [None, None, Some(1)]);
        assert_eq!(followed(r"C:\Autre\a.exe"), [None, None, None]);
    }

    #[test]
    fn a_game_followed_by_a_file_picked_by_hand_is_already_in_the_list() {
        let games = vec![
            game("A", None, &[r"C:\Jeu\a.exe", r"C:\Jeu\a_dx11.exe"]),
            game("B", None, &[]),
        ];
        let followed = |label: &str, path: &str| {
            let rule = AppRule {
                label: label.into(),
                ..rule(path)
            };
            listing(games.clone())
                .display(&[rule])
                .into_iter()
                .map(|game| Some(game.files[game.followed? as usize].clone()))
                .collect::<Vec<_>>()
        };
        let picked = Some(r"C:\JEU\BIN\AUTRE.EXE".to_string());
        assert_eq!(
            followed("A", r"C:\Jeu\bin\autre.exe"),
            [picked.clone(), None]
        );
        assert_eq!(followed("B", r"C:\Jeu\bin\autre.exe"), [None, picked]);
        // Un outil rangé dans le dossier du jeu, ou un homonyme installé ailleurs.
        assert_eq!(followed("Outil", r"C:\Jeu\bin\autre.exe"), [None, None]);
        assert_eq!(followed("A", r"C:\Jeu2\autre.exe"), [None, None]);
    }

    #[test]
    fn a_chosen_game_keeps_its_other_candidates() {
        let list = listing(vec![game(
            "A",
            None,
            &[r"C:\Jeu\a.exe", r"C:\Jeu\b.exe", r"C:\Jeu\c.exe"],
        )]);
        let choose = |file, present: bool| {
            list.choose(
                &GameChoice { game: 0, file },
                |_| present,
                |text| Ok(normalized(text)),
            )
        };
        let chosen = choose(GameFile::Candidate(1), true).unwrap();
        assert_eq!(chosen.name, "A");
        assert_eq!(chosen.executable, normalized(r"C:\Jeu\b.exe"));
        assert_eq!(
            chosen.alternatives,
            [normalized(r"C:\Jeu\a.exe"), normalized(r"C:\Jeu\c.exe")]
        );
        let other = choose(GameFile::Other(r"D:\x.exe".into()), false).unwrap();
        assert_eq!(other.executable, normalized(r"D:\x.exe"));
        assert_eq!(other.alternatives.len(), 3);
        assert!(choose(GameFile::Candidate(1), false).is_err());
        assert_eq!(
            choose(GameFile::Candidate(3), true).unwrap_err(),
            STALE_LIST
        );
    }

    #[test]
    fn a_list_beyond_one_mebibyte_crosses_in_bounded_frames() {
        let path = format!(r"C:\{}\é.exe", "dossier\\".repeat(30));
        let games: Vec<_> = (0..1_000)
            .map(|id| display(id, vec![path.clone(); 8]))
            .collect();
        let (parts, omitted) = split(3, games.clone());
        assert_eq!(omitted, 0);
        let mut total = 0;
        let mut search = GameSearch::default();
        assert_eq!(search.ask(), UiAction::RequestGames);
        for (index, part) in parts.iter().enumerate() {
            let mut frame = Vec::new();
            write_frame(&mut frame, &UiCommand::Games(part.clone())).unwrap();
            let size = frame.len() - 4;
            assert!(size <= MAX_PART, "{size}");
            total += size;
            assert_eq!(part.last, index + 1 == parts.len());
            assert!(search.list.is_none() && search.searching);
            let UiCommand::Games(part) = read_frame(&mut frame.as_slice()).unwrap() else {
                panic!()
            };
            assert_eq!(search.receive(part), index + 1 == parts.len());
        }
        assert!(total > 1 << 20, "{total}");
        assert!(!search.searching);
        assert_eq!(search.list, Some(GameList { number: 3, games }));
    }

    #[test]
    fn games_beyond_the_limits_are_omitted_and_counted() {
        let huge = display(0, vec!["x".repeat(MAX_PART)]);
        let (parts, omitted) = split(1, vec![huge, display(1, vec![])]);
        assert_eq!((parts.len(), omitted), (1, 1));
        assert_eq!(parts[0].games[0].id, 1);

        let large = (0..100).map(|id| display(id, vec!["x".repeat(MAX_PART / 2)]));
        let (parts, omitted) = split(1, large.collect());
        assert_eq!((parts.len(), omitted), (MAX_PARTS, 100 - MAX_PARTS));
        assert!(parts.last().unwrap().last);

        let (parts, _) = split(2, vec![]);
        assert_eq!(parts.len(), 1);
        assert!(parts[0].last && parts[0].games.is_empty());
    }

    #[test]
    fn an_interrupted_list_never_mixes_with_the_next_one() {
        let part = |list, id, last| GamesPart {
            list,
            games: vec![display(id, vec![])],
            last,
        };
        let mut search = GameSearch::default();
        search.ask();
        assert!(!search.receive(part(1, 0, false)));
        assert!(!search.receive(part(2, 5, false)));
        assert!(search.receive(part(2, 6, true)));
        let list = search.list.as_ref().unwrap();
        assert_eq!(list.number, 2);
        assert_eq!(list.games.len(), 2);
        search.ask();
        assert!(search.searching && search.list.is_some());
    }

    #[test]
    fn the_diagnostic_names_launchers_and_never_a_game() {
        let mut catalogue = demo_catalogue();
        catalogue.omitted = 4;
        catalogue.ignored.push(crate::launchers::IgnoredLauncher {
            launcher: Launcher::EaApp,
            reason: IgnoredReason::Unreadable,
        });
        assert_eq!(
            diagnostic(&catalogue),
            "6 jeux lus, 4 omis, EA app illisible"
        );
    }
}
