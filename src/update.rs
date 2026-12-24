//! Mise à jour depuis les versions publiées sur GitHub (FR-031, D21) : annonce, vérification
//! du paquet et remplacement des fichiers. L'accès à Windows et au réseau est dans
//! `windows::update`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Toujours la dernière version publiée ; GitHub en écarte les préversions.
pub const ANNOUNCEMENT: &str =
    "https://github.com/Thanaen/PowerPlanSync/releases/latest/download/update.json";
const RELEASES: &str = "https://github.com/Thanaen/PowerPlanSync/releases/download";
pub const ANNOUNCEMENT_LIMIT: u64 = 16 * 1024;
const ARCHIVE_LIMIT: u64 = 64 * 1024 * 1024;

const APPLICATION: &str = "PowerPlanSync";
const PLATFORM: &str = "windows-x64";
/// Le dossier à la racine de l'archive.
const ARCHIVE_ROOT: &str = "PowerPlanSync";
const MANIFEST: &str = "manifest.json";
const EXECUTABLE: &str = "power-plan-sync.exe";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 3]);

impl Version {
    /// `X.Y.Z` seulement : une préversion ne s'installe pas seule.
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('.');
        let mut next = || {
            let part = parts.next()?;
            let digits = !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
            digits.then(|| part.parse().ok()).flatten()
        };
        let version = Self([next()?, next()?, next()?]);
        parts.next().is_none().then_some(version)
    }

    pub fn current() -> Self {
        Self::parse(env!("CARGO_PKG_VERSION")).expect("version de Cargo.toml")
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [major, minor, patch] = self.0;
        write!(formatter, "{major}.{minor}.{patch}")
    }
}

/// `update.json`, publié à côté de l'archive par `scripts/package-portable.ps1`.
#[derive(Deserialize)]
struct Announcement {
    schema_version: u32,
    version: String,
    bytes: u64,
    sha256: String,
}

/// L'archive annoncée.
#[derive(Debug, PartialEq, Eq)]
pub struct Archive {
    pub version: Version,
    pub bytes: u64,
    pub sha256: String,
}

impl Archive {
    pub fn announced(json: &[u8]) -> Result<Self, String> {
        let announcement: Announcement =
            serde_json::from_slice(json).map_err(|error| format!("annonce illisible : {error}"))?;
        if announcement.schema_version != 1 {
            return Err("annonce d'un format inconnu".into());
        }
        let version = Version::parse(&announcement.version).ok_or("version annoncée invalide")?;
        if announcement.bytes == 0 || announcement.bytes > ARCHIVE_LIMIT {
            return Err("taille annoncée invalide".into());
        }
        Ok(Self {
            version,
            bytes: announcement.bytes,
            sha256: announcement.sha256,
        })
    }

    pub fn url(&self) -> String {
        let version = self.version;
        format!("{RELEASES}/v{version}/{APPLICATION}-{version}-{PLATFORM}.zip")
    }
}

#[derive(Deserialize)]
struct Manifest {
    application: String,
    version: String,
    platform: String,
    files: Vec<ManifestFile>,
}

#[derive(Deserialize)]
struct ManifestFile {
    path: String,
    sha256: String,
}

impl Manifest {
    fn read(folder: &Path) -> Result<Self, String> {
        let bytes = fs::read(folder.join(MANIFEST)).map_err(|error| error.to_string())?;
        let manifest: Self = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
        if manifest.application != APPLICATION || manifest.platform != PLATFORM {
            return Err("manifeste d'une autre application".into());
        }
        Ok(manifest)
    }
}

/// Le dossier d'un paquet extrait, d'après l'exécutable lancé. Une construction locale n'a pas
/// de manifeste : elle ne se remplace pas.
pub fn installation(executable: &Path) -> Option<PathBuf> {
    let folder = executable.parent()?;
    let version = Manifest::read(folder).ok()?.version;
    (executable.file_name()?.eq_ignore_ascii_case(EXECUTABLE)
        && version == env!("CARGO_PKG_VERSION"))
    .then(|| folder.to_owned())
}

/// Un paquet téléchargé, extrait et vérifié, prêt à remplacer celui qui tourne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Package {
    pub version: Version,
    folder: PathBuf,
    files: Vec<PathBuf>,
}

impl Package {
    /// Vérifie le contenu extrait dans `folder` contre son manifeste. `sha256` donne l'empreinte
    /// d'un fichier en hexadécimal.
    pub fn verified(
        folder: &Path,
        version: Version,
        sha256: impl Fn(&Path) -> io::Result<String>,
    ) -> Result<Self, String> {
        let folder = folder.join(ARCHIVE_ROOT);
        let manifest = Manifest::read(&folder)?;
        if Version::parse(&manifest.version) != Some(version) {
            return Err("le paquet n'a pas la version annoncée".into());
        }
        let mut files = Vec::with_capacity(manifest.files.len() + 1);
        for file in manifest.files {
            let path = relative(&file.path).ok_or("chemin interdit dans le paquet")?;
            let found = sha256(&folder.join(&path)).map_err(|error| error.to_string())?;
            if !found.eq_ignore_ascii_case(&file.sha256) {
                return Err(format!("empreinte inattendue pour {}", file.path));
            }
            files.push(path);
        }
        if !files.iter().any(|file| file == Path::new(EXECUTABLE)) {
            return Err("le paquet n'a pas d'exécutable".into());
        }
        files.push(MANIFEST.into());
        Ok(Self {
            version,
            folder,
            files,
        })
    }

    #[cfg(test)]
    pub fn for_tests(folder: &Path) -> Self {
        Self {
            version: Version([99, 0, 0]),
            folder: folder.to_owned(),
            files: vec![],
        }
    }

    /// Remplace les fichiers de `target`. Les anciens restent à côté jusqu'à [`clean`], pour
    /// [`Replaced::undo`]. Un échec les remet en place. Windows laisse renommer l'exécutable
    /// en cours, mais pas l'écraser.
    pub fn install(&self, target: &Path) -> io::Result<Replaced> {
        let mut replaced = Replaced::default();
        let result = self.files.iter().try_for_each(|file| {
            let path = target.join(file);
            if let Some(folder) = path.parent() {
                fs::create_dir_all(folder)?;
            }
            let new = beside(&path, NEW);
            fs::copy(self.folder.join(file), &new)?;
            fs::File::options().write(true).open(&new)?.sync_all()
        });
        let result = result.and_then(|()| {
            self.files
                .iter()
                .try_for_each(|file| replaced.replace(target.join(file)))
        });
        match result {
            Ok(()) => Ok(replaced),
            Err(error) => {
                replaced.undo()?;
                for file in &self.files {
                    let _ = fs::remove_file(beside(&target.join(file), NEW));
                }
                Err(error)
            }
        }
    }
}

/// Remplace l'application arrêtée, puis lance la nouvelle version. Si `start` ne la voit pas
/// tourner, la version d'avant revient, repart, et celle-ci n'est plus essayée.
pub fn replace(
    package: &Package,
    installation: &Path,
    data: &Path,
    start: impl Fn(&Path) -> bool,
) -> io::Result<()> {
    let executable = installation.join(EXECUTABLE);
    let result = match package.install(installation) {
        Ok(_) if start(&executable) => return Ok(()),
        Ok(replaced) => replaced.undo(),
        Err(error) => Err(error),
    };
    let remembered = refuse(data, package.version);
    start(&executable);
    result.and(remembered)
}

/// Un chemin du manifeste reste dans le dossier du paquet.
fn relative(path: &str) -> Option<PathBuf> {
    let safe = !path.is_empty()
        && path.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
        });
    safe.then(|| path.split('/').collect())
}

const NEW: &str = "new";
const OLD: &str = "old";

fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    name.into()
}

/// Les fichiers remplacés, et s'ils existaient avant.
#[derive(Debug, Default)]
pub struct Replaced(Vec<(PathBuf, bool)>);

impl Replaced {
    fn replace(&mut self, path: PathBuf) -> io::Result<()> {
        let old = beside(&path, OLD);
        let existed = match fs::rename(&path, &old) {
            Ok(()) => true,
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(error),
        };
        if let Err(error) = fs::rename(beside(&path, NEW), &path) {
            if existed {
                fs::rename(&old, &path)?;
            }
            return Err(error);
        }
        self.0.push((path, existed));
        Ok(())
    }

    /// Remet les fichiers d'avant.
    pub fn undo(self) -> io::Result<()> {
        for (path, existed) in self.0.into_iter().rev() {
            fs::remove_file(&path)?;
            if existed {
                fs::rename(beside(&path, OLD), &path)?;
            }
        }
        Ok(())
    }
}

/// Le dossier où `windows::update` prépare un paquet.
pub fn staging(data: &Path) -> PathBuf {
    data.join("update")
}

/// Retire les anciens fichiers et le paquet téléchargé une fois la nouvelle version lancée.
pub fn clean(installation: &Path, data: &Path) {
    let _ = fs::remove_dir_all(staging(data));
    let Ok(manifest) = Manifest::read(installation) else {
        return;
    };
    for file in manifest
        .files
        .iter()
        .filter_map(|file| relative(&file.path))
    {
        let _ = fs::remove_file(beside(&installation.join(file), OLD));
    }
    let _ = fs::remove_file(beside(&installation.join(MANIFEST), OLD));
}

/// `update.json` du dossier de données : la version qui n'a pas pu s'installer. Elle n'est plus
/// essayée ; la suivante le sera.
#[derive(Default, Serialize, Deserialize)]
struct Memory {
    refused: Option<String>,
}

const MEMORY: &str = "update.json";

pub fn refused(data: &Path) -> Option<Version> {
    let memory: Memory = serde_json::from_slice(&fs::read(data.join(MEMORY)).ok()?).ok()?;
    Version::parse(&memory.refused?)
}

fn refuse(data: &Path, version: Version) -> io::Result<()> {
    let memory = Memory {
        refused: Some(version.to_string()),
    };
    fs::write(data.join(MEMORY), serde_json::to_vec_pretty(&memory)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU32, Ordering};
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let path = std::env::temp_dir().join(format!(
                "pps-update-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// L'« empreinte » d'un fichier d'essai est son contenu.
    fn content(path: &Path) -> io::Result<String> {
        fs::read_to_string(path)
    }

    fn write_package(folder: &Path, version: &str, files: &[(&str, &str)]) {
        for (path, content) in files {
            let path = folder.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, content).unwrap();
        }
        let files: Vec<_> = files
            .iter()
            .map(|(path, content)| serde_json::json!({"path": path, "bytes": 1, "sha256": content}))
            .collect();
        let manifest = serde_json::json!({
            "schema_version": 1, "application": "PowerPlanSync", "version": version,
            "platform": "windows-x64", "files": files,
        });
        fs::write(folder.join(MANIFEST), manifest.to_string()).unwrap();
    }

    fn version(text: &str) -> Version {
        Version::parse(text).unwrap()
    }

    const FILES: [(&str, &str); 2] = [("power-plan-sync.exe", "neuf"), ("notices/a.txt", "n")];

    #[test]
    fn versions_compare_as_numbers_and_prereleases_are_refused() {
        assert!(version("0.10.0") > version("0.9.9"));
        for text in [
            "1.0",
            "1.0.0.0",
            "1.0.0-beta",
            "v1.0.0",
            "1..0",
            "+1.0.0",
            "",
        ] {
            assert_eq!(Version::parse(text), None, "{text}");
        }
    }

    #[test]
    fn the_archive_address_comes_from_the_version_only() {
        let json = br#"{"schema_version":1,"version":"0.2.0","archive":"https://ailleurs/x.zip","bytes":10,"sha256":"ab"}"#;
        assert_eq!(
            Archive::announced(json).unwrap().url(),
            "https://github.com/Thanaen/PowerPlanSync/releases/download/v0.2.0/PowerPlanSync-0.2.0-windows-x64.zip"
        );
    }

    #[test]
    fn a_strange_announcement_is_refused() {
        for json in [
            r#"{"schema_version":2,"version":"0.2.0","bytes":10,"sha256":"ab"}"#,
            r#"{"schema_version":1,"version":"../0.2.0","bytes":10,"sha256":"ab"}"#,
            r#"{"schema_version":1,"version":"0.2.0","bytes":0,"sha256":"ab"}"#,
            r#"{"schema_version":1,"version":"0.2.0","bytes":999999999,"sha256":"ab"}"#,
            "<html>",
        ] {
            assert!(Archive::announced(json.as_bytes()).is_err(), "{json}");
        }
    }

    #[test]
    fn only_an_extracted_package_updates_itself() {
        let folder = Folder::new();
        let executable = folder.0.join(EXECUTABLE);
        assert_eq!(installation(&executable), None);
        write_package(&folder.0, env!("CARGO_PKG_VERSION"), &FILES);
        assert_eq!(installation(&executable), Some(folder.0.clone()));
        write_package(&folder.0, "99.0.0", &FILES);
        assert_eq!(installation(&executable), None);
    }

    #[test]
    fn a_package_is_checked_before_use() {
        let folder = Folder::new();
        let root = folder.0.join(ARCHIVE_ROOT);
        let check = |wanted: &str| Package::verified(&folder.0, version(wanted), content);
        write_package(&root, "0.2.0", &FILES);
        assert!(check("0.2.0").is_ok());
        assert!(check("0.3.0").is_err());
        fs::write(root.join("notices/a.txt"), "changé").unwrap();
        assert!(check("0.2.0").is_err());
        write_package(&root, "0.2.0", &FILES[1..]);
        assert!(check("0.2.0").is_err());
    }

    #[test]
    fn a_package_path_never_leaves_its_folder() {
        for path in [
            "../a", "a/../b", "/a", "C:/a", "a\\b", "a//b", "", ".hidden", "a:b",
        ] {
            assert_eq!(relative(path), None, "{path}");
        }
        assert_eq!(relative("notices/a-b.txt"), Some("notices/a-b.txt".into()));
    }

    fn installed_and_package(folder: &Path) -> (PathBuf, Package) {
        let target = folder.join("installée");
        write_package(&target, "0.1.0", &[("power-plan-sync.exe", "ancien")]);
        write_package(&folder.join("reçu").join(ARCHIVE_ROOT), "0.2.0", &FILES);
        let package = Package::verified(&folder.join("reçu"), version("0.2.0"), content).unwrap();
        (target, package)
    }

    fn tree(folder: &Path) -> Vec<(PathBuf, String)> {
        let mut found = vec![];
        for entry in fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                found.extend(tree(&path));
            } else {
                found.push((path.clone(), fs::read_to_string(path).unwrap()));
            }
        }
        found.sort();
        found
    }

    #[test]
    fn installing_replaces_every_file_then_cleaning_removes_the_old_ones() {
        let folder = Folder::new();
        let (target, package) = installed_and_package(&folder.0);
        fs::write(target.join("à moi.txt"), "gardé").unwrap();
        package.install(&target).unwrap();
        assert_eq!(content(&target.join(EXECUTABLE)).unwrap(), "neuf");
        assert_eq!(
            content(&beside(&target.join(EXECUTABLE), OLD)).unwrap(),
            "ancien"
        );
        let data = folder.0.join("données");
        fs::create_dir_all(staging(&data)).unwrap();
        clean(&target, &data);
        assert!(!staging(&data).exists());
        let names: Vec<_> = tree(&target)
            .into_iter()
            .map(|(path, _)| path.strip_prefix(&target).unwrap().to_owned())
            .collect();
        let mut expected: Vec<PathBuf> = vec![
            MANIFEST.into(),
            Path::new("notices").join("a.txt"),
            EXECUTABLE.into(),
            "à moi.txt".into(),
        ];
        expected.sort();
        assert_eq!(names, expected);
    }

    #[test]
    fn undoing_or_failing_puts_the_previous_version_back() {
        let folder = Folder::new();
        let (target, package) = installed_and_package(&folder.0);
        let before = tree(&target);
        package.install(&target).unwrap().undo().unwrap();
        assert_eq!(tree(&target), before);

        // Le dernier fichier ne peut pas être remplacé : un dossier non vide occupe son ancien nom.
        let obstacle = beside(&target.join(MANIFEST), OLD);
        fs::create_dir(&obstacle).unwrap();
        fs::write(obstacle.join("x"), "").unwrap();
        assert!(package.install(&target).is_err());
        fs::remove_dir_all(&obstacle).unwrap();
        assert_eq!(tree(&target), before);
    }

    #[test]
    fn a_version_that_does_not_start_gives_way_to_the_previous_one() {
        let folder = Folder::new();
        let (target, package) = installed_and_package(&folder.0);
        let before = tree(&target);
        let started = std::cell::RefCell::new(vec![]);
        replace(&package, &target, &folder.0, |executable| {
            started.borrow_mut().push(content(executable).unwrap());
            started.borrow().len() > 1
        })
        .unwrap();
        assert_eq!(*started.borrow(), ["neuf", "ancien"]);
        assert_eq!(tree(&target), before);
        assert_eq!(refused(&folder.0), Some(package.version));
    }

    #[test]
    fn a_refused_version_is_remembered() {
        let folder = Folder::new();
        assert_eq!(refused(&folder.0), None);
        refuse(&folder.0, version("0.2.0")).unwrap();
        assert_eq!(refused(&folder.0), Some(version("0.2.0")));
    }
}
