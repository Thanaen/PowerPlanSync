//! EA app et Battle.net : leurs jeux sont parmi les entrées de désinstallation de Windows.

use super::{Declaration, Hive, IgnoredReason, Registry, Sources, install_directory, non_empty};
use std::collections::HashSet;
use std::path::PathBuf;

const ROOTS: [(Hive, &str); 3] = [
    (
        Hive::LocalMachine,
        r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Hive::LocalMachine,
        r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
    (
        Hive::CurrentUser,
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
    ),
];

struct Entry {
    key: String,
    name: String,
    directory: Option<PathBuf>,
    publisher: String,
    command: String,
}

/// Ce qu'une entrée est pour un lanceur.
enum Kind {
    Game,
    TheLauncher,
    Other,
}

pub(super) fn ea_games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    games(sources, |entry| {
        let by_steam = entry.key.starts_with("steam app ") || entry.command.contains("steam://");
        if !entry.publisher.eq_ignore_ascii_case("Electronic Arts") || by_steam {
            Kind::Other
        } else if ["EA app", "EA Desktop", "Origin"]
            .iter()
            .any(|app| entry.name.eq_ignore_ascii_case(app))
        {
            Kind::TheLauncher
        } else {
            Kind::Game
        }
    })
}

pub(super) fn battlenet_games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    games(sources, |entry| {
        let uid = entry
            .command
            .split_whitespace()
            .find_map(|argument| argument.trim_matches('"').strip_prefix("--uid="))
            .unwrap_or_default();
        if entry.name.eq_ignore_ascii_case("Battle.net") {
            Kind::TheLauncher
        } else if entry.command.contains("blizzard uninstaller.exe") && !uid.is_empty() {
            Kind::Game
        } else {
            Kind::Other
        }
    })
}

/// Sans aucune entrée à lui, le lanceur est absent.
fn games(
    sources: &Sources,
    kind: impl Fn(&Entry) -> Kind,
) -> Result<Vec<Declaration>, IgnoredReason> {
    let mut installed = false;
    let mut games = Vec::new();
    for entry in entries(sources.registry)? {
        match kind(&entry) {
            Kind::Other => continue,
            Kind::TheLauncher => installed = true,
            Kind::Game => {
                installed = true;
                games.extend(entry.directory.map(|directory| Declaration {
                    name: entry.name,
                    directory,
                    executable: None,
                }));
            }
        }
    }
    if installed {
        Ok(games)
    } else {
        Err(IgnoredReason::Absent)
    }
}

/// Une clé présente sous deux vues du registre n'est rendue qu'une fois.
fn entries(registry: &dyn Registry) -> Result<Vec<Entry>, IgnoredReason> {
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for (hive, root) in ROOTS {
        let keys = match registry.subkeys(hive, root) {
            Ok(keys) => keys,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error.into()),
        };
        for key in keys {
            let path = format!(r"{root}\{key}");
            let value = |name| registry.text(hive, &path, name).unwrap_or_default();
            let Some(name) = non_empty(&value("DisplayName")) else {
                continue;
            };
            let key = key.to_lowercase();
            if seen.insert(key.clone()) {
                entries.push(Entry {
                    key,
                    name,
                    directory: install_directory(&value("InstallLocation")),
                    publisher: value("Publisher").trim().to_owned(),
                    command: value("UninstallString").to_lowercase(),
                });
            }
        }
    }
    Ok(entries)
}

pub(super) fn name_of(registry: &dyn Registry, key: &str) -> Option<String> {
    ROOTS.iter().find_map(|(hive, root)| {
        let name = registry.text(*hive, &format!(r"{root}\{key}"), "DisplayName");
        non_empty(&name.ok()?)
    })
}
