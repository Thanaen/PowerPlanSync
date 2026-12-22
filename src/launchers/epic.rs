//! Epic Games : un manifeste JSON `*.item` par installation, qui déclare le fichier du jeu.

use super::{Declaration, IgnoredReason, Sources, install_directory, local_path, non_empty};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
#[serde(rename_all = "PascalCase")]
struct Manifest {
    app_name: String,
    display_name: String,
    install_location: String,
    #[serde(default)]
    launch_executable: String,
    #[serde(default)]
    main_game_app_name: String,
    #[serde(default)]
    app_categories: Vec<String>,
    #[serde(default, rename = "bIsIncompleteInstall")]
    incomplete: bool,
}

pub(super) fn games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    let manifests = sources
        .program_data
        .as_ref()
        .ok_or(IgnoredReason::Absent)?
        .join("Epic")
        .join("EpicGamesLauncher")
        .join("Data")
        .join("Manifests");
    let files = std::fs::read_dir(manifests)?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("item"))
        })
        .collect();
    super::read_manifests(files, game)
}

fn game(file: &Path) -> Result<Option<Declaration>, IgnoredReason> {
    let bytes = std::fs::read(file)?;
    let json = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    let manifest: Manifest =
        serde_json::from_slice(json).map_err(|_| IgnoredReason::UnknownFormat)?;
    let addon =
        !manifest.main_game_app_name.is_empty() && manifest.main_game_app_name != manifest.app_name;
    let is_game = manifest.app_categories.iter().any(|name| name == "games");
    if addon || !is_game || manifest.incomplete {
        return Ok(None);
    }
    let (Some(name), Some(directory)) = (
        non_empty(&manifest.display_name),
        install_directory(&manifest.install_location),
    ) else {
        return Ok(None);
    };
    Ok(Some(Declaration {
        executable: non_empty(&manifest.launch_executable)
            .and_then(|executable| local_path(&directory.join(executable))),
        name,
        directory,
    }))
}
