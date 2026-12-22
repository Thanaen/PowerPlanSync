//! GOG : GOG Galaxy et les installateurs hors ligne inscrivent chaque jeu et son fichier dans le
//! registre.

use super::{Declaration, Hive, IgnoredReason, Sources, install_directory, local_path, non_empty};

const GAMES: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";

pub(super) fn games(sources: &Sources) -> Result<Vec<Declaration>, IgnoredReason> {
    let ids = sources.registry.subkeys(Hive::LocalMachine, GAMES)?;
    let game = |id: String| {
        let key = format!(r"{GAMES}\{id}");
        let value = |name| {
            let text = sources.registry.text(Hive::LocalMachine, &key, name).ok()?;
            non_empty(text.trim().trim_matches('"'))
        };
        // Un contenu additionnel renvoie ainsi à son jeu.
        if value("dependsOn").is_some() {
            return None;
        }
        let directory = install_directory(&value("path")?)?;
        Some(Declaration {
            name: value("gameName")?,
            executable: value("exe").and_then(|exe| local_path(&directory.join(exe))),
            directory,
        })
    };
    Ok(ids.into_iter().filter_map(game).collect())
}
