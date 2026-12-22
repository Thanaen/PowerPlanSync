//! Steam : `appmanifest_*.acf` de chaque bibliothèque de `libraryfolders.vdf`. Steam n'y déclare
//! pas le fichier du jeu.

use super::vdf::{self, Value};
use super::{Declaration, Hive, IgnoredReason, Sources, identity, install_directory, local_path};
use std::path::{Component, Path, PathBuf};

/// Bit de `StateFlags` d'un jeu installé, même si une mise à jour attend.
const FULLY_INSTALLED: u32 = 4;

pub(super) fn games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    let root = sources
        .registry
        .text(Hive::CurrentUser, r"Software\Valve\Steam", "SteamPath")?;
    let root = install_directory(&root).ok_or(IgnoredReason::UnknownFormat)?;
    let mut manifests = manifests(&root)?;
    for library in other_libraries(&root)? {
        // Disque débranché ou bibliothèque supprimée : les autres restent lues.
        manifests.extend(self::manifests(&library).unwrap_or_default());
    }
    super::read_manifests(manifests, game)
}

/// Les bibliothèques déclarées, sans `root`, que Steam y inscrit aussi.
fn other_libraries(root: &Path) -> Result<Vec<PathBuf>, IgnoredReason> {
    let folders = match vdf::read(&root.join("steamapps").join("libraryfolders.vdf")) {
        Ok(folders) => folders,
        Err(IgnoredReason::Absent) => return Ok(Vec::new()),
        Err(reason) => return Err(reason),
    };
    let mut seen = vec![identity(root)];
    let mut libraries = Vec::new();
    for (_, value) in &folders.0 {
        let Value::Block(folder) = value else {
            continue;
        };
        // Une bibliothèque peut occuper la racine d'un disque.
        let Some(path) = folder.text("path").and_then(|p| local_path(Path::new(p))) else {
            continue;
        };
        let id = identity(&path);
        if !seen.contains(&id) {
            seen.push(id);
            libraries.push(path);
        }
    }
    Ok(libraries)
}

fn manifests(library: &Path) -> Result<Vec<PathBuf>, IgnoredReason> {
    Ok(std::fs::read_dir(library.join("steamapps"))?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with("appmanifest_") && name.ends_with(".acf"))
        })
        .collect())
}

fn game(manifest: &Path) -> Result<Option<Declaration>, IgnoredReason> {
    let state = vdf::read(manifest)?;
    let number = |key| state.text(key).and_then(|text| text.parse::<u32>().ok());
    let (Some(id), Some(flags), Some(name), Some(folder)) = (
        number("appid"),
        number("StateFlags"),
        state.text("name").and_then(super::non_empty),
        state.text("installdir").map(Path::new),
    ) else {
        return Err(IgnoredReason::UnknownFormat);
    };
    let inside_library = folder.components().next().is_some()
        && folder
            .components()
            .all(|part| matches!(part, Component::Normal(_)));
    if flags & FULLY_INSTALLED == 0 || is_tool(id, &name) || !inside_library {
        return Ok(None);
    }
    Ok(Some(Declaration {
        name,
        directory: manifest.with_file_name("common").join(folder),
        executable: None,
    }))
}

/// Outils et environnements d'exécution que Steam installe comme des jeux. L'identifiant de Proton
/// et du runtime change à chaque version, pas le début de leur nom.
fn is_tool(id: u32, name: &str) -> bool {
    const STEAMWORKS_REDISTRIBUTABLES: u32 = 228_980;
    const STEAM_VR: u32 = 250_820;
    const WALLPAPER_ENGINE: u32 = 431_960;
    let proton = name.strip_prefix("Proton ").is_some_and(|version| {
        version.starts_with(|first: char| first.is_ascii_digit())
            || [
                "Experimental",
                "Hotfix",
                "Next",
                "EasyAntiCheat",
                "BattlEye",
            ]
            .iter()
            .any(|kind| version.starts_with(kind))
    });
    proton
        || name.starts_with("Steam Linux Runtime")
        || [STEAMWORKS_REDISTRIBUTABLES, STEAM_VR, WALLPAPER_ENGINE].contains(&id)
}
