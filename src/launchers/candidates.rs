//! Recherche et classement des fichiers qui peuvent être le jeu (D20).

use super::{Declaration, MAX_CANDIDATES, identity};
use std::cmp::Reverse;
use std::collections::VecDeque;
use std::path::{Path, PathBuf};

/// Le dossier du jeu est le premier niveau.
const MAX_LEVELS: usize = 6;
const MAX_ENTRIES: usize = 20_000;

pub(super) struct Executable {
    pub path: PathBuf,
    size: u64,
}

/// Le fichier déclaré, s'il est utilisable, et les candidats classés, lui en premier.
pub(super) fn find(game: &Declaration) -> (Option<PathBuf>, Vec<PathBuf>) {
    let folder = game.directory.file_name().and_then(|name| name.to_str());
    let mut names = vec![Name::new(&game.name)];
    names.extend(folder.map(Name::new));
    let mut files = executables(&game.directory, MAX_ENTRIES);
    files.sort_by_cached_key(|file| {
        let stem = stem(&file.path).unwrap_or_default().to_lowercase();
        (
            Reverse(stem.ends_with("-shipping")),
            names.iter().map(|name| name.closeness(&stem)).min(),
            Reverse(file.size),
            file.path.clone(),
        )
    });
    let mut candidates: Vec<_> = files.into_iter().map(|file| file.path).collect();

    let declared = game
        .executable
        .as_deref()
        .filter(|path| is_plausible(path) && path.is_file())
        .map(|path| {
            let id = identity(path);
            // La recherche donne l'écriture réelle du chemin.
            let found = candidates.iter().position(|candidate| {
                candidate
                    .file_name()
                    .zip(id.file_name())
                    .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
                    && identity(candidate) == id
            });
            match found {
                Some(index) => candidates.remove(index),
                None => path.to_path_buf(),
            }
        });
    if let Some(declared) = &declared {
        candidates.insert(0, declared.clone());
    }
    candidates.truncate(MAX_CANDIDATES);
    (declared, candidates)
}

/// Les programmes plausibles du dossier, les niveaux proches d'abord, pour que la limite d'entrées
/// coupe les plus profonds.
pub(super) fn executables(directory: &Path, max_entries: usize) -> Vec<Executable> {
    let mut found = Vec::new();
    let mut folders = VecDeque::from([(directory.to_path_buf(), 1)]);
    let mut remaining = max_entries;
    while let Some((folder, level)) = folders.pop_front() {
        let Ok(entries) = std::fs::read_dir(folder) else {
            continue;
        };
        for entry in entries {
            if remaining == 0 {
                return found;
            }
            remaining -= 1;
            let Ok(entry) = entry else { continue };
            // Une jonction ou un lien n'est ici ni un dossier ni un fichier.
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                if level < MAX_LEVELS && !is_component_folder(&path) {
                    folders.push_back((path, level + 1));
                }
            } else if kind.is_file() && is_plausible(&path) {
                let size = entry.metadata().map_or(0, |metadata| metadata.len());
                found.push(Executable { path, size });
            }
        }
    }
    found
}

/// `None` pour un nom hors Unicode, que la liste ne pourrait pas transmettre.
fn stem(path: &Path) -> Option<&str> {
    path.file_stem()?.to_str()
}

/// Lettres et chiffres en minuscules : « Baldur's Gate 3 » devient `baldursgate3`.
fn letters(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

struct Name {
    letters: String,
    /// « Baldur's Gate 3 » donne `bg3`, « Cyberpunk 2077 » `c2077`.
    initials: String,
}
impl Name {
    fn new(name: &str) -> Self {
        let initials = name
            .replace(['\'', '’'], "")
            .split(|c: char| !c.is_alphanumeric())
            .map(|word| {
                let number = word.starts_with(|c: char| c.is_ascii_digit());
                word.chars()
                    .take(if number { word.len() } else { 1 })
                    .collect::<String>()
            })
            .collect::<String>();
        Self {
            letters: letters(name),
            initials: initials.to_lowercase(),
        }
    }

    /// Du plus proche au plus lointain. Un nom de moins de trois signes ne prouve rien.
    fn closeness(&self, stem: &str) -> Closeness {
        const MIN: usize = 3;
        let stem = letters(stem);
        if stem == self.letters {
            Closeness::Same
        } else if stem.len() >= MIN && self.letters.contains(&stem)
            || self.letters.len() >= MIN && stem.contains(&self.letters)
        {
            Closeness::Contained
        } else if self.initials.len() >= MIN && stem.starts_with(&self.initials) {
            Closeness::Initials
        } else {
            Closeness::Unrelated
        }
    }
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
enum Closeness {
    Same,
    Contained,
    Initials,
    Unrelated,
}

/// Dossiers de composants livrés avec un jeu, inutiles à parcourir.
fn is_component_folder(path: &Path) -> bool {
    let name = path.file_name().and_then(|name| name.to_str());
    let name = letters(name.unwrap_or_default());
    name.contains("redist")
        || ["easyanticheat", "battleye", "punkbuster", "installer"].contains(&name.as_str())
}

/// Un `.exe` qui n'est pas connu pour être autre chose que le jeu.
fn is_plausible(path: &Path) -> bool {
    const CONTAINED: &[&str] = &[
        // Rapports de plantage.
        "crashreport",
        "crashhandler",
        "crashpad",
        "crashsender",
        "crashdump",
        "bugreport",
        "errorreport",
        "bssndrpt",
        "blizzarderror",
        // Lanceurs.
        "launcher",
        "startprotectedgame",
        // Installateurs et désinstallateurs.
        "setup",
        "installer",
        "uninstall",
        "updater",
        // Composants redistribuables, navigateurs intégrés compris.
        "redist",
        "prereq",
        "oalinst",
        "subprocess",
        "webhelper",
        // Anti-triche.
        "anticheat",
        "battleye",
        "beservice",
        "punkbuster",
    ];
    const FIRST: &[&str] = &["install", "unins", "dotnet", "directx", "physx", "pbsvc"];
    // `<jeu>_BE.exe` et `<jeu>_EAC.exe` lancent le jeu sous leur anti-triche.
    const LAST: &[&str] = &["launch", "_be", "_eac"];
    let is_exe = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("exe"));
    let Some(stem) = stem(path).filter(|_| is_exe) else {
        return false;
    };
    let name = letters(stem);
    let raw = stem.to_lowercase();
    !(CONTAINED.iter().any(|part| name.contains(part))
        || FIRST.iter().any(|part| name.starts_with(part))
        || LAST.iter().any(|part| raw.ends_with(part)))
}
