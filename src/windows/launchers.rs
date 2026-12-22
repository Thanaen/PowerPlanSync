use crate::launchers::{Catalogue, Hive, Registry, Sources, read_catalogue};
use std::io;
use windows::Win32::Foundation::{ERROR_NO_MORE_ITEMS, ERROR_SUCCESS, WIN32_ERROR};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, RRF_RT_REG_SZ, RegCloseKey,
    RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows::core::{HSTRING, PWSTR};

/// Jeux installés sur ce PC. Peut être lent : à appeler dans un thread temporaire (D20).
pub fn installed_games() -> Catalogue {
    read_catalogue(&Sources {
        registry: &SystemRegistry,
        program_data: std::env::var_os("ProgramData").map(Into::into),
    })
}

/// Registre de ce PC, ouvert en lecture seule.
pub struct SystemRegistry;

struct OpenKey(HKEY);
impl Drop for OpenKey {
    fn drop(&mut self) {
        let _ = unsafe { RegCloseKey(self.0) };
    }
}

impl Registry for SystemRegistry {
    fn subkeys(&self, hive: Hive, key: &str) -> io::Result<Vec<String>> {
        /// Windows limite un nom de clé à 255 caractères.
        const NAME_CAPACITY: usize = 256;
        let mut handle = HKEY::default();
        check(unsafe {
            RegOpenKeyExW(root(hive), &HSTRING::from(key), None, KEY_READ, &mut handle)
        })?;
        let key = OpenKey(handle);
        let mut names = Vec::new();
        for index in 0.. {
            let mut name = [0_u16; NAME_CAPACITY];
            let mut length = NAME_CAPACITY as u32;
            let status = unsafe {
                RegEnumKeyExW(
                    key.0,
                    index,
                    Some(PWSTR(name.as_mut_ptr())),
                    &mut length,
                    None,
                    None,
                    None,
                    None,
                )
            };
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            check(status)?;
            names.push(String::from_utf16_lossy(&name[..length as usize]));
        }
        Ok(names)
    }

    fn text(&self, hive: Hive, key: &str, value: &str) -> io::Result<String> {
        let (key, value) = (HSTRING::from(key), HSTRING::from(value));
        let read = |buffer: Option<*mut u16>, size: &mut u32| {
            check(unsafe {
                RegGetValueW(
                    root(hive),
                    &key,
                    &value,
                    RRF_RT_REG_SZ,
                    None,
                    buffer.map(|buffer| buffer.cast()),
                    Some(size),
                )
            })
        };
        let mut size = 0;
        read(None, &mut size)?;
        let mut wide = vec![0_u16; (size as usize).div_ceil(2)];
        read(Some(wide.as_mut_ptr()), &mut size)?;
        let end = wide.iter().position(|unit| *unit == 0);
        Ok(String::from_utf16_lossy(&wide[..end.unwrap_or(wide.len())]))
    }
}

fn root(hive: Hive) -> HKEY {
    match hive {
        Hive::LocalMachine => HKEY_LOCAL_MACHINE,
        Hive::CurrentUser => HKEY_CURRENT_USER,
    }
}

fn check(status: WIN32_ERROR) -> io::Result<()> {
    if status == ERROR_SUCCESS {
        Ok(())
    } else {
        Err(io::Error::from_raw_os_error(status.0 as i32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion";

    #[test]
    fn the_registry_of_this_pc_is_read() {
        let keys = SystemRegistry.subkeys(Hive::LocalMachine, WINDOWS).unwrap();
        assert!(keys.iter().any(|key| key.eq_ignore_ascii_case("Uninstall")));
        let files = SystemRegistry
            .text(Hive::LocalMachine, WINDOWS, "ProgramFilesDir")
            .unwrap();
        assert!(std::path::Path::new(&files).is_dir());
    }

    #[test]
    fn a_missing_key_or_value_is_not_found() {
        let missing = r"Software\PowerPlanSync\Absent";
        let errors = [
            SystemRegistry
                .subkeys(Hive::CurrentUser, missing)
                .unwrap_err(),
            SystemRegistry
                .text(Hive::CurrentUser, missing, "x")
                .unwrap_err(),
            SystemRegistry
                .text(Hive::LocalMachine, WINDOWS, "PowerPlanSyncAbsent")
                .unwrap_err(),
        ];
        assert!(errors.iter().all(|e| e.kind() == io::ErrorKind::NotFound));
    }

    /// N'affiche que des nombres : le nom d'un jeu installé ne sort pas du PC.
    #[test]
    #[ignore = "lit les lanceurs de ce PC"]
    fn count_the_games_of_this_pc() {
        let start = std::time::Instant::now();
        let catalogue = installed_games();
        println!("durée : {} ms", start.elapsed().as_millis());
        println!(
            "omis : {} ; ignorés : {:?}",
            catalogue.omitted, catalogue.ignored
        );
        for games in catalogue.games.chunk_by(|a, b| a.launcher == b.launcher) {
            let count = |test: fn(&crate::launchers::InstalledGame) -> bool| {
                games.iter().filter(|game| test(game)).count()
            };
            println!(
                "{} : {} jeux, {} déclarés, {} proposés, {} sans candidat",
                games[0].launcher.name(),
                games.len(),
                count(|game| game.declared.is_some()),
                count(|game| game.proposed().is_some()),
                count(|game| game.candidates.is_empty()),
            );
        }
    }
}
