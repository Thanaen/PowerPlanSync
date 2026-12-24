//! Réseau, empreinte et extraction pour la mise à jour (D21). Seul ce module ouvre une
//! connexion, par WinHTTP : Windows fournit TLS, ses certificats et le proxy du système.

use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows::Win32::System::Threading::CREATE_NO_WINDOW;
use windows::core::{Error, HSTRING, PCWSTR, w};

use crate::update::{
    ANNOUNCEMENT, ANNOUNCEMENT_LIMIT, Archive, Package, Version, refused, staging,
};

/// Cherche une version plus récente et la prépare dans `data`. Rend `None` s'il n'y a rien à
/// installer. Peut être lent : à appeler dans un thread à part.
pub fn fetch(data: &Path, installation: &Path) -> Result<Option<Package>, String> {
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
    let zip = folder.join("package.zip");
    let mut file = File::create(&zip).map_err(text)?;
    if !download(&archive.url(), archive.bytes, &mut file)? {
        return Err("l'archive annoncée est introuvable".into());
    }
    drop(file);
    prepare(&zip, &folder, &archive).map(Some)
}

/// Extrait dans `folder` l'archive reçue, si elle est celle annoncée.
fn prepare(zip: &Path, folder: &Path, archive: &Archive) -> Result<Package, String> {
    let text = |error: io::Error| error.to_string();
    if !sha256(zip)
        .map_err(text)?
        .eq_ignore_ascii_case(&archive.sha256)
    {
        return Err("l'archive n'a pas l'empreinte annoncée".into());
    }
    extract(zip, folder)?;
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
/// sortent de `folder`.
fn extract(archive: &Path, folder: &Path) -> Result<(), String> {
    let mut buffer = [0u16; 260];
    let length = unsafe { GetSystemDirectoryW(Some(&mut buffer)) } as usize;
    let system = buffer
        .get(..length)
        .filter(|path| !path.is_empty())
        .map(String::from_utf16_lossy)
        .ok_or("le dossier système est introuvable")?;
    let status = Command::new(PathBuf::from(system).join("tar.exe"))
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(folder)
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

    /// Lancé avant chaque publication : un paquet que ce code refuserait bloquerait les mises à
    /// jour de toutes les installations.
    #[test]
    #[ignore = "demande un paquet assemblé dans PACKAGE_DIRECTORY"]
    fn the_assembled_package_is_accepted_and_installed() {
        let assembled = PathBuf::from(std::env::var_os("PACKAGE_DIRECTORY").unwrap());
        let archive = Archive::announced(&fs::read(assembled.join("update.json")).unwrap());
        let archive = archive.unwrap();
        let name = archive.url().rsplit_once('/').unwrap().1.to_owned();
        let folder = std::env::temp_dir().join(format!("pps-package-{}", std::process::id()));
        let target = folder.join("installée");
        fs::create_dir_all(&target).unwrap();
        let zip = folder.join("package.zip");
        let bytes = fs::copy(assembled.join(name), &zip).unwrap();
        assert_eq!(bytes, archive.bytes);

        let package = prepare(&zip, &folder, &archive).unwrap();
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
