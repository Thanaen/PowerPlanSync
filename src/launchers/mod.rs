//! Jeux installés par les lanceurs (D20, FR-027 à FR-029), lus dans leurs fichiers locaux et le
//! registre. Rien n'est écrit, lancé ni demandé au réseau. Racines et registre sont en paramètre.
//!
//! La méthode et des fragments de ce module viennent du crate `launchers` de Temps de Jeu
//! (<https://github.com/Thanaen/temps-de-jeu>), Copyright (c) 2026 Thanaen, sous licence MIT, dont
//! le texte est celui du fichier `LICENSE` de ce dépôt.

mod candidates;
mod epic;
mod gog;
mod steam;
mod ubisoft;
mod uninstall;
mod vdf;

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::io;
use std::path::{Component, Path, PathBuf, Prefix};

/// Au-delà, les jeux suivants sont omis et comptés.
pub const MAX_GAMES: usize = 1_000;
/// Fichiers gardés par jeu, fichier déclaré compris.
pub const MAX_CANDIDATES: usize = 16;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub enum Launcher {
    Steam,
    EpicGames,
    Gog,
    EaApp,
    UbisoftConnect,
    BattleNet,
}
impl Launcher {
    pub fn name(self) -> &'static str {
        match self {
            Self::Steam => "Steam",
            Self::EpicGames => "Epic Games",
            Self::Gog => "GOG",
            Self::EaApp => "EA app",
            Self::UbisoftConnect => "Ubisoft Connect",
            Self::BattleNet => "Battle.net",
        }
    }
}

/// Reste en mémoire : ni enregistré, ni écrit au diagnostic (FR-029).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct InstalledGame {
    pub name: String,
    pub launcher: Launcher,
    pub directory: PathBuf,
    /// Fichier que le lanceur dit ouvrir. Il est alors aussi le premier de `candidates`.
    pub declared: Option<PathBuf>,
    /// Du plus au moins plausible, [`MAX_CANDIDATES`] au plus.
    pub candidates: Vec<PathBuf>,
}
impl InstalledGame {
    /// Le fichier à proposer. Sans lui, l'utilisateur choisit parmi `candidates` (FR-028).
    pub fn proposed(&self) -> Option<&Path> {
        match (&self.declared, self.candidates.as_slice()) {
            (Some(declared), _) => Some(declared),
            (None, [only]) => Some(only),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IgnoredReason {
    Absent,
    Unreadable,
    UnknownFormat,
}
impl From<io::Error> for IgnoredReason {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::Absent,
            _ => Self::Unreadable,
        }
    }
}

/// Peut être écrit au diagnostic : ne nomme jamais un jeu.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct IgnoredLauncher {
    pub launcher: Launcher,
    pub reason: IgnoredReason,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Catalogue {
    /// Dans l'ordre des lanceurs, puis de leurs déclarations.
    pub games: Vec<InstalledGame>,
    pub ignored: Vec<IgnoredLauncher>,
    /// Jeux trouvés au-delà de [`MAX_GAMES`].
    pub omitted: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Hive {
    LocalMachine,
    CurrentUser,
}

/// Lecture seule. Une clé ou une valeur qui n'existe pas rend `NotFound`.
pub trait Registry {
    fn subkeys(&self, hive: Hive, key: &str) -> io::Result<Vec<String>>;
    fn text(&self, hive: Hive, key: &str, value: &str) -> io::Result<String>;
}

pub struct Sources<'a> {
    pub registry: &'a dyn Registry,
    /// `%ProgramData%`.
    pub program_data: Option<PathBuf>,
}

/// Un jeu tel que son lanceur le déclare, avant la recherche de ses fichiers.
struct Declaration {
    name: String,
    directory: PathBuf,
    executable: Option<PathBuf>,
}

type Reader = fn(&Sources) -> Result<Vec<Declaration>, IgnoredReason>;

/// Steam et Epic d'abord : les éditeurs déclarent aussi leurs jeux achetés ailleurs.
const READERS: [(Launcher, Reader); 6] = [
    (Launcher::Steam, steam::games),
    (Launcher::EpicGames, epic::games),
    (Launcher::Gog, gog::games),
    (Launcher::EaApp, uninstall::ea_games),
    (Launcher::UbisoftConnect, ubisoft::games),
    (Launcher::BattleNet, uninstall::battlenet_games),
];

/// Lit tous les lanceurs, puis cherche les fichiers de chaque jeu. Peut être lent : à appeler hors
/// du thread qui observe les processus.
pub fn read_catalogue(sources: &Sources) -> Catalogue {
    let mut catalogue = Catalogue::default();
    let mut claimed = HashSet::new();
    for (launcher, read) in READERS {
        let declarations = match read(sources) {
            Ok(declarations) => declarations,
            Err(reason) => {
                catalogue.ignored.push(IgnoredLauncher { launcher, reason });
                continue;
            }
        };
        // Ajoutés après le lanceur : deux de ses jeux peuvent partager un dossier.
        let mut own = Vec::new();
        for declaration in declarations {
            let folder = identity(&declaration.directory);
            if !declaration.directory.is_dir() || claimed.contains(&folder) {
                continue;
            }
            own.push(folder);
            if catalogue.games.len() == MAX_GAMES {
                catalogue.omitted += 1;
                continue;
            }
            let (declared, candidates) = candidates::find(&declaration);
            catalogue.games.push(InstalledGame {
                name: declaration.name,
                launcher,
                directory: declaration.directory,
                declared,
                candidates,
            });
        }
        claimed.extend(own);
    }
    catalogue
}

/// Le même fichier ou dossier, quelles que soient sa casse et son écriture.
fn identity(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Un chemin absolu d'un disque de ce PC, avec les séparateurs du système. Un partage réseau est
/// refusé : l'ouvrir créerait une connexion (FR-027).
fn local_path(path: &Path) -> Option<PathBuf> {
    let on_disk = match path.components().next() {
        Some(Component::Prefix(prefix)) => {
            matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_))
        }
        _ => true,
    };
    (on_disk && path.is_absolute()).then(|| path.components().collect())
}

/// Un dossier de jeu tel que l'écrit un installateur, parfois entre guillemets. La racine d'un
/// disque n'en est pas un.
fn install_directory(text: &str) -> Option<PathBuf> {
    local_path(Path::new(text.trim().trim_matches('"')))
        .filter(|directory| directory.parent().is_some())
}

fn non_empty(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

/// Lit un fichier par jeu. Un fichier illisible ne cache pas les autres jeux, sauf s'ils le sont
/// tous.
fn read_manifests(
    mut files: Vec<PathBuf>,
    read: impl Fn(&Path) -> Result<Option<Declaration>, IgnoredReason>,
) -> Result<Vec<Declaration>, IgnoredReason> {
    files.sort();
    let mut games = Vec::new();
    let mut failure = None;
    let mut any_readable = false;
    for file in files {
        match read(&file) {
            Ok(game) => {
                any_readable = true;
                games.extend(game);
            }
            Err(reason) => failure = Some(reason),
        }
    }
    match failure {
        Some(reason) if !any_readable => Err(reason),
        _ => Ok(games),
    }
}
