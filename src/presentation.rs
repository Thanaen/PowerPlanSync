use crate::game_list::{GameChoice, GamesPart};
use crate::other_file::{OtherFileAnswer, OtherFileDisplay};
use crate::{domain::*, interface::strings};
use serde::{Deserialize, Serialize};

/// Les quatre plans fournis par Windows, reconnus à leur GUID et jamais à leur nom (FR-001).
pub const BALANCED: PlanId = PlanId(0x381b4222_f694_41f0_9685_ff5bb260df2e);
pub const HIGH_PERFORMANCE: PlanId = PlanId(0x8c5e7fda_e8bf_4a96_9a85_a6e23a8c635c);
pub const ULTIMATE_PERFORMANCE: PlanId = PlanId(0xe9a42b02_d5df_448d_aa00_03f14749eb61);
pub const POWER_SAVER: PlanId = PlanId(0xa1841308_3541_4fab_bc81_f71556f20b4a);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Automation {
    Active,
    Waiting,
    Paused,
    Suspended,
    #[default]
    Disabled,
    Stopped,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Badge {
    Applied,
    Open,
    Suspended,
    Refused,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleDisplay {
    pub id: i32,
    pub rank: usize,
    pub label: String,
    pub path: String,
    pub short_path: String,
    pub plan: String,
    /// Absent quand le plan a disparu de Windows.
    pub mark: Option<PlanMark>,
    pub plan_index: i32,
    pub enabled: bool,
    pub badge: Option<Badge>,
    pub state: String,
    pub accessible_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanDisplay {
    pub id: String,
    pub name: String,
    pub mark: PlanMark,
}

/// La teinte d'un plan. Un GUID inconnu, y compris celui d'une copie, prend une des deux teintes
/// personnalisées, en alternance dans l'ordre du catalogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PlanTint {
    Normal,
    High,
    Ultimate,
    Saver,
    CustomOne,
    CustomTwo,
}

/// La pastille d'un plan : sa teinte et l'initiale de son nom affiché.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanMark {
    pub tint: PlanTint,
    pub initials: String,
}

/// Les pastilles du catalogue, dans son ordre. Des plans de même initiale en prennent deux.
pub fn plan_marks(plans: &[PowerPlan]) -> Vec<PlanMark> {
    let mut customs = [PlanTint::CustomOne, PlanTint::CustomTwo]
        .into_iter()
        .cycle();
    let firsts: Vec<String> = plans.iter().map(|plan| initials(&plan.name, 1)).collect();
    plans
        .iter()
        .zip(&firsts)
        .map(|(plan, first)| PlanMark {
            tint: match plan.id {
                BALANCED => PlanTint::Normal,
                HIGH_PERFORMANCE => PlanTint::High,
                ULTIMATE_PERFORMANCE => PlanTint::Ultimate,
                POWER_SAVER => PlanTint::Saver,
                _ => customs.next().unwrap_or(PlanTint::CustomOne),
            },
            initials: if firsts.iter().filter(|other| *other == first).count() > 1 {
                initials(&plan.name, 2)
            } else {
                first.clone()
            },
        })
        .collect()
}

/// Les initiales des `count` premiers mots, ou les premières lettres d'un nom d'un seul mot.
fn initials(name: &str, count: usize) -> String {
    let words: Vec<&str> = name
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect();
    let letters: String = if words.len() >= count {
        words
            .iter()
            .filter_map(|word| word.chars().next())
            .take(count)
            .collect()
    } else {
        words.concat().chars().take(count).collect()
    };
    if letters.is_empty() {
        "?".into()
    } else {
        letters.to_uppercase()
    }
}

/// Un plan nommé par le schéma. Sa pastille manque quand il a disparu de Windows.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoutePlan {
    pub name: String,
    pub mark: Option<PlanMark>,
}

/// Une étape du schéma : « Maintenant », « Battlefield 6 », Haute performance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteStep {
    pub when: String,
    /// Vide pour le plan de retour et « Aucun retour prévu ».
    pub what: String,
    pub plan: Option<RoutePlan>,
    /// Le plan s'écrit sous l'étape. Sinon il est déjà le titre de la page et n'est que lu.
    pub shows_plan: bool,
}

/// La voie où se trouve Windows quand un changement a été refusé.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RouteTrack {
    Main,
    Branch,
    Aside,
}

/// Le schéma du trajet (contrat, « Schéma du trajet »), sans position ni couleur. La voie principale est le plan de retour, la
/// déviation est le plan d'un logiciel.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    /// Un logiciel suivi décide du plan, puis peut-être un autre, puis le retour.
    Cycle {
        now: RouteStep,
        next: Option<RouteStep>,
        back: RouteStep,
    },
    /// Aucun logiciel ne décide. `aside` : le plan actif n'est pas le plan de retour. `next`
    /// manque quand aucune ouverture ne changera le plan.
    Waiting {
        now: RouteStep,
        aside: bool,
        next: Option<RouteStep>,
        main: RoutePlan,
    },
    /// Un plan choisi dans Windows a remplacé celui du logiciel.
    Suspended {
        before: RouteStep,
        now: RouteStep,
        back: RouteStep,
        main: RoutePlan,
    },
    /// Windows a gardé le plan observé ; `refused` est la voie fermée.
    Refused {
        now: RouteStep,
        track: RouteTrack,
        refused: RouteStep,
        main: RoutePlan,
    },
}

impl Route {
    pub fn steps(&self) -> Vec<&RouteStep> {
        match self {
            Self::Cycle { now, next, back } => {
                std::iter::once(now).chain(next).chain([back]).collect()
            }
            Self::Waiting { now, next, .. } => std::iter::once(now).chain(next).collect(),
            Self::Suspended {
                before, now, back, ..
            } => vec![before, now, back],
            Self::Refused { now, refused, .. } => vec![now, refused],
        }
    }

    /// Le nom de l'image, lu par le Narrateur : toutes les étapes, en phrases.
    pub fn accessible_name(&self) -> String {
        self.steps()
            .into_iter()
            .map(|step| {
                let plan = step
                    .plan
                    .as_ref()
                    .map(|plan| strings::plan_name(&plan.name));
                let details: Vec<&str> = Some(step.what.as_str())
                    .filter(|what| !what.is_empty())
                    .into_iter()
                    .chain(plan.as_deref())
                    .collect();
                strings::route_step(&step.when, &details.join(", "))
            })
            .collect::<Vec<_>>()
            .join(" ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunningAppDisplay {
    pub label: String,
    /// Vide quand le chemin ne peut pas être vérifié.
    pub path: String,
    /// Faux pour un processus dont le chemin est illisible : montré, jamais proposé.
    pub accessible: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiDisplayModel {
    pub observed_plan: String,
    /// Absent quand le plan actif est illisible.
    pub observed_mark: Option<PlanMark>,
    /// Absent quand le schéma est masqué.
    pub route: Option<Route>,
    /// Délai de grâce ou changement en cours : la page garde le schéma précédent, s'il y en a un.
    pub route_settling: bool,
    pub reason: String,
    pub automation: Automation,
    pub status: String,
    /// La phrase de [`Self::status`] après le mot-clé de l'automatisation.
    pub status_detail: String,
    pub followed: String,
    pub power_source: String,
    pub power: PowerSource,
    pub error_message: Option<String>,
    pub blocked: bool,
    pub paused: bool,
    pub automation_enabled: bool,
    pub automation_can_enable: bool,
    pub allow_on_battery: bool,
    pub start_at_login: bool,
    pub auto_update: bool,
    pub update: UpdateState,
    pub demo_mode: bool,
    pub demo_process_running: bool,
    /// Une autre instance ou session détient le contrôle : rien ne peut être changé ici.
    pub read_only: bool,
    pub return_plan_note: String,
    pub return_plan_index: i32,
    pub return_plan_confirmed: bool,
    /// Un plan de retour a été choisi, même s'il a depuis disparu de Windows.
    pub return_plan_chosen: bool,
    pub rules: Vec<RuleDisplay>,
    pub plans: Vec<PlanDisplay>,
    /// Le message intégré de la page **Logiciels**, s'il y a quelque chose à signaler.
    pub notice: Option<Notice>,
    /// Le nom du dernier logiciel retiré, tant que **Annuler** peut le remettre.
    pub removed: Option<String>,
    /// Un autre fichier d'un jeu suivi s'est ouvert (FR-030).
    pub other_file: Option<OtherFileDisplay>,
}

impl UiDisplayModel {
    /// Le coordinateur n'a pas pu démarrer : la raison s'affiche, sans contrôle ni retour.
    pub fn stop(&mut self, reason: String) {
        self.notice = Some(Notice::Stopped(reason.clone()));
        self.error_message = Some(reason);
        self.route = None;
        self.read_only = true;
    }

    /// Une erreur arrête l'automatisation. L'échec d'une action ne l'arrête pas ; un choix fait
    /// dans Windows la suspend, et passe devant l'avertissement qui resterait.
    pub fn has_lasting_error(&self) -> bool {
        self.error_message.is_some()
            && !matches!(
                self.notice,
                Some(Notice::Problem(_) | Notice::ChosenInWindows { .. })
            )
    }

    /// **Annuler** est offert : un retrait vient d'avoir lieu et le contrôle est là.
    pub fn can_undo(&self) -> bool {
        self.removed.is_some() && !self.read_only
    }

    /// Ce que font le bouton de la page et Ctrl+Alt+P : **Reprendre** en pause, sinon
    /// **Mettre en pause**. Un plan choisi dans Windows a son propre **Reprendre
    /// l'automatisation** : la page garde **Mettre en pause**. Sans contrôle, rien.
    pub fn pause_toggle(&self) -> Option<UiAction> {
        let chosen = matches!(self.notice, Some(Notice::ChosenInWindows { .. }));
        match () {
            _ if self.read_only => None,
            _ if self.paused && !chosen => Some(UiAction::Resume),
            _ => Some(UiAction::Pause),
        }
    }
}

/// Ce que **Réglages** dit des mises à jour (FR-031).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateState {
    /// Démonstration ou construction locale : rien ne se met à jour.
    #[default]
    Unavailable,
    /// Rien à installer, ou pas encore cherché.
    Quiet,
    /// La dernière recherche n'a pas abouti.
    Unfinished,
    /// Cette version attend la fermeture de la fenêtre et des logiciels suivis.
    Ready(String),
    /// Cette version n'a pas pu s'installer : elle ne sera plus essayée.
    Refused(String),
}

/// Ce que la page signale dans un message intégré, jamais dans un dialogue (FR-009, FR-012,
/// FR-013, FR-017). Les noms de plans et de logiciels sont ceux de l'affichage.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Notice {
    /// Un plan a été choisi dans Windows pendant un cycle. `resume` : le plan et le logiciel
    /// que **Reprendre l'automatisation** rétablirait.
    ChosenInWindows {
        chosen: String,
        resume: Option<(String, String)>,
    },
    /// Windows n'a pas confirmé le plan du logiciel réservé.
    Refused { plan: String, label: String },
    /// Le retour au plan de retour a échoué en quittant.
    /// `return_plan` manque quand le plan de retour a disparu de Windows.
    ReturnFailed {
        active: String,
        return_plan: Option<String>,
    },
    /// `config.json` est illisible : l'automatisation reste arrêtée.
    SettingsUnreadable,
    /// Une autre session détient le contrôle, ou le contrôle n'a pas pu être pris.
    ControlUnavailable(String),
    /// Le coordinateur n'a pas pu démarrer : rien à réessayer depuis la fenêtre.
    Stopped(String),
    /// Une autre erreur suspend l'automatisation : **Réessayer**.
    Blocked(String),
    /// Une action a échoué sans suspendre l'automatisation.
    Problem(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GuideSection {
    Start,
    UnreadableSettings,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiAction {
    AddRule {
        label: String,
        path: String,
        plan_id: String,
    },
    UpdateRule {
        rule_id: i32,
        label: String,
        path: String,
        plan_id: String,
    },
    DeleteRule {
        rule_id: i32,
    },
    SetRuleEnabled {
        rule_id: i32,
        enabled: bool,
    },
    MoveRuleUp {
        rule_id: i32,
    },
    MoveRuleDown {
        rule_id: i32,
    },
    /// Ouvre le sélecteur de fichier. Il se ferme sans réponse si l'utilisateur renonce.
    BrowseForExecutable {
        request: u32,
    },
    ChooseRunningApplication {
        editing_rule_id: Option<i32>,
    },
    SelectRunningApplication {
        request: u32,
        index: usize,
    },
    SetReturnPlan {
        plan_id: String,
    },
    SetAutomation(bool),
    SetAllowOnBattery(bool),
    SetStartAtLogin(bool),
    SetAutoUpdate(bool),
    Pause,
    Resume,
    Retry,
    /// **Relire les réglages** : relit `config.json`, ou rouvre le contrôle s'il était illisible
    /// au démarrage.
    ReloadConfiguration,
    DemoStart,
    DemoStop,
    Quit,
    QuitAfterFailedRestore,
    OpenWindowsSettings,
    /// **Ouvrir le dossier des données**, où se trouvent `config.json` et sa copie de secours.
    OpenDataFolder,
    OpenGuide(GuideSection),
    OpenLicenses,
    /// **Annuler** (Ctrl+Z) : remet le dernier logiciel retiré à sa position.
    UndoDelete,
    /// × sur le message de retrait : le retrait devient définitif.
    DismissRemoval,
    /// Relit les jeux installés ; la réponse vient en un ou plusieurs [`UiCommand::Games`].
    RequestGames,
    /// Ajoute les jeux choisis dans la liste `list`, tous ou aucun.
    AddGames {
        list: u32,
        games: Vec<GameChoice>,
        plan_id: String,
    },
    /// La réponse au message [`OtherFileDisplay`] de ce numéro.
    AnswerOtherFile {
        id: u32,
        answer: OtherFileAnswer,
    },
    WindowOpened,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiCommand {
    /// Nouvel état ; `alert` ouvre la fenêtre pour une nouvelle erreur.
    Update {
        model: Box<UiDisplayModel>,
        alert: bool,
    },
    Open,
    Quit,
    QuitFailure(String),
    /// Le fichier demandé par `request` : le sélecteur reste ouvert pendant d'autres demandes.
    EditorExecutable {
        request: u32,
        text: String,
        label: String,
    },
    EditorError(String),
    FinishEditorSave,
    RunningApps(Vec<RunningAppDisplay>),
    /// Un morceau de la liste des jeux installés, à réunir par `GameSearch::receive`.
    Games(GamesPart),
    PreferencesChanged,
}

pub fn display(
    view: &ViewState,
    demo: bool,
    running: bool,
    error: Option<String>,
) -> UiDisplayModel {
    let config = &view.configuration;
    let name = |id: PlanId| {
        view.plans
            .iter()
            .find(|p| p.id == id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| strings::PLAN_UNAVAILABLE.into())
    };
    let winner = view
        .cycle
        .as_ref()
        .and_then(|c| config.rules.iter().find(|r| r.id == c.winner));
    let (automation, detail) = status(view, winner);
    let reason = if view.status == Status::ManualOverride {
        strings::MANUAL_OVERRIDE_REASON.into()
    } else if matches!(view.status, Status::Blocked(_)) {
        strings::BLOCKED_REASON.into()
    } else if let Some(cycle) = &view.cycle {
        winner
            .map(|r| strings::active_during(&name(cycle.last_confirmed), &r.label))
            .unwrap_or_else(|| strings::RETURN_PENDING.into())
    } else if config.paused {
        strings::PAUSED_REASON.into()
    } else if !config.automation_enabled {
        strings::SETUP_REASON.into()
    } else {
        strings::PRIORITY.into()
    };
    let return_index = config
        .return_plan
        .or(Some(BALANCED))
        .and_then(|id| view.plans.iter().position(|p| p.id == id));
    let return_plan_note = match (&view.cycle, config.return_plan) {
        (Some(cycle), Some(next)) if cycle.return_plan != next => {
            strings::reserved_return(&name(cycle.return_plan), &name(next))
        }
        _ => String::new(),
    };
    let plan_exists = |id: PlanId| view.plans.iter().any(|p| p.id == id);
    let notice = match &view.status {
        Status::ManualOverride => Some(Notice::ChosenInWindows {
            chosen: view
                .observed_plan
                .map(name)
                .unwrap_or_else(|| strings::OBSERVATION_UNAVAILABLE.into()),
            resume: next_open(view, None)
                .filter(|_| config.automation_enabled && power_allows(view))
                .map(|r| (name(r.plan), r.label.clone())),
        }),
        Status::Blocked(blocked) => Some(match winner.filter(|r| refused(view, r)) {
            Some(rule) => Notice::Refused {
                plan: name(rule.plan),
                label: rule.label.clone(),
            },
            None => Notice::Blocked(blocked_message(blocked, error.as_deref())),
        }),
        _ => error.clone().map(Notice::Problem),
    };
    let marks = plan_marks(&view.plans);
    let mark = |id: PlanId| {
        let index = view.plans.iter().position(|p| p.id == id)?;
        marks.get(index).cloned()
    };
    UiDisplayModel {
        observed_plan: view
            .observed_plan
            .map(name)
            .unwrap_or_else(|| strings::OBSERVATION_UNAVAILABLE.into()),
        observed_mark: view.observed_plan.and_then(mark),
        route: route(view, winner, |id| RoutePlan {
            name: name(id),
            mark: mark(id),
        }),
        route_settling: match view.status {
            Status::ExitGrace { .. } | Status::Applying => true,
            // Le logiciel qui décidait vient d'être retiré : le retour suit.
            Status::Active => winner.is_none(),
            _ => false,
        },
        reason,
        automation,
        status: strings::status_line(automation, &detail),
        status_detail: detail,
        followed: strings::followed(
            config.rules.iter().filter(|r| r.enabled).count(),
            config.rules.len(),
        ),
        power_source: strings::power_source(view.power_source).into(),
        power: view.power_source,
        error_message: match &view.status {
            Status::Blocked(blocked) => Some(blocked_message(blocked, error.as_deref())),
            _ => error,
        },
        blocked: matches!(view.status, Status::Blocked(_) | Status::SessionInactive),
        paused: config.paused || view.status == Status::ManualOverride,
        automation_enabled: config.automation_enabled,
        automation_can_enable: config
            .rules
            .iter()
            .any(|r| r.enabled && plan_exists(r.plan))
            && config.return_plan.is_some_and(plan_exists),
        allow_on_battery: config.allow_on_battery,
        start_at_login: config.start_at_login,
        auto_update: config.auto_update,
        update: UpdateState::default(),
        demo_mode: demo,
        demo_process_running: running,
        read_only: false,
        return_plan_note,
        return_plan_index: return_index.map_or(-1, |i| i as i32),
        return_plan_confirmed: config.return_plan.is_some() && return_index.is_some(),
        return_plan_chosen: config.return_plan.is_some(),
        rules: config
            .rules
            .iter()
            .enumerate()
            .map(|(index, r)| {
                let badge = badge(view, r);
                let state = match badge {
                    Some(badge) => strings::badge(badge),
                    None if r.enabled => strings::FOLLOWED,
                    None => strings::NOT_FOLLOWED,
                };
                let plan = name(r.plan);
                let path = r.executable.display();
                RuleDisplay {
                    id: r.id.0 as i32,
                    rank: index + 1,
                    label: r.label.clone(),
                    short_path: short_path(&path),
                    path,
                    plan_index: view
                        .plans
                        .iter()
                        .position(|p| p.id == r.plan)
                        .map_or(-1, |i| i as i32),
                    accessible_name: strings::rule_accessible_name(
                        index + 1,
                        &r.label,
                        &plan,
                        state,
                    ),
                    plan,
                    mark: mark(r.plan),
                    enabled: r.enabled,
                    badge,
                    state: state.into(),
                }
            })
            .collect(),
        plans: view
            .plans
            .iter()
            .zip(&marks)
            .map(|(p, mark)| PlanDisplay {
                id: p.id.to_string(),
                name: p.name.clone(),
                mark: mark.clone(),
            })
            .collect(),
        notice,
        removed: None,
        other_file: None,
    }
}

fn status(view: &ViewState, winner: Option<&AppRule>) -> (Automation, String) {
    let config = &view.configuration;
    let (automation, detail): (Automation, &str) = match (&view.status, winner) {
        (Status::Active, Some(rule)) => {
            return (Automation::Active, strings::software_open(&rule.label));
        }
        (Status::Active | Status::ExitGrace { .. }, _) => match next_open(view, winner) {
            Some(next) => return (Automation::Active, strings::taking_over(&next.label)),
            None => (Automation::Active, strings::RETURNING),
        },
        (Status::Applying, _) => (Automation::Active, strings::APPLYING),
        (Status::ManualOverride, _) => (Automation::Suspended, strings::CHOSEN_IN_WINDOWS),
        (Status::Paused, _) => (Automation::Paused, strings::NO_CHANGE),
        (Status::Blocked(_), Some(rule)) if refused(view, rule) => {
            let kept = view
                .observed_plan
                .and_then(|id| view.plans.iter().find(|p| p.id == id));
            return (
                Automation::Suspended,
                kept.map_or_else(
                    || strings::REFUSED_DETAIL.into(),
                    |p| strings::windows_kept(&p.name),
                ),
            );
        }
        (Status::Blocked(_), _) => (Automation::Suspended, strings::ACTION_NEEDED),
        (Status::Recovering, _) => (Automation::Waiting, strings::RECOVERING),
        (Status::SessionInactive, _) => (Automation::Waiting, strings::SESSION_INACTIVE),
        (Status::Exited, _) => (Automation::Stopped, strings::STOPPED),
        (Status::Idle | Status::Unconfigured, _) if !config.automation_enabled => {
            (Automation::Disabled, strings::NOTHING_BEFORE_ACTIVATION)
        }
        (Status::Idle, _) if config.allow_on_battery => {
            (Automation::Waiting, strings::NOTHING_OPEN)
        }
        (Status::Idle, _) => match view.power_source {
            PowerSource::Ac => (Automation::Waiting, strings::NOTHING_OPEN),
            PowerSource::Battery => (Automation::Waiting, strings::ON_BATTERY),
            PowerSource::Unknown => (Automation::Waiting, strings::POWER_UNKNOWN),
        },
        (Status::Unconfigured, _) if config.return_plan.is_none() => {
            (Automation::Waiting, strings::RETURN_PLAN_MISSING)
        }
        (Status::Unconfigured, _) => (Automation::Waiting, strings::NOTHING_FOLLOWED),
    };
    (automation, detail.into())
}

/// La raison du blocage d'abord : une erreur plus ancienne ou une action refusée ne la cache pas.
fn blocked_message(blocked: &Error, error: Option<&str>) -> String {
    let reason = strings::error_message(blocked);
    match error.filter(|error| *error != reason) {
        Some(error) => format!("{reason} {error}"),
        None => reason,
    }
}

/// Le premier logiciel suivi ouvert, sans compter `except`.
fn next_open<'a>(view: &'a ViewState, except: Option<&AppRule>) -> Option<&'a AppRule> {
    view.configuration.rules.iter().find(|rule| {
        rule.enabled
            && except.is_none_or(|other| other.id != rule.id)
            && view.open_rules.contains(&rule.id)
    })
}

fn power_allows(view: &ViewState) -> bool {
    view.configuration.allow_on_battery || view.power_source == PowerSource::Ac
}

/// Les étapes du schéma, ou `None` quand il est masqué.
fn route(
    view: &ViewState,
    winner: Option<&AppRule>,
    plan: impl Fn(PlanId) -> RoutePlan,
) -> Option<Route> {
    let config = &view.configuration;
    if !config.automation_enabled {
        return None;
    }
    let observed = view.observed_plan?;
    let step = |when: &str, what: &str, id: PlanId, shows_plan: bool| RouteStep {
        when: when.into(),
        what: what.into(),
        plan: Some(plan(id)),
        shows_plan,
    };
    Some(match (&view.status, &view.cycle, winner) {
        (Status::Active | Status::ExitGrace { .. }, Some(cycle), Some(rule)) => {
            let next = next_open(view, Some(rule));
            Route::Cycle {
                now: step(strings::ROUTE_NOW, &rule.label, rule.plan, false),
                back: step(
                    if next.is_some() {
                        strings::ROUTE_ALL_CLOSED
                    } else {
                        strings::ROUTE_CLOSED
                    },
                    "",
                    cycle.return_plan,
                    true,
                ),
                next: next.map(|next| step(strings::ROUTE_NEXT, &next.label, next.plan, true)),
            }
        }
        (Status::ManualOverride, Some(cycle), Some(rule)) => Route::Suspended {
            before: step(strings::ROUTE_BEFORE, &rule.label, rule.plan, true),
            now: step(strings::ROUTE_NOW, strings::ROUTE_CHOSEN, observed, false),
            back: RouteStep {
                when: strings::ROUTE_NO_RETURN.into(),
                what: String::new(),
                plan: None,
                shows_plan: false,
            },
            main: plan(cycle.return_plan),
        },
        (Status::Blocked(_), Some(cycle), Some(rule)) if refused(view, rule) => {
            let holder = config.rules.iter().find(|other| {
                other.enabled
                    && other.id != rule.id
                    && other.plan == observed
                    && view.open_rules.contains(&other.id)
            });
            let (track, what) = match holder {
                _ if observed == cycle.return_plan => (RouteTrack::Main, strings::RETURN_PLAN),
                Some(holder) => (RouteTrack::Branch, holder.label.as_str()),
                None => (RouteTrack::Aside, strings::ROUTE_OTHER_PLAN),
            };
            Route::Refused {
                now: step(strings::ROUTE_NOW, what, observed, false),
                track,
                refused: step(strings::ROUTE_REFUSED, &rule.label, rule.plan, false),
                main: plan(cycle.return_plan),
            }
        }
        (Status::Idle | Status::Paused, _, _) => {
            let main = config
                .return_plan
                .filter(|id| view.plans.iter().any(|p| p.id == *id))?;
            let aside = observed != main;
            let opens = view.status == Status::Idle && !config.paused && power_allows(view);
            Route::Waiting {
                now: step(
                    strings::ROUTE_NOW,
                    if aside {
                        strings::ROUTE_OTHER_PLAN
                    } else {
                        strings::RETURN_PLAN
                    },
                    observed,
                    false,
                ),
                aside,
                next: opens.then(|| RouteStep {
                    when: strings::ROUTE_NEXT_OPENING.into(),
                    what: strings::ROUTE_SOFTWARE_PLAN.into(),
                    plan: None,
                    shows_plan: false,
                }),
                main: plan(main),
            }
        }
        _ => return None,
    })
}

/// Le contrôle n'a pas été pris : une autre session le détient, ou un journal illisible l'empêche.
/// Rien n'est géré ici, l'automatisation attend. Le refus reste dans `error_message` pour le
/// message de la page.
pub fn without_control(model: UiDisplayModel) -> UiDisplayModel {
    let refusal = model
        .error_message
        .clone()
        .unwrap_or_else(|| strings::CONTROL_UNAVAILABLE.into());
    let detail = if refusal == strings::CONTROL_HELD {
        strings::CONTROL_ELSEWHERE
    } else {
        strings::NO_CONTROL
    };
    let notice = Notice::ControlUnavailable(refusal);
    UiDisplayModel {
        read_only: true,
        automation: Automation::Waiting,
        status: strings::status_line(Automation::Waiting, detail),
        status_detail: detail.into(),
        route: None,
        notice: Some(notice),
        ..model
    }
}

/// `config.json` est illisible au lancement : sans contrôle, l'automatisation reste arrêtée
/// jusqu'à **Relire les réglages**.
pub fn settings_unreadable(model: UiDisplayModel) -> UiDisplayModel {
    let detail = strings::SETTINGS_UNREADABLE_DETAIL;
    UiDisplayModel {
        read_only: true,
        automation: Automation::Stopped,
        status: strings::status_line(Automation::Stopped, detail),
        status_detail: detail.into(),
        route: None,
        notice: Some(Notice::SettingsUnreadable),
        ..model
    }
}

/// Le retour a échoué en quittant : le message propose de réessayer, d'ouvrir les options
/// d'alimentation ou de quitter quand même.
pub fn after_failed_quit(model: UiDisplayModel, view: &ViewState) -> UiDisplayModel {
    let Some(cycle) = &view.cycle else {
        return model;
    };
    let return_plan = view
        .plans
        .iter()
        .find(|p| p.id == cycle.return_plan)
        .map(|p| p.name.clone());
    let detail = strings::return_failed_detail(&model.observed_plan);
    UiDisplayModel {
        status: strings::status_line(model.automation, &detail),
        status_detail: detail,
        route: None,
        notice: Some(Notice::ReturnFailed {
            active: model.observed_plan.clone(),
            return_plan,
        }),
        ..model
    }
}

/// Windows n'a pas confirmé le plan du logiciel réservé : une lecture échouée après
/// l'application ne compte pas comme un refus.
fn refused(view: &ViewState, rule: &AppRule) -> bool {
    matches!(view.status, Status::Blocked(Error::Power(_)))
        && view
            .cycle
            .as_ref()
            .is_some_and(|c| c.winner == rule.id && c.last_confirmed != rule.plan)
}

fn badge(view: &ViewState, rule: &AppRule) -> Option<Badge> {
    let reserved = view.cycle.as_ref().is_some_and(|c| c.winner == rule.id);
    match &view.status {
        Status::Active | Status::ExitGrace { .. } if reserved => Some(Badge::Applied),
        Status::ManualOverride if reserved => Some(Badge::Suspended),
        Status::Blocked(_) if refused(view, rule) => Some(Badge::Refused),
        // Un retour échoué laisse le plan du logiciel réservé actif dans Windows.
        Status::Blocked(_) if reserved && view.observed_plan == Some(rule.plan) => {
            Some(Badge::Applied)
        }
        // En pause, les processus ne sont plus relus : « Ouvert » serait périmé.
        _ if view.configuration.paused => None,
        _ if rule.enabled && view.open_rules.contains(&rule.id) => Some(Badge::Open),
        _ => None,
    }
}

/// Garde la racine et les deux derniers éléments : `C:\…\Blender 4.5\blender.exe`,
/// `\\serveur\partage\…\jeu\jeu.exe`, `\\?\UNC\serveur\partage\…\jeu\jeu.exe`.
pub fn short_path(path: &str) -> String {
    let parts: Vec<&str> = path.split('\\').collect();
    let root = if path
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case(r"\\?\UNC\"))
    {
        6
    } else if path.starts_with(r"\\") {
        4
    } else {
        1
    };
    if parts.len() <= root + 3 {
        return path.into();
    }
    format!(
        "{}\\…\\{}",
        parts[..root].join("\\"),
        parts[parts.len() - 2..].join("\\")
    )
}
