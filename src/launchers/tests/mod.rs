mod candidates;
mod registry_launchers;
mod steam_epic;

use super::*;
use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

/// Dossier temporaire supprimé en fin de test.
struct TempTree(PathBuf);
impl TempTree {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "powerplansync-lanceurs-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
    fn path(&self, relative: &str) -> PathBuf {
        relative
            .split('/')
            .fold(self.0.clone(), |path, part| path.join(part))
    }
    fn dir(&self, relative: &str) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(&path).unwrap();
        path
    }
    fn write(&self, relative: &str, content: impl AsRef<[u8]>) -> PathBuf {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, content).unwrap();
        path
    }
    fn sized(&self, relative: &str, size: usize) -> PathBuf {
        self.write(relative, vec![0; size])
    }
}
impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Registre fictif, insensible à la casse comme celui de Windows.
#[derive(Default)]
struct FakeRegistry {
    keys: BTreeMap<String, (String, BTreeMap<String, String>)>,
    denied: Vec<String>,
}
impl FakeRegistry {
    fn full(hive: Hive, key: &str) -> String {
        format!("{hive:?}\\{key}").to_lowercase()
    }
    fn key(mut self, hive: Hive, key: &str, values: &[(&str, &str)]) -> Self {
        let values = values
            .iter()
            .map(|(name, value)| (name.to_lowercase(), (*value).to_owned()))
            .collect();
        let own_name = key.rsplit('\\').next().unwrap().to_owned();
        self.keys.insert(Self::full(hive, key), (own_name, values));
        self
    }
    fn deny(mut self, hive: Hive, key: &str) -> Self {
        self.denied.push(Self::full(hive, key));
        self
    }
}
impl Registry for FakeRegistry {
    fn subkeys(&self, hive: Hive, key: &str) -> io::Result<Vec<String>> {
        let key = Self::full(hive, key);
        if self.denied.contains(&key) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let names: Vec<_> = self
            .keys
            .iter()
            .filter(|(path, _)| path.rsplit_once('\\').is_some_and(|(p, _)| p == key))
            .map(|(_, (name, _))| name.clone())
            .collect();
        if names.is_empty() && !self.keys.contains_key(&key) {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(names)
    }
    fn text(&self, hive: Hive, key: &str, value: &str) -> io::Result<String> {
        self.keys
            .get(&Self::full(hive, key))
            .and_then(|(_, values)| values.get(&value.to_lowercase()))
            .cloned()
            .ok_or_else(|| io::ErrorKind::NotFound.into())
    }
}

fn read(registry: &FakeRegistry, tree: &TempTree) -> Catalogue {
    read_catalogue(&Sources {
        registry,
        program_data: Some(tree.path("ProgramData")),
    })
}
fn names(catalogue: &Catalogue) -> Vec<&str> {
    catalogue.games.iter().map(|g| g.name.as_str()).collect()
}
fn reason(catalogue: &Catalogue, launcher: Launcher) -> Option<IgnoredReason> {
    catalogue
        .ignored
        .iter()
        .find(|ignored| ignored.launcher == launcher)
        .map(|ignored| ignored.reason)
}
fn text(path: &Path) -> &str {
    path.to_str().unwrap()
}

const UNINSTALL: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall";
const UNINSTALL_32: &str = r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall";
const GOG_GAMES: &str = r"SOFTWARE\WOW6432Node\GOG.com\Games";
const UBISOFT_INSTALLS: &str = r"SOFTWARE\WOW6432Node\Ubisoft\Launcher\Installs";

fn steam_registry(tree: &TempTree) -> FakeRegistry {
    let root = tree.dir("Steam");
    FakeRegistry::default().key(
        Hive::CurrentUser,
        r"Software\Valve\Steam",
        &[("SteamPath", &text(&root).replace('\\', "/"))],
    )
}
fn steam_game(tree: &TempTree, library: &str, id: u32, name: &str, flags: u32) -> PathBuf {
    tree.write(
        &format!("{library}/steamapps/appmanifest_{id}.acf"),
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{id}\"\n\t\"name\"\t\t\"{name}\"\n\t\"StateFlags\"\t\t\"{flags}\"\n\t\"installdir\"\t\t\"{name}\"\n\t\"UserConfig\"\n\t{{\n\t}}\n}}\n"
        ),
    );
    tree.dir(&format!("{library}/steamapps/common/{name}"))
}
fn gog_game(registry: FakeRegistry, id: &str, name: &str, dir: &Path, exe: &str) -> FakeRegistry {
    registry.key(
        Hive::LocalMachine,
        &format!(r"{GOG_GAMES}\{id}"),
        &[("gameName", name), ("path", text(dir)), ("exe", exe)],
    )
}
