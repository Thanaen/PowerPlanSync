use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct PlanId(pub u128);
impl std::fmt::Display for PlanId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:032x}", self.0)
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct PowerPlan {
    pub id: PlanId,
    pub name: String,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ExecutablePath(pub Vec<u16>);
impl ExecutablePath {
    pub fn display(&self) -> String {
        String::from_utf16_lossy(&self.0)
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
pub struct RuleId(pub u64);
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct AppRule {
    pub id: RuleId,
    pub label: String,
    pub executable: ExecutablePath,
    pub plan: PlanId,
    pub enabled: bool,
    /// Autres fichiers plausibles du même jeu, seulement signalés à leur ouverture : ils ne
    /// décident jamais d'un plan (FR-004, FR-030). Absent des fichiers écrits avant ce champ.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub alternatives: Vec<ExecutablePath>,
}
/// Autres fichiers gardés par logiciel.
pub const MAX_ALTERNATIVES: usize = 16;
/// Longueur d'un chemin que Windows ne dépasse jamais, en unités UTF-16.
const MAX_PATH_UNITS: usize = 32_767;
impl AppRule {
    /// **Modifier** : les candidats de l'ancien fichier ne valent plus rien pour un autre.
    pub fn change_executable(&mut self, executable: ExecutablePath) {
        if self.executable != executable {
            self.executable = executable;
            self.alternatives.clear();
        }
    }
    /// **Remplacer** : l'ancien fichier suivi prend la place du candidat, pour rester signalé.
    pub fn replace_with(&mut self, alternative: &ExecutablePath) {
        if let Some(file) = self.alternatives.iter_mut().find(|a| *a == alternative) {
            std::mem::swap(file, &mut self.executable);
        }
    }
    /// **Garder** : ce candidat n'est plus signalé.
    pub fn keep_instead_of(&mut self, alternative: &ExecutablePath) {
        self.alternatives.retain(|a| a != alternative);
    }
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Configuration {
    pub schema_version: u32,
    pub rules: Vec<AppRule>,
    pub return_plan: Option<PlanId>,
    pub automation_enabled: bool,
    pub paused: bool,
    pub allow_on_battery: bool,
    pub start_at_login: bool,
    /// Absent des fichiers écrits avant les mises à jour.
    #[serde(default = "enabled")]
    pub auto_update: bool,
}
fn enabled() -> bool {
    true
}
impl Default for Configuration {
    fn default() -> Self {
        Self {
            schema_version: 1,
            rules: vec![],
            return_plan: None,
            automation_enabled: false,
            paused: false,
            allow_on_battery: false,
            start_at_login: false,
            auto_update: true,
        }
    }
}
impl Configuration {
    pub fn validate(&self) -> Result<(), Error> {
        if self.schema_version != 1 {
            return Err(Error::Storage(
                "Version de configuration incompatible".into(),
            ));
        }
        if self.automation_enabled && !self.rules.iter().any(|r| r.enabled) {
            return Err(Error::InvalidConfiguration(
                "Suivez au moins un logiciel pour activer l’automatisation.".into(),
            ));
        }
        if self.automation_enabled && self.return_plan.is_none() {
            return Err(Error::InvalidConfiguration(
                "Choisissez un plan de retour".into(),
            ));
        }
        for (i, rule) in self.rules.iter().enumerate() {
            // L'interface désigne une règle par un `i32` : un identifiant plus grand serait
            // tronqué et viserait une autre règle.
            if i32::try_from(rule.id.0).is_err() {
                return Err(Error::InvalidConfiguration(
                    "Un logiciel de la liste est incompatible avec cette version. La configuration est conservée.".into(),
                ));
            }
            if rule.executable.0.is_empty() || rule.executable.0.contains(&0) {
                return Err(Error::InvalidConfiguration("Chemin invalide".into()));
            }
            if self.rules[..i]
                .iter()
                .any(|r| r.id == rule.id || r.executable == rule.executable)
            {
                return Err(Error::InvalidConfiguration(
                    "Ce logiciel est déjà dans la liste.".into(),
                ));
            }
            let others = &rule.alternatives;
            if others.len() > MAX_ALTERNATIVES
                || others.iter().enumerate().any(|(i, path)| {
                    path.0.is_empty()
                        || path.0.contains(&0)
                        || path.0.len() > MAX_PATH_UNITS
                        || *path == rule.executable
                        || others[..i].contains(path)
                })
            {
                return Err(Error::InvalidConfiguration(
                    "Les autres fichiers d’un logiciel sont invalides. La configuration est conservée."
                        .into(),
                ));
            }
        }
        Ok(())
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
pub struct ProcessKey {
    pub pid: u32,
    pub creation_time: u64,
    pub session_id: u32,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessInstance {
    pub key: ProcessKey,
    pub executable: ExecutablePath,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum PowerSource {
    Ac,
    Battery,
    #[default]
    Unknown,
}
#[derive(Clone, Debug, Default)]
pub struct Snapshot {
    pub now_ms: u64,
    pub verified: Vec<ProcessInstance>,
    pub uncertain_pids: Vec<u32>,
    pub complete: bool,
    pub power_source: PowerSource,
    pub session_active: bool,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Owner {
    pub user: String,
    pub session_id: u32,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Cycle {
    pub id: u64,
    pub initial: PlanId,
    pub return_plan: PlanId,
    pub last_confirmed: PlanId,
    pub winner: RuleId,
    #[serde(default)]
    pub acquired: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    Prepared,
    Applied,
    Revoked,
    RestorePending,
}
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct RecoveryRecord {
    pub schema_version: u32,
    pub owner: Owner,
    pub cycle: Cycle,
    pub transaction: u64,
    pub before: PlanId,
    pub intended: PlanId,
    pub phase: Phase,
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    Power(String),
    Storage(String),
    MissingPlan(PlanId),
    /// Le retour configuré manque, avant tout cycle.
    MissingReturnPlan(PlanId),
    /// Le retour réservé a disparu pendant le cycle : un autre choix dans **Réglages** n'y change rien.
    LostReturnPlan(PlanId),
    InvalidConfiguration(String),
    ObservationUncertain,
    ForeignOwner,
    StaleTransaction,
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Status {
    Unconfigured,
    Idle,
    Active,
    ExitGrace { deadline_ms: u64 },
    Applying,
    ManualOverride,
    Paused,
    Blocked(Error),
    Recovering,
    SessionInactive,
    Exited,
}
#[derive(Clone, Debug)]
pub struct EngineState {
    pub status: Status,
    pub cycle: Option<Cycle>,
    pub known: BTreeMap<ProcessKey, (ExecutablePath, Option<u64>)>,
    pub revoked_deadline: Option<u64>,
}
impl Default for EngineState {
    fn default() -> Self {
        Self {
            status: Status::Unconfigured,
            cycle: None,
            known: BTreeMap::new(),
            revoked_deadline: None,
        }
    }
}
#[derive(Clone, Debug)]
pub struct ViewState {
    pub configuration: Configuration,
    pub plans: Vec<PowerPlan>,
    pub observed_plan: Option<PlanId>,
    pub status: Status,
    pub cycle: Option<Cycle>,
    pub power_source: PowerSource,
    pub open_rules: Vec<RuleId>,
    pub poll_processes: bool,
    pub can_exit: bool,
}
#[derive(Clone, Debug)]
pub enum Command {
    Refresh,
    SaveConfiguration(Configuration),
    Observe(Snapshot),
    /// L'alimentation seule, pour l'affichage, quand rien ne relit les processus : une liste non
    /// lue passerait pour une fermeture.
    PowerSource(PowerSource),
    Pause,
    Resume,
    Retry,
    /// Relit `config.json` : une lecture refusée garde les réglages en mémoire et le fichier
    /// tel quel.
    ReloadConfiguration,
    Quit,
    QuitAnyway,
}
