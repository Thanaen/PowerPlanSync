use std::collections::HashMap;
use std::ffi::{OsStr, OsString, c_void};
use std::fmt;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use crate::domain::{self, AppRule, ExecutablePath};
use crate::other_file::SeenFiles;
use windows::Win32::Foundation::{
    CloseHandle, ERROR_NO_MORE_FILES, FILETIME, HANDLE, NTSTATUS, STATUS_INFO_LENGTH_MISMATCH,
    UNICODE_STRING,
};
use windows::Win32::Globalization::{
    CSTR_EQUAL, CompareStringOrdinal, LCMAP_UPPERCASE, LCMapStringEx, LOCALE_NAME_INVARIANT,
};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
use windows::Win32::System::Threading::{
    GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    QueryFullProcessImageNameW,
};
use windows::core::HRESULT;
use windows::core::PWSTR;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct ProcessKey {
    pub pid: u32,
    pub creation_time: u64,
    pub session_id: u32,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessInstance {
    pub key: ProcessKey,
    pub image_name: OsString,
    pub executable_path: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessIssue {
    pub pid: u32,
    pub image_name: OsString,
    pub reason: String,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ProcessSnapshot {
    pub verified: Vec<ProcessInstance>,
    pub uncertain: Vec<ProcessIssue>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunningApp {
    pub image_name: OsString,
    pub executable_path: PathBuf,
}

pub struct RunningApps {
    pub verified: Vec<RunningApp>,
    pub inaccessible: Vec<OsString>,
}

#[derive(Debug)]
pub struct SnapshotError(windows::core::Error);

impl fmt::Display for SnapshotError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "snapshot des processus impossible: {}", self.0)
    }
}

impl std::error::Error for SnapshotError {}

struct OwnedHandle(HANDLE);

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

pub fn snapshot_named(names: &[OsString]) -> Result<ProcessSnapshot, SnapshotError> {
    snapshot_named_in_session(names, None)
}

pub fn snapshot_named_in_session(
    names: &[OsString],
    session_id: Option<u32>,
) -> Result<ProcessSnapshot, SnapshotError> {
    snapshot_matching(session_id, |image_name| {
        names.is_empty()
            || names
                .iter()
                .any(|candidate| os_eq_ignore_case(candidate, image_name))
    })
}

fn snapshot_matching(
    session_id: Option<u32>,
    expected: impl Fn(&OsString) -> bool,
) -> Result<ProcessSnapshot, SnapshotError> {
    let mut result = ProcessSnapshot::default();
    for_each_process(|pid, image_name| {
        if !expected(&image_name) {
            return;
        }
        let process_session = process_session_id(pid);
        let belongs_to_session = !matches!(
            (session_id, &process_session),
            (Some(expected), Ok(actual)) if expected != *actual
        );
        if !belongs_to_session {
            return;
        }
        match process_session.and_then(|session| inspect_process(pid, image_name.clone(), session))
        {
            Ok(instance) => result.verified.push(instance),
            Err(reason) => result.uncertain.push(ProcessIssue {
                pid,
                image_name,
                reason,
            }),
        }
    })?;
    Ok(result)
}

/// La liste de base coûte bien moins que Toolhelp, qui relève aussi chaque thread et réveille les
/// processeurs au repos. Windows 11 ne la donne que depuis la version 26100.4770.
fn for_each_process(mut each: impl FnMut(u32, OsString)) -> Result<(), SnapshotError> {
    match basic_processes(8 * 1024) {
        Some(processes) => {
            for (pid, image_name) in processes {
                each(pid, image_name);
            }
            Ok(())
        }
        None => toolhelp_processes(each),
    }
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtQuerySystemInformation(
        class: i32,
        information: *mut c_void,
        length: u32,
        returned: *mut u32,
    ) -> NTSTATUS;
}

const SYSTEM_BASIC_PROCESS_INFORMATION: i32 = 252;

/// `SYSTEM_BASICPROCESS_INFORMATION` de `winternl.h`.
#[repr(C)]
struct BasicProcess {
    next_entry_offset: u32,
    pid: HANDLE,
    parent_pid: HANDLE,
    sequence_number: u64,
    image_name: UNICODE_STRING,
}

/// `None` si cette version de Windows ne donne pas la liste de base, ou si sa lecture échoue.
/// `capacity` est la première taille essayée, en mots de 8 octets.
fn basic_processes(capacity: usize) -> Option<Vec<(u32, OsString)>> {
    let mut buffer = vec![0_u64; capacity];
    let mut returned = 0;
    loop {
        let status = unsafe {
            NtQuerySystemInformation(
                SYSTEM_BASIC_PROCESS_INFORMATION,
                buffer.as_mut_ptr().cast(),
                size_of_val(buffer.as_slice()) as u32,
                &mut returned,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH && buffer.len() < 1024 * 1024 {
            // Des processus ont pu démarrer entre deux lectures : le tampon double.
            buffer.resize(buffer.len() * 2, 0);
            continue;
        }
        if status.is_err() || returned == 0 {
            return None;
        }
        break;
    }
    let base = buffer.as_ptr() as usize;
    let written = returned as usize;
    let mut processes = Vec::new();
    let mut offset = 0;
    loop {
        // Windows aligne chaque entrée sur 8 octets et place les noms dans ce même tampon. Une
        // autre disposition ne doit rien faire lire au-delà : Toolhelp prend le relais.
        if offset % 8 != 0 || offset + size_of::<BasicProcess>() > written {
            return None;
        }
        let entry = unsafe { &*buffer.as_ptr().byte_add(offset).cast::<BasicProcess>() };
        let name = &entry.image_name;
        // Le processus inactif n'a ni nom ni fichier.
        if !name.Buffer.is_null() {
            let start = (name.Buffer.0 as usize).checked_sub(base)?;
            if start % 2 != 0 || start.checked_add(usize::from(name.Length))? > written {
                return None;
            }
            let units =
                unsafe { std::slice::from_raw_parts(name.Buffer.0, usize::from(name.Length) / 2) };
            processes.push((entry.pid.0 as usize as u32, OsString::from_wide(units)));
        }
        if entry.next_entry_offset == 0 {
            return Some(processes);
        }
        offset += entry.next_entry_offset as usize;
    }
}

fn toolhelp_processes(mut each: impl FnMut(u32, OsString)) -> Result<(), SnapshotError> {
    let handle = OwnedHandle(
        unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) }.map_err(SnapshotError)?,
    );
    let mut entry = PROCESSENTRY32W {
        dwSize: size_of::<PROCESSENTRY32W>() as u32,
        ..Default::default()
    };
    let mut next = unsafe { Process32FirstW(handle.0, &mut entry) };
    loop {
        match next {
            Ok(()) => each(
                entry.th32ProcessID,
                nul_terminated_os_string(&entry.szExeFile),
            ),
            Err(error) if is_end_of_snapshot(&error) => return Ok(()),
            Err(error) => return Err(SnapshotError(error)),
        }
        next = unsafe { Process32NextW(handle.0, &mut entry) };
    }
}

/// Les fichiers des règles activées, préparés une fois par fichier suivi : normaliser un chemin
/// ouvre le fichier, et 20 logiciels peuvent en avoir 340 (D20).
#[derive(Default)]
pub struct ExpectedFiles {
    /// Du chemin normalisé vers celui de la règle, que compare le moteur.
    followed: HashMap<Vec<u16>, ExecutablePath>,
    others: HashMap<Vec<u16>, ExecutablePath>,
    /// Les noms attendus et les fichiers suivis qui les portent, aucun pour un autre fichier.
    names: HashMap<Vec<u16>, Vec<ExecutablePath>>,
    /// Le chemin normalisé et le nom de chaque fichier, repris tant que sa règle reste activée.
    prepared: HashMap<Vec<u16>, (Vec<u16>, Vec<u16>)>,
}

/// Une observation, prête pour le moteur et pour le message « autre fichier ».
#[derive(Debug, Default)]
pub struct FileObservation {
    /// Les seuls processus que voit le moteur : ceux d'un fichier suivi.
    pub verified: Vec<domain::ProcessInstance>,
    pub uncertain_pids: Vec<u32>,
    pub seen: SeenFiles,
}

enum Expected {
    Followed(ExecutablePath),
    Other(ExecutablePath),
}

impl ExpectedFiles {
    pub fn new(rules: &[AppRule]) -> Self {
        Self::default().with_rules(rules)
    }

    /// Les fichiers de ces règles. Ceux déjà préparés ne sont pas rouverts : sur un partage
    /// réseau muet, une seule ouverture bloque le suivi une vingtaine de secondes.
    pub fn with_rules(&self, rules: &[AppRule]) -> Self {
        let mut files = Self::default();
        for rule in rules.iter().filter(|rule| rule.enabled) {
            let (path, name) = self.prepare(&rule.executable, &mut files.prepared);
            files
                .names
                .entry(name)
                .or_default()
                .push(rule.executable.clone());
            // Deux écritures d'un même fichier : la première règle décide.
            files
                .followed
                .entry(path)
                .or_insert_with(|| rule.executable.clone());
            for alternative in &rule.alternatives {
                let (path, name) = self.prepare(alternative, &mut files.prepared);
                files.names.entry(name).or_default();
                files
                    .others
                    .entry(path)
                    .or_insert_with(|| alternative.clone());
            }
        }
        files
    }

    fn prepare(
        &self,
        file: &ExecutablePath,
        kept: &mut HashMap<Vec<u16>, (Vec<u16>, Vec<u16>)>,
    ) -> (Vec<u16>, Vec<u16>) {
        kept.entry(file.0.clone())
            .or_insert_with(|| {
                let known = self.prepared.get(&file.0).cloned();
                known.unwrap_or_else(|| prepared(file))
            })
            .clone()
    }

    fn find(&self, path: &Path) -> std::io::Result<Option<Expected>> {
        let lookup = |units: &[u16]| {
            let followed = self.followed.get(units).cloned().map(Expected::Followed);
            followed.or_else(|| self.others.get(units).cloned().map(Expected::Other))
        };
        // Windows donne presque toujours l'écriture normalisée : le fichier n'est ouvert que
        // pour un homonyme.
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        if let Some(found) = fold(&units).ok().and_then(|units| lookup(&units)) {
            return Ok(Some(found));
        }
        Ok(lookup(&normalized_path_units(path)?))
    }

    fn named(&self, image_name: &OsStr) -> Option<&Vec<ExecutablePath>> {
        let units: Vec<u16> = image_name.encode_wide().collect();
        self.names.get(&fold(&units).ok()?)
    }

    /// Range les processus dont le nom est attendu. Un processus illisible ne compte que s'il
    /// porte le nom d'un fichier suivi (FR-023).
    pub fn sort(&self, snapshot: ProcessSnapshot) -> FileObservation {
        let mut result = FileObservation::default();
        result.seen.complete = true;
        let mut uncertain: Vec<_> = snapshot
            .uncertain
            .into_iter()
            .map(|issue| (issue.pid, issue.image_name))
            .collect();
        for process in snapshot.verified {
            match self.find(&process.executable_path) {
                Ok(Some(Expected::Followed(executable))) => {
                    result.seen.followed.push(executable.clone());
                    result.verified.push(domain::ProcessInstance {
                        key: domain::ProcessKey {
                            pid: process.key.pid,
                            creation_time: process.key.creation_time,
                            session_id: process.key.session_id,
                        },
                        executable,
                    });
                }
                Ok(Some(Expected::Other(file))) => result.seen.others.push(file),
                Ok(None) => {}
                Err(_) => uncertain.push((process.key.pid, process.image_name)),
            }
        }
        for (pid, image_name) in uncertain {
            if let Some(files) = self.named(&image_name).filter(|files| !files.is_empty()) {
                result.uncertain_pids.push(pid);
                result.seen.uncertain.extend(files.iter().cloned());
            }
        }
        result
    }
}

/// Le chemin normalisé et le nom d'un fichier de la configuration. Un chemin que Windows refuse
/// reste tel quel et ne correspondra à aucun processus. Un fichier d'un partage réseau n'est pas
/// ouvert : son chemin a été résolu à l'ajout, et un partage éteint bloquerait une vingtaine de
/// secondes le démarrage et le suivi.
fn prepared(file: &ExecutablePath) -> (Vec<u16>, Vec<u16>) {
    let on_share = file.0.starts_with(&[u16::from(b'\\'); 2]);
    let units = if on_share {
        fold(&file.0)
    } else {
        normalized_path_units(&PathBuf::from(OsString::from_wide(&file.0)))
    }
    .unwrap_or_else(|_| file.0.clone());
    let start = units.iter().rposition(|unit| *unit == u16::from(b'\\'));
    let name = units[start.map_or(0, |start| start + 1)..].to_vec();
    (units, name)
}

/// Lit le chemin des seuls processus dont le nom est attendu.
pub fn observe_files(
    expected: &ExpectedFiles,
    session_id: u32,
) -> Result<FileObservation, SnapshotError> {
    snapshot_matching(Some(session_id), |name| expected.named(name).is_some())
        .map(|snapshot| expected.sort(snapshot))
}

/// Le nom d'un fichier tel qu'il s'écrit sur le disque : les règles le gardent en majuscules.
pub fn name_on_disk(file: &ExecutablePath) -> String {
    let path = PathBuf::from(OsString::from_wide(&file.0));
    let path = std::fs::canonicalize(&path).unwrap_or(path);
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}

/// Une entrée par exécutable vérifiable de la session, puis les noms de ceux qui ne le sont
/// pas : le sélecteur les montre sans jamais les proposer. Un logiciel multiprocessus
/// (navigateur, Electron) n'apparaît qu'une fois.
pub fn running_apps(session_id: u32) -> Result<RunningApps, SnapshotError> {
    let snapshot = snapshot_named_in_session(&[], Some(session_id))?;
    let mut inaccessible: Vec<OsString> = Vec::new();
    for issue in snapshot.uncertain {
        if !inaccessible.contains(&issue.image_name) {
            inaccessible.push(issue.image_name);
        }
    }
    let mut seen = std::collections::HashSet::new();
    let verified = snapshot
        .verified
        .into_iter()
        .filter(|process| {
            let key = normalized_path_units(&process.executable_path)
                .unwrap_or_else(|_| process.executable_path.as_os_str().encode_wide().collect());
            seen.insert(key)
        })
        .map(|process| RunningApp {
            image_name: process.image_name,
            executable_path: process.executable_path,
        })
        .collect();
    Ok(RunningApps {
        verified,
        inaccessible,
    })
}

fn inspect_process(
    pid: u32,
    image_name: OsString,
    session_id: u32,
) -> Result<ProcessInstance, String> {
    let process = OwnedHandle(
        unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
            .map_err(|error| error.to_string())?,
    );
    let mut path = vec![0_u16; 32_768];
    let mut path_len = path.len() as u32;
    unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut path_len,
        )
    }
    .map_err(|error| error.to_string())?;
    path.truncate(path_len as usize);

    let mut creation = FILETIME::default();
    let mut exit = FILETIME::default();
    let mut kernel = FILETIME::default();
    let mut user = FILETIME::default();
    unsafe { GetProcessTimes(process.0, &mut creation, &mut exit, &mut kernel, &mut user) }
        .map_err(|error| error.to_string())?;
    Ok(ProcessInstance {
        key: ProcessKey {
            pid,
            creation_time: filetime_to_u64(creation),
            session_id,
        },
        image_name,
        executable_path: PathBuf::from(OsString::from_wide(&path)),
    })
}

fn process_session_id(pid: u32) -> Result<u32, String> {
    let mut session_id = 0;
    unsafe { ProcessIdToSessionId(pid, &mut session_id) }.map_err(|error| error.to_string())?;
    Ok(session_id)
}

pub fn paths_equal(left: &std::path::Path, right: &std::path::Path) -> bool {
    let Ok(left) = normalized_path_units(left) else {
        return false;
    };
    let Ok(right) = normalized_path_units(right) else {
        return false;
    };
    unsafe { CompareStringOrdinal(&left, &right, true) == CSTR_EQUAL }
}

pub fn normalized_path_units(path: &std::path::Path) -> std::io::Result<Vec<u16>> {
    if !path.is_absolute() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "le chemin doit être absolu",
        ));
    }
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let wide: Vec<u16> = canonical.as_os_str().encode_wide().collect();
    const VERBATIM_PREFIX: [u16; 4] = [b'\\' as u16, b'\\' as u16, b'?' as u16, b'\\' as u16];
    const VERBATIM_UNC_PREFIX: [u16; 8] = [
        b'\\' as u16,
        b'\\' as u16,
        b'?' as u16,
        b'\\' as u16,
        b'U' as u16,
        b'N' as u16,
        b'C' as u16,
        b'\\' as u16,
    ];
    let source = if let Some(rest) = wide.strip_prefix(&VERBATIM_UNC_PREFIX) {
        let mut unc = Vec::with_capacity(rest.len() + 2);
        unc.extend([b'\\' as u16, b'\\' as u16]);
        unc.extend_from_slice(rest);
        unc
    } else {
        wide.strip_prefix(&VERBATIM_PREFIX)
            .unwrap_or(&wide)
            .to_vec()
    };
    if source.contains(&0) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "le chemin contient un caractère nul",
        ));
    }
    fold(&source)
}

/// Les majuscules de Windows, pour comparer deux noms sans tenir compte de la casse.
fn fold(source: &[u16]) -> std::io::Result<Vec<u16>> {
    let mut folded = vec![0_u16; source.len()];
    let written = unsafe {
        LCMapStringEx(
            LOCALE_NAME_INVARIANT,
            LCMAP_UPPERCASE,
            source,
            Some(&mut folded),
            None,
            None,
            windows::Win32::Foundation::LPARAM(0),
        )
    };
    if written == 0 {
        return Err(std::io::Error::last_os_error());
    }
    folded.truncate(written as usize);
    Ok(folded)
}

fn os_eq_ignore_case(left: &OsString, right: &OsString) -> bool {
    let left: Vec<u16> = left.encode_wide().collect();
    let right: Vec<u16> = right.encode_wide().collect();
    unsafe { CompareStringOrdinal(&left, &right, true) == CSTR_EQUAL }
}

fn is_end_of_snapshot(error: &windows::core::Error) -> bool {
    error.code() == HRESULT::from_win32(ERROR_NO_MORE_FILES.0)
}

fn nul_terminated_os_string(buffer: &[u16]) -> OsString {
    let len = buffer
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(buffer.len());
    OsString::from_wide(&buffer[..len])
}

fn filetime_to_u64(value: FILETIME) -> u64 {
    (u64::from(value.dwHighDateTime) << 32) | u64::from(value.dwLowDateTime)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filetime_combines_both_halves() {
        let value = FILETIME {
            dwLowDateTime: 0x89ab_cdef,
            dwHighDateTime: 0x0123_4567,
        };
        assert_eq!(filetime_to_u64(value), 0x0123_4567_89ab_cdef);
    }

    #[test]
    fn nul_terminated_name_ignores_tail() {
        let name = nul_terminated_os_string(&[65, 66, 0, 67]);
        assert_eq!(name, OsString::from("AB"));
    }

    /// D'autres processus démarrent et s'arrêtent pendant l'essai : seuls ceux que Toolhelp voit
    /// avant et après la liste de base doivent s'y trouver, sous le même nom. Le tampon de départ,
    /// trop petit, doit grandir.
    #[test]
    fn the_basic_list_names_the_same_processes_as_toolhelp() {
        let toolhelp = || {
            let mut all = std::collections::HashSet::new();
            toolhelp_processes(|pid, name| {
                all.insert((pid, name));
            })
            .unwrap();
            all
        };
        let before = toolhelp();
        let Some(basic) = basic_processes(16) else {
            eprintln!("non exécuté : cette version de Windows n'a pas la liste de base");
            return;
        };
        let after = toolhelp();
        let basic: std::collections::HashSet<_> = basic.into_iter().collect();
        assert!(basic.iter().any(|(pid, _)| *pid == std::process::id()));
        for process in before.intersection(&after).filter(|(pid, _)| *pid != 0) {
            assert!(basic.contains(process), "{process:?} is missing");
        }
    }

    #[test]
    fn basename_filter_uses_windows_case_rules() {
        assert!(os_eq_ignore_case(
            &OsString::from("DEMO_TARGET.EXE"),
            &OsString::from("demo_target.exe")
        ));
        assert!(!os_eq_ignore_case(
            &OsString::from("demo_target.exe"),
            &OsString::from("fixture_launcher.exe")
        ));
    }

    #[test]
    fn path_comparison_uses_windows_case_rules() {
        assert!(paths_equal(
            std::path::Path::new(r"C:\Jeux\demo_target.exe"),
            std::path::Path::new(r"c:\jeux\DEMO_TARGET.EXE")
        ));
        assert!(!paths_equal(
            std::path::Path::new(r"C:\Jeux\demo_target.exe"),
            std::path::Path::new(r"C:\Autre\demo_target.exe")
        ));
    }

    #[test]
    fn normalized_units_preserve_unc_roots_and_reject_relative_paths() {
        // Un serveur inconnu serait cherché sur le réseau pendant plusieurs secondes.
        let path = std::path::Path::new(r"\\?\UNC\localhost\absent\game.exe");
        let units = normalized_path_units(path).unwrap();
        assert_eq!(
            String::from_utf16_lossy(&units),
            r"\\LOCALHOST\ABSENT\GAME.EXE"
        );
        assert_eq!(
            normalized_path_units(std::path::Path::new("game.exe"))
                .unwrap_err()
                .kind(),
            std::io::ErrorKind::InvalidInput
        );
    }

    fn rule(id: u64, executable: &str, alternatives: &[&str]) -> AppRule {
        let stored = |path: &str| ExecutablePath(normalized_path_units(Path::new(path)).unwrap());
        AppRule {
            id: domain::RuleId(id),
            label: String::new(),
            executable: stored(executable),
            plan: domain::PlanId(1),
            enabled: true,
            alternatives: alternatives.iter().map(|path| stored(path)).collect(),
        }
    }

    fn running(pid: u32, path: &str) -> ProcessInstance {
        ProcessInstance {
            key: ProcessKey {
                pid,
                creation_time: 1,
                session_id: 1,
            },
            image_name: Path::new(path).file_name().unwrap().into(),
            executable_path: path.into(),
        }
    }

    fn unreadable(pid: u32, name: &str) -> ProcessIssue {
        ProcessIssue {
            pid,
            image_name: name.into(),
            reason: "accès refusé".into(),
        }
    }

    #[test]
    fn only_followed_files_reach_the_engine() {
        let rules = [
            rule(1, r"C:\Absent\jeu.exe", &[r"C:\Absent\jeu_dx11.exe"]),
            rule(2, r"C:\Absent\autre.exe", &[r"C:\Absent\jeu.exe"]),
        ];
        let expected = ExpectedFiles::new(&rules);
        let result = expected.sort(ProcessSnapshot {
            verified: vec![
                running(1, r"c:\absent\JEU.exe"),
                running(2, r"C:\Absent\Jeu_DX11.exe"),
                running(3, r"C:\Ailleurs\jeu.exe"),
            ],
            uncertain: vec![],
        });
        assert_eq!(result.verified.len(), 1);
        assert_eq!(result.verified[0].key.pid, 1);
        assert_eq!(result.verified[0].executable, rules[0].executable);
        assert_eq!(result.seen.followed, [rules[0].executable.clone()]);
        assert_eq!(result.seen.others, rules[0].alternatives);
        assert!(result.uncertain_pids.is_empty() && result.seen.complete);
    }

    #[test]
    fn an_unreadable_process_counts_only_with_the_name_of_a_followed_file() {
        let rules = [rule(1, r"C:\Absent\jeu.exe", &[r"C:\Absent\jeu_dx11.exe"])];
        let expected = ExpectedFiles::new(&rules);
        assert!(expected.named(OsStr::new("Jeu_dx11.exe")).is_some());
        assert!(expected.named(OsStr::new("inconnu.exe")).is_none());
        let result = expected.sort(ProcessSnapshot {
            verified: vec![],
            uncertain: vec![unreadable(7, "JEU_DX11.EXE"), unreadable(8, "jeu.EXE")],
        });
        assert_eq!(result.uncertain_pids, [8]);
        assert_eq!(result.seen.uncertain, [rules[0].executable.clone()]);
        assert!(result.seen.others.is_empty());
    }

    #[test]
    fn files_of_a_disabled_rule_are_not_expected() {
        let mut off = rule(1, r"C:\Absent\jeu.exe", &[r"C:\Absent\jeu_dx11.exe"]);
        off.enabled = false;
        let expected = ExpectedFiles::new(&[off]);
        assert!(expected.names.is_empty() && expected.followed.is_empty());
    }

    /// 192.0.2.0/24 est réservé à la documentation : aucun serveur n'y répond.
    #[test]
    fn a_file_on_an_unreachable_share_is_followed_without_being_opened() {
        let path = r"\\192.0.2.1\Jeux\jeu.exe";
        let mut followed = rule(1, r"C:\Absent\jeu.exe", &[]);
        followed.executable = ExecutablePath(path.encode_utf16().collect());
        let start = std::time::Instant::now();
        let expected = ExpectedFiles::new(std::slice::from_ref(&followed));
        let elapsed = start.elapsed();
        assert!(elapsed.as_secs() < 5, "the share was opened: {elapsed:?}");
        let result = expected.sort(ProcessSnapshot {
            verified: vec![running(7, path)],
            uncertain: vec![],
        });
        assert_eq!(result.seen.followed, [followed.executable]);
    }

    /// Le fichier disparaît après la première préparation : le rouvrir donnerait un autre chemin.
    #[test]
    fn a_change_to_another_rule_does_not_reopen_a_prepared_file() {
        let folder = std::env::temp_dir().join(format!("pps-prepared-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("detour")).unwrap();
        let real = folder.join("jeu.exe");
        std::fs::write(&real, b"").unwrap();
        let resolved = normalized_path_units(&real).unwrap();
        let indirect = format!(r"{}\detour\..\jeu.exe", folder.display());
        let mut followed = rule(1, &indirect, &[]);
        // `rule` normalise déjà le chemin.
        followed.executable = ExecutablePath(indirect.encode_utf16().collect());

        let first = ExpectedFiles::new(std::slice::from_ref(&followed));
        assert!(first.followed.contains_key(&resolved));
        std::fs::remove_dir_all(&folder).unwrap();

        let added = [followed.clone(), rule(2, r"C:\Absent\autre.exe", &[])];
        let second = first.with_rules(&added);
        assert!(second.followed.contains_key(&resolved));
        assert_eq!(second.followed.len(), 2);

        // Ne plus suivre puis suivre de nouveau rouvre le fichier.
        followed.enabled = false;
        let off = second.with_rules(std::slice::from_ref(&followed));
        assert!(off.followed.is_empty());
        followed.enabled = true;
        let on = off.with_rules(&[followed]);
        assert!(!on.followed.contains_key(&resolved));
    }

    #[test]
    fn running_app_chooser_lists_each_executable_once() {
        let ping =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\PING.EXE");
        let mut children: Vec<_> = (0..3)
            .map(|_| {
                std::process::Command::new(&ping)
                    .args(["-n", "30", "127.0.0.1"])
                    .stdout(std::process::Stdio::null())
                    .spawn()
                    .unwrap()
            })
            .collect();
        let session = process_session_id(std::process::id()).unwrap();
        let apps = running_apps(session).map(|apps| apps.verified);
        for child in &mut children {
            let _ = child.kill();
            let _ = child.wait();
        }
        let entries = apps
            .unwrap()
            .into_iter()
            .filter(|app| paths_equal(&app.executable_path, &ping))
            .count();
        assert_eq!(entries, 1, "three ping processes, one chooser entry");
    }
}
