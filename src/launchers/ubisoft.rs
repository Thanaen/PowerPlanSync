//! Ubisoft Connect : le dossier de chaque jeu est sous `Installs`, son nom dans l'entrée de
//! désinstallation `Uplay Install <id>`.

use super::{Declaration, Hive, IgnoredReason, Sources, install_directory, uninstall};

const INSTALLS: &str = r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs";

pub(super) fn games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    let registry = sources.registry;
    let ids = registry.subkeys(Hive::LocalMachine, INSTALLS)?;
    let game = |id: String| {
        let key = format!(r"{INSTALLS}\{id}");
        let directory = registry.text(Hive::LocalMachine, &key, "InstallDir").ok()?;
        let directory = install_directory(&directory)?;
        let name = uninstall::name_of(registry, &format!("Uplay Install {id}"))
            .or_else(|| Some(directory.file_name()?.to_str()?.to_owned()))?;
        Some(Declaration {
            name,
            directory,
            executable: None,
        })
    };
    Ok(ids.into_iter().filter_map(game).collect())
}
