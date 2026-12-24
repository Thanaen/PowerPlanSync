//! Réseau, empreinte et extraction pour la mise à jour (D21). Seul ce module ouvre une
//! connexion, par WinHTTP : Windows fournit TLS, ses certificats et le proxy du système.

use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::core::{Error, HSTRING, PCWSTR, w};

use crate::update::{
    ANNOUNCEMENT, ANNOUNCEMENT_LIMIT, Archive, Package, Version, postponed, refused, staging,
};

/// Cherche une version plus récente et la prépare dans `data`. Rend `None` s'il n'y a rien à
/// installer. Peut être lent : à appeler dans un thread à part.
pub fn fetch(data: &Path, installation: &Path) -> Result<Option<Package>, String> {
    if postponed(data, SystemTime::now()) {
        return Err("le dernier remplacement a échoué, nouvel essai sous 24 heures".into());
    }
    let mut json = vec![];
    if !download(ANNOUNCEMENT, ANNOUNCEMENT_LIMIT, &mut json)? {
        return Ok(None);
    }
    let archive = Archive::announced(&json)?;
    if archive.version <= Version::current() || refused(data) == Some(archive.version) {
        return Ok(None);
    }
    check_writable(installation)?;
    let folder = staging(data);
    let text = |error: io::Error| error.to_string();
    if folder.exists() {
        fs::remove_dir_all(&folder).map_err(text)?;
    }
    fs::create_dir_all(&folder).map_err(text)?;
    let zip = folder.join(ZIP);
    let mut file = File::create(&zip).map_err(text)?;
    if !download(&archive.url(), archive.bytes, &mut file)? {
        return Err("l'archive annoncée est introuvable".into());
    }
    drop(file);
    prepare(&folder, &archive).map(Some)
}

const ZIP: &str = "package.zip";

/// Extrait dans `folder` l'archive qu'il contient, si elle est celle annoncée.
fn prepare(folder: &Path, archive: &Archive) -> Result<Package, String> {
    let zip = folder.join(ZIP);
    if !sha256(&zip)
        .map_err(|error| error.to_string())?
        .eq_ignore_ascii_case(&archive.sha256)
    {
        return Err("l'archive n'a pas l'empreinte annoncée".into());
    }
    extract(folder)?;
    let _ = fs::remove_file(zip);
    Package::verified(folder, archive.version, sha256)
}

/// Un dossier protégé, comme `Program Files`, refuserait le remplacement : autant ne rien
/// télécharger.
fn check_writable(installation: &Path) -> Result<(), String> {
    let probe = installation.join("power-plan-sync.exe.new");
    File::create(&probe)
        .and_then(|_| fs::remove_file(&probe))
        .map_err(|error| format!("le dossier de l'application n'est pas modifiable : {error}"))
}

struct Handle(*mut c_void);

impl Handle {
    fn new(handle: *mut c_void) -> Result<Self, Error> {
        if handle.is_null() {
            Err(Error::from_thread())
        } else {
            Ok(Self(handle))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        let _ = unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// Écrit la réponse dans `output`. Rend faux si l'adresse n'existe pas, comme avant la première
/// version publiée.
fn download(url: &str, limit: u64, output: &mut impl Write) -> Result<bool, String> {
    let (host, path) = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split_once('/'))
        .ok_or("adresse invalide")?;
    let network = |error: Error| format!("GitHub est injoignable : {}", error.message());
    let agent = HSTRING::from(concat!("PowerPlanSync/", env!("CARGO_PKG_VERSION")));
    let (host, path) = (HSTRING::from(host), HSTRING::from(format!("/{path}")));
    let session = Handle::new(unsafe {
        WinHttpOpen(
            &agent,
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    })
    .map_err(network)?;
    let connection =
        Handle::new(unsafe { WinHttpConnect(session.0, &host, INTERNET_DEFAULT_HTTPS_PORT, 0) })
            .map_err(network)?;
    // WinHTTP suit les redirections de GitHub, mais jamais de HTTPS vers HTTP.
    let request = Handle::new(unsafe {
        WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &path,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    })
    .map_err(network)?;
    unsafe {
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(network)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(network)?;
    }
    let mut status = 0u32;
    let mut size = size_of::<u32>() as u32;
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut status).cast()),
            &mut size,
            std::ptr::null_mut(),
        )
    }
    .map_err(network)?;
    match status {
        200 => {}
        404 => return Ok(false),
        _ => return Err(format!("GitHub a répondu {status}")),
    }
    let mut buffer = vec![0u8; 64 * 1024];
    let mut total = 0u64;
    loop {
        let mut read = 0u32;
        unsafe {
            WinHttpReadData(
                request.0,
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
            )
        }
        .map_err(network)?;
        if read == 0 {
            return Ok(true);
        }
        total += u64::from(read);
        if total > limit {
            return Err("le téléchargement dépasse la taille prévue".into());
        }
        output
            .write_all(&buffer[..read as usize])
            .map_err(|error| error.to_string())?;
    }
}

/// Les fichiers d'un paquet tiennent en mémoire : l'archive est bornée à 64 Mio.
fn sha256(path: &Path) -> io::Result<String> {
    let mut bytes = vec![];
    File::open(path)?.read_to_end(&mut bytes)?;
    let mut hash = [0u8; 32];
    unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, &bytes, &mut hash) }
        .ok()
        .map_err(io::Error::other)?;
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// `tar.exe` fait partie de Windows 11 et lit les archives ZIP. Il refuse les chemins qui
/// sortent du dossier. Il lit mal certains caractères dans ses arguments : le nom du compte n'y
/// figure pas.
fn extract(folder: &Path) -> Result<(), String> {
    let status = Command::new(system_directory()?.join("tar.exe"))
        .args(["-xf", ZIP])
        .current_dir(folder)
        .creation_flags(CREATE_NO_WINDOW.0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|error| format!("l'extraction n'a pas pu démarrer : {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("l'archive n'a pas pu être extraite".into())
    }
}

fn system_directory() -> Result<PathBuf, String> {
    let mut buffer = [0u16; 260];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    buffer
        .get(..length)
        .filter(|path| !path.is_empty())
        .map(|path| String::from_utf16_lossy(path).into())
        .ok_or_else(|| "le dossier système est introuvable".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha256_matches_a_known_value() {
        let path = std::env::temp_dir().join(format!("pps-sha-{}", std::process::id()));
        fs::write(&path, b"abc").unwrap();
        let hash = sha256(&path).unwrap();
        fs::remove_file(&path).unwrap();
        assert_eq!(
            hash,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn running_executables_are_replaced_and_put_back() {
        const NAME: &str = "power-plan-sync.exe";
        let folder = std::env::temp_dir().join(format!("pps-running-{}", std::process::id()));
        let (target, new) = (folder.join("installée"), folder.join("reçu"));
        let program = system_directory().unwrap().join("ping.exe");
        let start = || {
            Command::new(target.join(NAME))
                .args(["-n", "60", "127.0.0.1"])
                .creation_flags(CREATE_NO_WINDOW.0)
                .stdout(Stdio::null())
                .spawn()
                .unwrap()
        };
        for folder in [&target, &new] {
            fs::create_dir_all(folder).unwrap();
            fs::copy(&program, folder.join(NAME)).unwrap();
        }
        // Des octets après la fin de l'image distinguent la nouvelle version.
        let mut file = File::options().append(true).open(new.join(NAME)).unwrap();
        file.write_all(b"neuf").unwrap();
        drop(file);
        let installed = || sha256(&target.join(NAME)).unwrap();
        let before = installed();

        let mut old_version = start();
        let replaced = Package::for_tests(&new, &[NAME]).install(&target).unwrap();
        assert_eq!(installed(), sha256(&new.join(NAME)).unwrap());
        let mut new_version = start();
        let undone = replaced.undo();
        let running = [&mut old_version, &mut new_version].map(|child| {
            let running = child.try_wait().unwrap().is_none();
            child.kill().unwrap();
            child.wait().unwrap();
            running
        });
        assert_eq!(running, [true, true]);
        undone.unwrap();
        assert_eq!(installed(), before);
        fs::remove_dir_all(&folder).unwrap();
    }

    /// Lancé avant chaque publication : un paquet que ce code refuserait bloquerait les mises à
    /// jour de toutes les installations.
    #[test]
    #[ignore = "demande un paquet assemblé dans PACKAGE_DIRECTORY"]
    fn the_assembled_package_is_accepted_and_installed() {
        let assembled = PathBuf::from(std::env::var_os("PACKAGE_DIRECTORY").unwrap());
        let archive = Archive::announced(&fs::read(assembled.join("update.json")).unwrap());
        let archive = archive.unwrap();
        let name = archive.url().rsplit_once('/').unwrap().1.to_owned();
        let folder = std::env::temp_dir().join(format!("pps-é-Ж-包-{}", std::process::id()));
        let target = folder.join("installée");
        fs::create_dir_all(&target).unwrap();
        let bytes = fs::copy(assembled.join(name), folder.join(ZIP)).unwrap();
        assert_eq!(bytes, archive.bytes);

        let package = prepare(&folder, &archive).unwrap();
        package.install(&target).unwrap();
        let executable = target.join("power-plan-sync.exe");
        assert_eq!(crate::update::installation(&executable), Some(target));
        fs::remove_dir_all(&folder).unwrap();
    }

    /// Ouvre une vraie connexion : lancé à la main.
    #[test]
    #[ignore = "réseau"]
    fn github_answers_over_https() {
        let mut body = vec![];
        let url = "https://github.com/Thanaen/PowerPlanSync/raw/main/LICENSE";
        assert_eq!(download(url, 16 * 1024, &mut body), Ok(true));
        assert!(body.starts_with(b"MIT License"));
        assert!(download(url, 10, &mut vec![]).is_err());
        let missing = "https://github.com/Thanaen/PowerPlanSync/raw/main/absent";
        assert_eq!(download(missing, 1024, &mut vec![]), Ok(false));
    }
}
