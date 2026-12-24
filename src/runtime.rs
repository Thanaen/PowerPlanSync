use crate::{
    app_args::Options,
    coordinator::{Controller, PowerPort},
    domain::*,
    game_list::{self, Listing},
    interface::strings::error_message,
    other_file::{OtherFileAnswer, OtherFiles},
    presentation::{
        self, GuideSection, RunningAppDisplay, UiAction, UiCommand, UiDisplayModel, UpdateState,
    },
    runtime_power::RuntimePower,
    storage::{FileStore, Store as _},
    update::{self, Package, Version},
    windows::{
        self,
        notifications::{NativeNotification, NativeNotifications},
        processes::{ExpectedFiles, FileObservation},
        session::{self, ControlLease, OpenWindowSignal},
    },
};
use std::{
    collections::HashMap,
    fs::{File, OpenOptions},
    os::windows::{fs::OpenOptionsExt, process::CommandExt as _},
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
    },
    time::{Duration, Instant, SystemTime},
};

enum AppEvent {
    Ui(UiAction),
    /// Un fichier choisi, ou non, pour cette fenêtre et cette demande.
    Chosen {
        window: u32,
        request: u32,
        result: Result<Option<PathBuf>, String>,
    },
    Native(NativeNotification),
    Shutdown(mpsc::SyncSender<()>),
    /// Le processus de fenêtre a été perdu : la raison va au journal de diagnostic.
    WindowLost(&'static str),
    /// Un processus de fenêtre s'est arrêté, quelle qu'en soit la raison.
    WindowClosed,
    /// Le thread temporaire a fini de lire les lanceurs : la liste, et sa ligne de journal.
    GamesRead(Listing, String),
    /// Le moment de chercher une mise à jour.
    UpdateDue,
    UpdateFetched(Result<Option<Package>, String>),
    Open,
    Stop,
}
/// La première recherche laisse passer le démarrage de Windows.
const FIRST_UPDATE_CHECK: Duration = Duration::from_secs(60);
const UPDATE_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);
/// Windows ne compte pas la veille dans une attente : l'heure est relue régulièrement.
const UPDATE_CLOCK: Duration = Duration::from_secs(60 * 60);
/// Quand le suivi est arrêté, une version prête relit les logiciels ouverts à ce rythme.
const UPDATE_RETRY: Duration = Duration::from_secs(30);
/// Une nouvelle version qui s'arrête en erreur avant ce délai laisse la place à l'ancienne.
const UPDATE_TRIAL: Duration = Duration::from_secs(10);

type AppController = Controller<RuntimePower, FileStore>;

const GUIDE: &str = "https://github.com/Thanaen/PowerPlanSync/blob/main/docs/guide-utilisateur.md";
const GUIDE_UNREADABLE_SETTINGS: &str = "https://github.com/Thanaen/PowerPlanSync/blob/main/docs/guide-utilisateur.md#r%C3%A9glages-illisibles";
const NOTICES_ONLINE: &str =
    "https://github.com/Thanaen/PowerPlanSync/blob/main/THIRD_PARTY_NOTICES.md";

fn packaged_notices() -> Option<PathBuf> {
    let notices = std::env::current_exe()
        .ok()?
        .parent()?
        .join("THIRD_PARTY_NOTICES.md");
    notices.is_file().then_some(notices)
}

static UI_SINK: OnceLock<Box<dyn Fn(UiCommand) + Send + Sync>> = OnceLock::new();

fn send_ui(command: UiCommand) {
    if let Some(sink) = UI_SINK.get() {
        sink(command);
    }
}

fn read_power_source() -> PowerSource {
    match windows::power::power_source() {
        Ok(windows::power::PowerSource::Ac) => PowerSource::Ac,
        Ok(windows::power::PowerSource::Battery) => PowerSource::Battery,
        _ => PowerSource::Unknown,
    }
}

fn empty_view(error: &str) -> ViewState {
    ViewState {
        configuration: Configuration::default(),
        plans: vec![],
        observed_plan: None,
        status: Status::Blocked(Error::InvalidConfiguration(error.into())),
        cycle: None,
        power_source: PowerSource::Unknown,
        open_rules: vec![],
        poll_processes: false,
        can_exit: true,
    }
}

pub fn run(options: Options) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let (mailbox, inbox) = crate::tracker::mailbox()?;
    let sink = mailbox.clone();
    let _ = UI_SINK.set(Box::new(move |command| sink.command(command)));
    let start_minimized = options.start_minimized;
    let data_directory = options.data_directory.clone();
    let worker_tx = tx.clone();
    let worker = std::thread::spawn(move || worker(options, worker_tx, rx));
    let ui_tx = tx.clone();
    let lost_tx = tx.clone();
    let closed_tx = tx.clone();
    crate::tracker::run(
        start_minimized,
        session::current_owner().ok(),
        mailbox,
        inbox,
        move |action| {
            // Sans coordinateur, seule **Quitter** agit encore : la fenêtre garde la raison
            // de l'arrêt affichée jusque-là.
            let quit = action == UiAction::Quit;
            if ui_tx.send(AppEvent::Ui(action)).is_err() && quit {
                send_ui(UiCommand::Quit);
            }
        },
        move |reason| {
            let _ = lost_tx.send(AppEvent::WindowLost(reason));
        },
        move || {
            let _ = closed_tx.send(AppEvent::WindowClosed);
        },
    );
    let _ = tx.send(AppEvent::Stop);
    // Le contrôle, l'icône et la fenêtre sont rendus : la nouvelle version peut les prendre.
    if let Ok(Some((package, installation))) = worker.join() {
        update::replace(
            &package,
            &installation,
            &data_directory,
            |executable| start_after_update(executable, &data_directory),
            |failure| {
                if let Ok(mut log) = crate::diagnostics::Diagnostics::open(&data_directory) {
                    let _ = log.record("mise à jour", failure);
                }
            },
        );
    }
    Ok(())
}

/// Rend vrai si l'application tourne encore après [`UPDATE_TRIAL`], ou s'est arrêtée sans erreur.
fn start_after_update(executable: &Path, data_directory: &Path) -> bool {
    let Ok(mut child) = std::process::Command::new(executable)
        .arg("--start-minimized")
        .arg("--data-dir")
        .arg(data_directory)
        .spawn()
    else {
        return false;
    };
    let deadline = Instant::now() + UPDATE_TRIAL;
    while Instant::now() < deadline {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(_) => return false,
        }
    }
    true
}

/// Une horloge reculée ne repousse pas la recherche.
fn update_is_due(last: Option<SystemTime>, now: SystemTime) -> bool {
    last.is_none_or(|last| {
        now.duration_since(last)
            .map_or(true, |elapsed| elapsed >= UPDATE_INTERVAL)
    })
}

/// L'état des mises à jour, vide hors d'un paquet installé.
#[derive(Default)]
struct Updates {
    installation: Option<PathBuf>,
    fetching: bool,
    package: Option<Package>,
    unfinished: bool,
    refused: Option<Version>,
    /// Le contrôle a été rendu pour installer `package`.
    installing: bool,
}

impl Updates {
    fn new(options: &Options) -> Self {
        let executable = std::env::current_exe().ok().filter(|_| !options.demo);
        Self {
            installation: executable.and_then(|path| update::installation(&path)),
            refused: update::refused(&options.data_directory)
                .filter(|version| *version > Version::current()),
            ..Self::default()
        }
    }

    fn display(&self) -> UpdateState {
        match (&self.package, self.refused) {
            _ if self.installation.is_none() => UpdateState::Unavailable,
            (Some(package), _) => UpdateState::Ready(package.version.to_string()),
            _ if self.unfinished => UpdateState::Unfinished,
            (None, Some(version)) => UpdateState::Refused(version.to_string()),
            (None, None) => UpdateState::Quiet,
        }
    }
}

/// Les jeux installés demandés par la fenêtre, gardés jusqu'à sa fermeture (D20).
#[derive(Default)]
struct Games {
    /// Un seul thread lit à la fois : sa liste répond à toutes les demandes faites entre-temps.
    reading: bool,
    /// Faux si la fenêtre qui attendait la liste s'est fermée.
    wanted: bool,
    /// Le numéro de `listing` ; il ne redescend jamais.
    number: u32,
    listing: Option<Listing>,
}

/// Lit les lanceurs de ce PC, ou les jeux fictifs d'une démonstration. Peut être lent.
fn read_games(demo: bool) -> (Listing, String) {
    let catalogue = if demo {
        game_list::demo_catalogue()
    } else {
        windows::launchers::installed_games()
    };
    let line = game_list::diagnostic(&catalogue);
    let listing = Listing::new(catalogue.games, |path| {
        windows::processes::normalized_path_units(path)
            .ok()
            .map(ExecutablePath)
    });
    (listing, line)
}

fn next_rule_id(rules: &[AppRule]) -> Result<RuleId, String> {
    let last = rules.iter().map(|r| r.id.0).max().unwrap_or(0);
    last.checked_add(1)
        .filter(|id| *id <= i32::MAX as u64)
        .map(RuleId)
        .ok_or_else(|| "Le nombre maximal de logiciels est atteint.".into())
}

struct Worker {
    options: Options,
    owner: session::OwnerIdentity,
    controller: Option<AppController>,
    read_only_view: Option<ViewState>,
    open_listener: Option<OpenListener>,
    lease: Option<ControlLease>,
    data_lock: Option<File>,
    diagnostics: Option<crate::diagnostics::Diagnostics>,
    error: Option<String>,
    started: Instant,
    demo_running: bool,
    chosen: HashMap<String, PathBuf>,
    running: Vec<PathBuf>,
    /// La dernière commande était **Quitter** : si le retour échoue, **Réessayer** la reprend.
    quit_requested: bool,
    /// `config.json` n'a pas pu être lu au dernier essai de prise du contrôle.
    settings_unreadable: bool,
    /// Le dernier logiciel retiré, son rang et l'automatisation d'alors, tant qu'aucun autre
    /// réglage n'a été enregistré : **Annuler** le remet.
    removed: Option<(usize, AppRule, bool)>,
    notifications_ready: bool,
    sender: Option<Sender<AppEvent>>,
    /// Vrai tant qu'un sélecteur de fichier est ouvert.
    choosing: Arc<AtomicBool>,
    /// Fenêtres déjà fermées. Le sélecteur leur survit, et chacune numérote ses demandes depuis 1.
    closed_windows: u32,
    games: Games,
    /// Refait seulement quand les règles changent, avec `other_files`.
    expected: ExpectedFiles,
    other_files: OtherFiles,
    updates: Updates,
    window_open: bool,
}
impl Worker {
    fn acquire(&mut self) -> Result<(), String> {
        if self.controller.is_some() {
            return Ok(());
        }
        // Des fichiers illisibles gardent le contrôle unique : la relecture le reprend sans le
        // relâcher, pour qu'aucune autre instance ne le prenne entre-temps (#32).
        let mut lease = self.lease.take();
        let mut open_listener = self.open_listener.take();
        let mut data_lock = self.data_lock.take();
        self.diagnostics = None;
        self.settings_unreadable = false;
        if !self.notifications_ready {
            return Err(
                "Les notifications Windows sont indisponibles. Relancez PowerPlanSync.".into(),
            );
        }
        if !self.options.demo && !session::is_active_interactive_session(&self.owner) {
            return Err("Cette session n’est pas active. Le contrôle reste suspendu.".into());
        }
        if self.options.demo {
            if data_lock.is_none() {
                std::fs::create_dir_all(&self.options.data_directory)
                    .map_err(|_| "Le dossier de démonstration est inaccessible.")?;
                data_lock = Some(
                    OpenOptions::new()
                        .read(true)
                        .write(true)
                        .create(true)
                        .truncate(false)
                        .share_mode(0)
                        .open(self.options.data_directory.join("demo.lock"))
                        .map_err(|_| "Cette démonstration est déjà ouverte dans ce dossier.")?,
                );
            }
        } else {
            if lease.is_none() {
                lease = Some(ControlLease::acquire_controller().map_err(lease_refusal)?);
            }
            if open_listener.is_none()
                && let Some(sender) = self.sender.clone()
            {
                open_listener = Some(OpenListener::start(self.owner.clone(), sender)?);
            }
        }
        let directory = self.data_folder();
        // Même si la suite échoue, l'instance reste celle qui contrôle : elle garde son verrou et
        // rouvre sa fenêtre au second lancement (FR-016).
        self.open_listener = open_listener;
        self.lease = lease;
        self.data_lock = data_lock;
        self.diagnostics = crate::diagnostics::Diagnostics::open(&directory).ok();
        let mut store = FileStore::new(directory).map_err(|e| error_message(&e))?;
        if let Err(error) = store.load_configuration() {
            self.settings_unreadable = true;
            return Err(error_message(&error));
        }
        let mut controller = Controller::open(
            RuntimePower::new(self.options.demo),
            store,
            Owner {
                user: if self.options.demo {
                    format!("demo:{}", self.owner.sid)
                } else {
                    self.owner.sid.clone()
                },
                session_id: self.owner.session_id,
            },
        )
        .map_err(|e| error_message(&e))?;
        let view = controller.view();
        // Le plan de départ d'abord : le découvrir plus tard passerait pour un changement.
        self.refresh_other_files(&view);
        // Rien n'était observé pendant que le contrôle était perdu.
        self.other_files.stop_counting();
        let snapshot = self.snapshot(&view.configuration, true);
        let _ = controller.handle(Command::Observe(snapshot));
        let startup_error = if self.options.demo {
            None
        } else {
            match windows::startup::current_executable_state() {
                Ok(windows::startup::StartupState::Enabled)
                    if !controller.view().configuration.start_at_login =>
                {
                    Some(crate::interface::strings::START_AT_LOGIN_STILL_ENABLED.into())
                }
                Ok(windows::startup::StartupState::Disabled)
                    if controller.view().configuration.start_at_login =>
                {
                    Some(crate::interface::strings::START_AT_LOGIN_NO_LONGER_ENABLED.into())
                }
                Ok(windows::startup::StartupState::Conflict(_)) => {
                    Some(crate::interface::strings::START_AT_LOGIN_CONFLICT.into())
                }
                Err(_) => Some(crate::interface::strings::START_AT_LOGIN_UNCHECKED.into()),
                _ => None,
            }
        };
        self.controller = Some(controller);
        // La perte de session a pu rendre le contrôle par la même commande que **Quitter**.
        self.quit_requested = false;
        self.error = startup_error;
        Ok(())
    }
    /// Le dossier de `config.json` ; une démonstration garde le sien.
    fn data_folder(&self) -> PathBuf {
        if self.options.demo {
            self.options.data_directory.join("simulation")
        } else {
            self.options.data_directory.clone()
        }
    }
    fn power_source(&self) -> PowerSource {
        if self.options.demo {
            PowerSource::Ac
        } else {
            read_power_source()
        }
    }
    fn snapshot(&mut self, config: &Configuration, include_processes: bool) -> Snapshot {
        let now_ms = self.started.elapsed().as_millis().min(u64::MAX as u128) as u64;
        if self.options.demo {
            return Snapshot {
                now_ms,
                // Deux logiciels, pour que le schéma montre aussi l'étape « Ensuite ».
                verified: config
                    .rules
                    .iter()
                    .filter(|rule| self.demo_running && rule.enabled)
                    .take(2)
                    .zip(1..)
                    .map(|(rule, pid)| ProcessInstance {
                        key: ProcessKey {
                            pid,
                            creation_time: 1,
                            session_id: self.owner.session_id,
                        },
                        executable: rule.executable.clone(),
                    })
                    .collect(),
                uncertain_pids: vec![],
                complete: true,
                power_source: self.power_source(),
                session_active: true,
            };
        }
        let mut result = Snapshot {
            now_ms,
            session_active: session::is_active_interactive_session(&self.owner),
            power_source: self.power_source(),
            complete: true,
            ..Default::default()
        };
        if include_processes && config.rules.iter().any(|r| r.enabled) {
            self.watch_rules(&config.rules);
            let files = windows::processes::observe_files(&self.expected, self.owner.session_id);
            // Une lecture échouée ne dit rien des fichiers ouverts.
            self.record_files(&mut result, files.unwrap_or_default());
        }
        result
    }
    /// Sépare ce qui décide du plan de ce qui est seulement signalé (FR-030).
    fn record_files(&mut self, result: &mut Snapshot, files: FileObservation) {
        let FileObservation {
            verified,
            uncertain_pids,
            seen,
        } = files;
        self.other_files
            .observe(result.now_ms, &seen, windows::processes::name_on_disk);
        result.complete = seen.complete;
        result.verified = verified;
        result.uncertain_pids = uncertain_pids;
    }
    fn watch_rules(&mut self, rules: &[AppRule]) {
        if self.other_files.set_rules(rules) {
            self.expected = ExpectedFiles::new(rules);
        }
    }
    /// Met le message « autre fichier » en accord avec les règles et le plan du moment.
    fn refresh_other_files(&mut self, view: &ViewState) {
        self.watch_rules(&view.configuration.rules);
        self.other_files.set_plan((
            view.cycle.as_ref().map(|cycle| cycle.id),
            view.observed_plan,
        ));
        if !view.poll_processes {
            self.other_files.stop_counting();
        }
    }
    fn request_games(&mut self) {
        self.games.wanted = true;
        let Some(sender) = self.sender.clone().filter(|_| !self.games.reading) else {
            return;
        };
        self.games.reading = true;
        let demo = self.options.demo;
        std::thread::spawn(move || {
            // La fenêtre attend une réponse, même si la lecture d'un fichier inattendu échoue.
            let (listing, line) = std::panic::catch_unwind(|| read_games(demo))
                .unwrap_or_else(|_| (Listing::default(), "lecture interrompue".into()));
            let _ = sender.send(AppEvent::GamesRead(listing, line));
        });
    }
    fn games_read(&mut self, listing: Listing, line: &str) {
        self.games.reading = false;
        if let Some(log) = &mut self.diagnostics {
            let _ = log.record("jeux", line);
        }
        if !std::mem::take(&mut self.games.wanted) {
            return;
        }
        self.games.number += 1;
        self.games.listing = Some(listing);
        self.send_games();
    }
    fn send_games(&mut self) {
        let Some(listing) = &self.games.listing else {
            return;
        };
        let games = listing.display(&self.view().configuration.rules);
        let (parts, omitted) = game_list::split(self.games.number, games);
        if omitted > 0
            && let Some(log) = &mut self.diagnostics
        {
            let _ = log.record("jeux", &format!("{omitted} jeux trop longs à transmettre"));
        }
        for part in parts {
            send_ui(UiCommand::Games(part));
        }
    }
    /// Cherche une mise à jour dans un thread temporaire : une connexion lente ne retarde pas le
    /// suivi.
    fn look_for_update(&mut self) {
        let wanted = self.controller.is_some() && self.view().configuration.auto_update;
        let (Some(installation), Some(sender)) =
            (self.updates.installation.clone(), self.sender.clone())
        else {
            return;
        };
        if !wanted || self.updates.fetching || self.updates.package.is_some() {
            return;
        }
        self.updates.fetching = true;
        let data = self.options.data_directory.clone();
        std::thread::spawn(move || {
            let fetched = windows::update::fetch(&data, &installation);
            let _ = sender.send(AppEvent::UpdateFetched(fetched));
        });
    }
    fn update_fetched(&mut self, fetched: Result<Option<Package>, String>) {
        self.updates.fetching = false;
        self.updates.unfinished = fetched.is_err();
        match fetched {
            // L'option a pu être désactivée pendant le téléchargement.
            Ok(package) => {
                self.updates.package = package.filter(|_| self.view().configuration.auto_update);
            }
            Err(error) => {
                if let Some(log) = &mut self.diagnostics {
                    let _ = log.record("mise à jour", &error);
                }
            }
        }
    }
    /// Le redémarrage ne doit rien interrompre : ni cycle, ni logiciel suivi ouvert, ni fenêtre.
    /// En pause, `open_rules` n'est plus tenu à jour : les logiciels ouverts sont relus ici, et
    /// une lecture incertaine ne prouve pas qu'ils sont fermés (FR-023).
    fn can_install_update(&mut self, view: &ViewState) -> bool {
        self.update_waits(view) && {
            let open = self.snapshot(&view.configuration, true);
            open.complete && open.verified.is_empty() && open.uncertain_pids.is_empty()
        }
    }
    /// Une version prête n'attend plus que la fermeture des logiciels suivis.
    fn update_waits(&self, view: &ViewState) -> bool {
        self.updates.package.is_some()
            && self.controller.is_some()
            && !self.window_open
            && view.cycle.is_none()
            && matches!(
                view.status,
                Status::Unconfigured | Status::Idle | Status::Paused
            )
    }
    fn install_update(&mut self) {
        if let (Some(log), Some(package)) = (&mut self.diagnostics, &self.updates.package) {
            let _ = log.record("mise à jour", &format!("version {}", package.version));
        }
        self.updates.installing = self.command(Command::Quit);
        if !self.updates.installing {
            self.updates.package = None;
        }
    }
    fn window_closed(&mut self) {
        self.window_open = false;
        self.closed_windows += 1;
        self.games.listing = None;
        self.games.wanted = false;
    }
    /// Les règles à ajouter pour ces jeux, ou la raison du refus de tous.
    fn game_rules(
        &self,
        rules: &[AppRule],
        choices: Vec<game_list::GameChoice>,
        plan: PlanId,
    ) -> Result<Vec<AppRule>, String> {
        let listing = self.games.listing.as_ref().ok_or(game_list::STALE_LIST)?;
        if choices.is_empty() {
            return Err("Choisissez au moins un jeu.".into());
        }
        let mut all = rules.to_vec();
        for choice in &choices {
            let game = listing.choose(
                choice,
                // Les jeux d'une démonstration n'existent pas.
                |path| self.options.demo || path.is_file(),
                |text| self.selected_path(text),
            )?;
            if all.iter().any(|r| r.executable == game.executable) {
                return Err(format!(
                    "Le fichier choisi pour {} est déjà dans la liste.",
                    game.name
                ));
            }
            all.push(AppRule {
                id: next_rule_id(&all)?,
                label: game.name,
                executable: game.executable,
                plan,
                enabled: true,
                alternatives: game.alternatives,
            });
        }
        Ok(all)
    }
    fn power_notification(&mut self, notification: windows::power::PowerNotification) {
        match notification {
            windows::power::PowerNotification::Suspend => (),
            windows::power::PowerNotification::ResumeAutomatic => {
                // L'horloge a continué pendant la veille.
                self.other_files.stop_counting();
                self.command(Command::Refresh);
                self.observe(true);
            }
            _ => self.windows_changed(),
        }
    }
    /// Le plan actif ou l'alimentation a pu changer dans Windows. La fenêtre montre les deux, même
    /// en pause ou sans contrôle.
    fn windows_changed(&mut self) {
        if self.controller.is_none() {
            self.refresh_read_only();
            return;
        }
        self.command(Command::Refresh);
        if self.view().poll_processes {
            self.observe(true);
        } else {
            self.command(Command::PowerSource(self.power_source()));
        }
    }
    fn observe(&mut self, include_processes: bool) {
        if let Some(controller) = &self.controller {
            let configuration = controller.view().configuration;
            let snapshot = self.snapshot(&configuration, include_processes);
            self.command(Command::Observe(snapshot));
        }
    }
    fn command(&mut self, command: Command) -> bool {
        let preserve_message = matches!(
            command,
            Command::Refresh | Command::Observe(_) | Command::PowerSource(_)
        );
        if !preserve_message {
            self.quit_requested = matches!(command, Command::Quit | Command::QuitAnyway);
        }
        if let Some(controller) = &mut self.controller {
            match controller.handle(command) {
                Ok(_) => {
                    if !preserve_message {
                        self.error = None;
                    }
                    true
                }
                Err(error) => {
                    if let Some(log) = &mut self.diagnostics {
                        let _ = log.record("erreur", &error.to_string());
                    }
                    self.error = Some(error_message(&error));
                    false
                }
            }
        } else {
            false
        }
    }
    fn refresh_read_only(&mut self) {
        let mut view = empty_view(self.error.as_deref().unwrap_or("Contrôle indisponible"));
        let mut power = RuntimePower::new(self.options.demo);
        if let Ok(plans) = power.plans() {
            view.plans = plans;
        }
        view.observed_plan = power.active_plan().ok();
        view.power_source = self.power_source();
        self.read_only_view = Some(view);
    }
    fn view(&self) -> ViewState {
        self.controller
            .as_ref()
            .map(|c| c.view())
            .unwrap_or_else(|| {
                let mut view = self
                    .read_only_view
                    .clone()
                    .unwrap_or_else(|| empty_view("Contrôle indisponible"));
                view.status = Status::Blocked(Error::InvalidConfiguration(
                    self.error
                        .clone()
                        .unwrap_or_else(|| "Contrôle indisponible".into()),
                ));
                view
            })
    }
    fn selected_path(&self, text: &str) -> Result<ExecutablePath, String> {
        if !self.chosen.contains_key(text)
            && let Some(rule) = self
                .view()
                .configuration
                .rules
                .iter()
                .find(|r| r.executable.display() == text)
        {
            return Ok(rule.executable.clone());
        }
        let path = self
            .chosen
            .get(text)
            .cloned()
            .unwrap_or_else(|| PathBuf::from(text));
        if !path.is_absolute()
            || !path.is_file()
            || !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        {
            return Err("Choisissez un fichier .exe existant avec un chemin complet.".into());
        }
        windows::processes::normalized_path_units(&path)
            .map(ExecutablePath)
            .map_err(|_| "Le chemin de ce logiciel ne peut pas être vérifié.".into())
    }
    /// Ignore la réponse demandée par une fenêtre fermée depuis.
    fn file_chosen(&mut self, window: u32, request: u32, result: Result<Option<PathBuf>, String>) {
        if window != self.closed_windows {
            return;
        }
        match result {
            Ok(Some(path)) => self.select(request, path),
            Ok(None) => (),
            Err(error) => self.error = Some(error),
        }
    }
    fn select(&mut self, request: u32, path: PathBuf) {
        let text = path.to_string_lossy().into_owned();
        let label = path
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        self.chosen.insert(text.clone(), path);
        send_ui(UiCommand::EditorExecutable {
            request,
            text,
            label,
        });
    }
    fn action(&mut self, action: UiAction) -> Result<(), String> {
        match action {
            UiAction::WindowOpened => {
                self.window_open = true;
                // Le message de retrait ne suit que les retraits faits fenêtre ouverte.
                self.removed = None;
                if self.controller.is_none() {
                    self.refresh_read_only();
                } else {
                    self.command(Command::Refresh);
                }
                return Ok(());
            }
            UiAction::DismissRemoval => {
                self.removed = None;
                return Ok(());
            }
            UiAction::OpenWindowsSettings => {
                // La liste des plans : la page « Alimentation » des Paramètres n'en montre aucune.
                std::process::Command::new("control.exe")
                    .args(["/name", "Microsoft.PowerOptions"])
                    .spawn()
                    .map_err(|_| "Les réglages Windows ne peuvent pas être ouverts.")?;
                return Ok(());
            }
            UiAction::OpenDataFolder => {
                std::process::Command::new("explorer.exe")
                    .arg(self.data_folder())
                    .spawn()
                    .map_err(|_| "Le dossier des données ne peut pas être ouvert.")?;
                return Ok(());
            }
            UiAction::OpenGuide(section) => {
                let url = match section {
                    GuideSection::Start => GUIDE,
                    GuideSection::UnreadableSettings => GUIDE_UNREADABLE_SETTINGS,
                };
                std::process::Command::new("explorer.exe")
                    .arg(url)
                    .spawn()
                    .map_err(|_| "Le guide ne peut pas être ouvert.")?;
                return Ok(());
            }
            UiAction::OpenLicenses => {
                let mut explorer = std::process::Command::new("explorer.exe");
                // L'explorateur attend les guillemets autour du seul chemin, qu'`arg` placerait
                // autour de tout l'argument.
                match packaged_notices() {
                    Some(notices) => explorer.raw_arg(format!("/select,\"{}\"", notices.display())),
                    None => explorer.arg(NOTICES_ONLINE),
                };
                explorer
                    .spawn()
                    .map_err(|_| "Les licences ne peuvent pas être ouvertes.")?;
                return Ok(());
            }
            UiAction::Quit | UiAction::QuitAfterFailedRestore => {
                if self.controller.is_none() {
                    send_ui(UiCommand::Quit);
                } else {
                    self.command(if action == UiAction::Quit {
                        Command::Quit
                    } else {
                        Command::QuitAnyway
                    });
                }
                return Ok(());
            }
            UiAction::Retry | UiAction::ReloadConfiguration if self.controller.is_none() => {
                // La configuration relue n'est plus celle d'où le logiciel a été retiré.
                self.removed = None;
                return self.acquire();
            }
            UiAction::BrowseForExecutable { request } => {
                // Un seul sélecteur à la fois : un double clic n'en ouvre pas un second.
                if self.choosing.load(Ordering::SeqCst) {
                    return Err("Le sélecteur de fichier est déjà ouvert.".into());
                }
                if let Some(sender) = self.sender.clone()
                    && !self.choosing.swap(true, Ordering::SeqCst)
                {
                    let choosing = Arc::clone(&self.choosing);
                    let window = self.closed_windows;
                    std::thread::spawn(move || {
                        let result =
                            windows::file_dialog::choose_executable_in_sta().map_err(|_| {
                                "Le sélecteur de fichier ne peut pas être ouvert.".to_string()
                            });
                        choosing.store(false, Ordering::SeqCst);
                        let _ = sender.send(AppEvent::Chosen {
                            window,
                            request,
                            result,
                        });
                    });
                }
                return Ok(());
            }
            UiAction::ChooseRunningApplication { .. } => {
                if self.options.demo {
                    let path = std::env::current_exe()
                        .map_err(|_| "Le logiciel témoin est indisponible.")?;
                    self.running = vec![path.clone()];
                    let apps = vec![RunningAppDisplay {
                        label: "Logiciel témoin simulé".into(),
                        path: path.to_string_lossy().into_owned(),
                        accessible: true,
                    }];
                    send_ui(UiCommand::RunningApps(apps));
                    return Ok(());
                }
                let apps = windows::processes::running_apps(self.owner.session_id)
                    .map_err(|_| "La liste des applications est indisponible.")?;
                self.running = apps
                    .verified
                    .iter()
                    .map(|p| p.executable_path.clone())
                    .collect();
                // Les applications vérifiables d'abord : leur rang est l'index que renvoie
                // `SelectRunningApplication`.
                let display = apps
                    .verified
                    .into_iter()
                    .map(|p| RunningAppDisplay {
                        label: p.image_name.to_string_lossy().into_owned(),
                        path: p.executable_path.to_string_lossy().into_owned(),
                        accessible: true,
                    })
                    .chain(apps.inaccessible.into_iter().map(|name| RunningAppDisplay {
                        label: name.to_string_lossy().into_owned(),
                        path: String::new(),
                        accessible: false,
                    }))
                    .collect();
                send_ui(UiCommand::RunningApps(display));
                return Ok(());
            }
            UiAction::RequestGames => {
                self.request_games();
                return Ok(());
            }
            UiAction::SelectRunningApplication { request, index } => {
                if let Some(path) = self.running.get(index).cloned() {
                    self.select(request, path);
                }
                return Ok(());
            }
            _ => (),
        }
        if self.controller.is_none() {
            return Err(
                "Corrigez le problème signalé puis réessayez. Les fichiers sont conservés.".into(),
            );
        }
        if matches!(action, UiAction::DemoStart | UiAction::DemoStop) {
            if self.options.demo {
                self.demo_running = action == UiAction::DemoStart;
                self.observe(true);
            }
            return Ok(());
        }
        if matches!(
            action,
            UiAction::Pause | UiAction::Resume | UiAction::Retry | UiAction::ReloadConfiguration
        ) {
            self.observe(true);
            if action == UiAction::ReloadConfiguration {
                self.removed = None;
            }
            let command = match action {
                UiAction::Pause => Command::Pause,
                UiAction::Resume => Command::Resume,
                UiAction::ReloadConfiguration => Command::ReloadConfiguration,
                _ if self.quit_requested => Command::Quit,
                _ => Command::Retry,
            };
            self.command(command);
            return Ok(());
        }
        let view = self.view();
        let mut config = view.configuration.clone();
        let plan = |id: &str| {
            view.plans
                .iter()
                .find(|p| p.id.to_string() == id)
                .map(|p| p.id)
                .ok_or_else(|| "Ce plan n’est plus disponible. Actualisez la fenêtre.".to_string())
        };
        let position = |id: i32| {
            config
                .rules
                .iter()
                .position(|r| r.id.0 == id as u64)
                .ok_or_else(|| "Ce logiciel n’est plus dans la liste.".to_string())
        };
        let editing = matches!(
            action,
            UiAction::AddRule { .. } | UiAction::UpdateRule { .. } | UiAction::AddGames { .. }
        );
        let mut startup_change = None;
        let mut removed = None;
        let mut file_replaced = false;
        match action {
            UiAction::AddRule {
                label,
                path,
                plan_id,
            } => {
                let executable = self.selected_path(&path)?;
                let id = next_rule_id(&config.rules)?;
                config.rules.push(AppRule {
                    id,
                    label,
                    executable,
                    plan: plan(&plan_id)?,
                    enabled: true,
                    alternatives: vec![],
                });
            }
            UiAction::AddGames {
                list,
                games,
                plan_id,
            } => {
                if list != self.games.number {
                    self.send_games();
                    return Err(game_list::STALE_LIST.into());
                }
                config.rules = self.game_rules(&config.rules, games, plan(&plan_id)?)?;
            }
            UiAction::AnswerOtherFile { id, answer } => {
                // Le message a disparu pendant le clic : rien ne reste à répondre.
                let Some((rule, file)) = self.other_files.reported(id) else {
                    return Ok(());
                };
                let index = position(rule.0 as i32)?;
                match answer {
                    OtherFileAnswer::Keep => config.rules[index].keep_instead_of(&file),
                    OtherFileAnswer::Replace => config.rules[index].replace_with(&file),
                }
                file_replaced = answer == OtherFileAnswer::Replace;
            }
            UiAction::UpdateRule {
                rule_id,
                label,
                path,
                plan_id,
            } => {
                let index = position(rule_id)?;
                let executable = self.selected_path(&path)?;
                let rule = &mut config.rules[index];
                rule.label = label;
                rule.change_executable(executable);
                rule.plan = plan(&plan_id)?;
            }
            UiAction::DeleteRule { rule_id } => {
                let index = position(rule_id)?;
                let rule = config.rules.remove(index);
                removed = Some((index, rule, config.automation_enabled));
            }
            UiAction::UndoDelete => {
                let Some((index, rule, automation)) = self.removed.clone() else {
                    return Ok(());
                };
                config.rules.insert(index.min(config.rules.len()), rule);
                config.automation_enabled |= automation;
            }
            UiAction::SetRuleEnabled { rule_id, enabled } => {
                let index = position(rule_id)?;
                config.rules[index].enabled = enabled;
            }
            UiAction::MoveRuleUp { rule_id } => {
                let index = position(rule_id)?;
                if index > 0 {
                    config.rules.swap(index, index - 1);
                }
            }
            UiAction::MoveRuleDown { rule_id } => {
                let index = position(rule_id)?;
                if index + 1 < config.rules.len() {
                    config.rules.swap(index, index + 1);
                }
            }
            UiAction::SetReturnPlan { plan_id } => config.return_plan = Some(plan(&plan_id)?),
            UiAction::SetAutomation(value) => config.automation_enabled = value,
            UiAction::SetAllowOnBattery(value) => config.allow_on_battery = value,
            UiAction::SetAutoUpdate(value) => config.auto_update = value,
            UiAction::SetStartAtLogin(value) => {
                if self.options.demo {
                    return Err(crate::interface::strings::START_AT_LOGIN_DEMO.into());
                }
                let default_directory = std::env::var_os("LOCALAPPDATA")
                    .map(|base| PathBuf::from(base).join("PowerPlanSync"));
                if !default_directory.as_ref().is_some_and(|path| {
                    windows::processes::paths_equal(path, &self.options.data_directory)
                }) {
                    return Err(crate::interface::strings::START_AT_LOGIN_CUSTOM_DATA.into());
                }
                let previous = windows::startup::current_executable_state()
                    .map_err(|_| crate::interface::strings::START_AT_LOGIN_UNCHECKED)?;
                windows::startup::set_current_executable_enabled(value)
                    .map_err(|_| crate::interface::strings::START_AT_LOGIN_UNCHANGED)?;
                startup_change = Some(previous);
                config.start_at_login = value;
            }
            _ => return Ok(()),
        }
        if !config.rules.iter().any(|r| r.enabled) {
            config.automation_enabled = false;
        }
        config.validate().map_err(|e| error_message(&e))?;
        let auto_update = config.auto_update;
        self.observe(true);
        let saved = self.command(Command::SaveConfiguration(config));
        // Tout autre enregistrement rend le retrait définitif.
        if saved {
            self.removed = removed;
        }
        // L'observation précédente cherchait encore l'ancien fichier.
        if saved && file_replaced {
            self.observe(true);
        }
        if !saved
            && self.view().configuration.start_at_login == view.configuration.start_at_login
            && let Some(previous) = startup_change
        {
            let _ = windows::startup::set_current_executable_enabled(
                previous == windows::startup::StartupState::Enabled,
            );
        }
        if editing
            && !saved
            && let Some(error) = self.error.clone()
        {
            return Err(error);
        }
        if saved && auto_update != view.configuration.auto_update {
            self.updates.package = None;
            self.look_for_update();
        }
        if editing && saved {
            send_ui(UiCommand::FinishEditorSave);
        }
        Ok(())
    }
}

struct OpenListener {
    stopped: Arc<AtomicBool>,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl OpenListener {
    fn start(owner: session::OwnerIdentity, sender: Sender<AppEvent>) -> Result<Self, String> {
        let stopped = Arc::new(AtomicBool::new(false));
        let thread_stopped = stopped.clone();
        let (ready, result) = mpsc::sync_channel(1);
        let thread = std::thread::spawn(move || match OpenWindowSignal::create(&owner) {
            Ok(signal) => {
                let _ = ready.send(Ok(()));
                while !thread_stopped.load(Ordering::Relaxed) {
                    if signal.wait_for(Duration::from_millis(250)).unwrap_or(false) {
                        let _ = sender.send(AppEvent::Open);
                    }
                }
            }
            Err(_) => {
                let _ = ready.send(Err(
                    "La réouverture de cette instance ne peut pas être préparée.".to_string(),
                ));
            }
        });
        let listener = Self {
            stopped,
            thread: Some(thread),
        };
        result
            .recv()
            .map_err(|_| "La réouverture de cette instance est indisponible.")??;
        Ok(listener)
    }
}

impl Drop for OpenListener {
    fn drop(&mut self) {
        self.stopped.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Un verrou détenu par un autre compte se lit souvent comme un accès refusé : c'est aussi
/// une autre session qui contrôle.
fn lease_refusal(error: session::LeaseError) -> &'static str {
    let access_denied =
        ::windows::core::HRESULT::from_win32(::windows::Win32::Foundation::ERROR_ACCESS_DENIED.0);
    match error {
        session::LeaseError::AlreadyHeld => crate::interface::strings::CONTROL_HELD,
        session::LeaseError::Windows(error) if error.code() == access_denied => {
            crate::interface::strings::CONTROL_HELD
        }
        session::LeaseError::Windows(_) => crate::interface::strings::CONTROL_LOCK_UNREADABLE,
    }
}

/// Ce second lancement a reçu la saisie de l'utilisateur : il cède le premier plan, que
/// l'instance existante transmet à son processus de fenêtre. Il ne connaît pas son PID.
fn request_existing_open(owner: &session::OwnerIdentity) -> bool {
    const ASFW_ANY: u32 = u32::MAX;
    let _ =
        unsafe { ::windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(ASFW_ANY) };
    for _ in 0..20 {
        if session::signal_existing_window(owner).is_ok() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

/// Rend le paquet à installer et son dossier quand l'arrêt sert à une mise à jour.
fn worker(
    options: Options,
    tx: Sender<AppEvent>,
    rx: mpsc::Receiver<AppEvent>,
) -> Option<(Package, PathBuf)> {
    let owner = match session::current_owner() {
        Ok(owner) => owner,
        Err(_) => {
            send_ui(UiCommand::QuitFailure(
                "L’identité de cette session ne peut pas être vérifiée.".into(),
            ));
            return None;
        }
    };
    let notification_tx = tx.clone();
    let notifications = NativeNotifications::start(move |notification| {
        if notification == NativeNotification::Shutdown(session::ShutdownNotification::Ending) {
            let (ack, done) = mpsc::sync_channel(1);
            if notification_tx.send(AppEvent::Shutdown(ack)).is_ok() {
                let _ = done.recv_timeout(Duration::from_millis(1500));
            }
        } else {
            let _ = notification_tx.send(AppEvent::Native(notification));
        }
    });
    let worker_sender = tx.clone();
    let updates = Updates::new(&options);
    let mut worker = Worker {
        updates,
        window_open: false,
        options,
        owner,
        controller: None,
        read_only_view: None,
        lease: None,
        open_listener: None,
        data_lock: None,
        diagnostics: None,
        error: None,
        started: Instant::now(),
        demo_running: false,
        chosen: HashMap::new(),
        running: vec![],
        quit_requested: false,
        settings_unreadable: false,
        removed: None,
        notifications_ready: true,
        sender: None,
        choosing: Arc::default(),
        closed_windows: 0,
        games: Games::default(),
        expected: ExpectedFiles::default(),
        other_files: OtherFiles::default(),
    };
    worker.sender = Some(worker_sender);
    worker.notifications_ready = notifications.is_ok();
    if notifications.is_ok()
        && let Err(error) = worker.acquire()
    {
        worker.error = Some(error);
        if !worker.options.demo && worker.lease.is_none() && request_existing_open(&worker.owner) {
            send_ui(UiCommand::Quit);
            return None;
        }
    }
    if notifications.is_err() {
        worker.error = Some(
            "Les notifications Windows sont indisponibles. L’automatisation reste suspendue."
                .into(),
        );
        worker.controller = None;
        worker.lease = None;
    }
    if worker.controller.is_none() {
        worker.refresh_read_only();
    }
    if worker.updates.installation.is_some() {
        std::thread::spawn(move || {
            std::thread::sleep(FIRST_UPDATE_CHECK);
            let mut last = None;
            loop {
                let now = SystemTime::now();
                if update_is_due(last, now) {
                    if tx.send(AppEvent::UpdateDue).is_err() {
                        break;
                    }
                    last = Some(now);
                }
                std::thread::sleep(UPDATE_CLOCK);
            }
        });
    }
    let mut previous = None;
    let mut next_poll = Instant::now();
    loop {
        let view = worker.view();
        if view.status == Status::Exited {
            send_ui(UiCommand::Quit);
            break;
        }
        if worker.can_install_update(&view) {
            worker.install_update();
            continue;
        }
        let mut display = presentation::display(
            &view,
            worker.options.demo,
            worker.demo_running,
            worker.error.clone(),
        );
        if worker.controller.is_none() {
            display = if worker.settings_unreadable {
                presentation::settings_unreadable(display)
            } else {
                presentation::without_control(display)
            };
        } else if worker.quit_requested && matches!(view.status, Status::Blocked(_)) {
            display = presentation::after_failed_quit(display, &view);
        }
        if worker.controller.is_some() {
            worker.refresh_other_files(&view);
            display.other_file = worker.other_files.display();
            display.removed = worker
                .removed
                .as_ref()
                .map(|(_, rule, _)| rule.label.clone());
        }
        display.update = worker.updates.display();
        if previous.as_ref() != Some(&display) {
            if let Some(log) = &mut worker.diagnostics {
                let _ = log.record(
                    "état",
                    &format!(
                        "{} | {} | {}",
                        display.status, display.observed_plan, display.reason
                    ),
                );
            }
            let alert = display.error_message.is_some()
                && previous
                    .as_ref()
                    .is_none_or(|old: &UiDisplayModel| old.error_message != display.error_message);
            previous = Some(display.clone());
            send_ui(UiCommand::Update {
                model: Box::new(display),
                alert,
            });
        }
        let event = if view.poll_processes {
            match rx.recv_timeout(next_poll.saturating_duration_since(Instant::now())) {
                Ok(event) => Some(event),
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    let start = Instant::now();
                    worker.observe(true);
                    next_poll = start + Duration::from_secs(1);
                    None
                }
                Err(_) => break,
            }
        } else if worker.update_waits(&view) {
            match rx.recv_timeout(UPDATE_RETRY) {
                Ok(event) => Some(event),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(_) => break,
            }
        } else {
            match rx.recv() {
                Ok(event) => Some(event),
                Err(_) => break,
            }
        };
        match event {
            Some(AppEvent::Ui(action)) => {
                if let Err(error) = worker.action(action) {
                    worker.error = Some(error.clone());
                    send_ui(UiCommand::EditorError(error));
                }
            }
            Some(AppEvent::Chosen {
                window,
                request,
                result,
            }) => worker.file_chosen(window, request, result),
            Some(AppEvent::Open) => {
                worker.command(Command::Refresh);
                send_ui(UiCommand::Open);
            }
            Some(AppEvent::WindowLost(reason)) => {
                if let Some(log) = &mut worker.diagnostics {
                    let _ = log.record("fenêtre", reason);
                }
            }
            Some(AppEvent::WindowClosed) => worker.window_closed(),
            Some(AppEvent::GamesRead(listing, line)) => worker.games_read(listing, &line),
            Some(AppEvent::UpdateDue) => {
                // Une minute après le lancement, l'ancienne version s'est arrêtée.
                if let Some(installation) = &worker.updates.installation
                    && !worker.updates.fetching
                    && worker.updates.package.is_none()
                {
                    update::clean(installation, &worker.options.data_directory);
                }
                worker.look_for_update();
            }
            Some(AppEvent::UpdateFetched(fetched)) => worker.update_fetched(fetched),
            Some(AppEvent::Native(NativeNotification::PreferencesChanged)) => {
                send_ui(UiCommand::PreferencesChanged)
            }
            Some(AppEvent::Shutdown(ack)) => {
                worker.command(Command::Quit);
                let _ = ack.send(());
                send_ui(UiCommand::Quit);
                break;
            }
            Some(AppEvent::Native(NativeNotification::Shutdown(
                session::ShutdownNotification::Query,
            ))) => {}
            Some(AppEvent::Native(NativeNotification::Power(notification))) => {
                worker.power_notification(notification);
            }
            Some(AppEvent::Native(NativeNotification::Session(_))) => {
                if !worker.options.demo && !session::is_active_interactive_session(&worker.owner) {
                    worker.command(Command::Quit);
                    worker.controller = None;
                    worker.open_listener = None;
                    worker.lease = None;
                    worker.error = Some(
                        "Session inactive. Le contrôle a été libéré après la tentative de retour."
                            .into(),
                    );
                } else if worker.controller.is_none() && notifications.is_ok() {
                    match worker.acquire() {
                        Ok(()) => (),
                        Err(error) => worker.error = Some(error),
                    }
                } else {
                    worker.observe(true);
                }
            }
            Some(AppEvent::Native(_)) => worker.windows_changed(),
            Some(AppEvent::Stop) => {
                worker.command(Command::Quit);
                break;
            }
            None => (),
        }
    }
    worker.open_listener = None;
    drop(notifications);
    let updates = std::mem::take(&mut worker.updates);
    updates
        .installing
        .then(|| updates.package.zip(updates.installation))
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presentation::{BALANCED, HIGH_PERFORMANCE};

    #[test]
    fn a_lock_held_or_denied_reads_as_another_session_in_control() {
        use ::windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_INVALID_HANDLE};
        use ::windows::core::{Error, HRESULT};
        let windows = |code: u32| {
            session::LeaseError::Windows(Error::from_hresult(HRESULT::from_win32(code)))
        };
        let held = crate::interface::strings::CONTROL_HELD;
        assert_eq!(lease_refusal(session::LeaseError::AlreadyHeld), held);
        assert_eq!(lease_refusal(windows(ERROR_ACCESS_DENIED.0)), held);
        assert_eq!(
            lease_refusal(windows(ERROR_INVALID_HANDLE.0)),
            crate::interface::strings::CONTROL_LOCK_UNREADABLE
        );
    }

    fn demo() -> Worker {
        let directory = std::env::temp_dir().join(format!(
            "pps-runtime-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        Worker {
            options: Options {
                demo: true,
                data_directory: directory,
                start_minimized: false,
            },
            owner: session::OwnerIdentity {
                sid: "runtime-tests".into(),
                session_id: 1,
            },
            controller: None,
            read_only_view: None,
            lease: None,
            open_listener: None,
            data_lock: None,
            diagnostics: None,
            error: None,
            started: Instant::now(),
            demo_running: false,
            chosen: HashMap::new(),
            running: vec![],
            quit_requested: false,
            settings_unreadable: false,
            removed: None,
            notifications_ready: true,
            sender: None,
            choosing: Arc::default(),
            closed_windows: 0,
            games: Games::default(),
            expected: ExpectedFiles::default(),
            other_files: OtherFiles::default(),
            updates: Updates::default(),
            window_open: false,
        }
    }
    fn cleanup(mut worker: Worker) {
        let directory = worker.options.data_directory.clone();
        worker.controller = None;
        worker.data_lock = None;
        drop(worker);
        std::fs::remove_dir_all(directory).unwrap();
    }
    #[test]
    fn demo_ui_actions_apply_then_restore_and_persist_configuration() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let path = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        worker
            .action(UiAction::AddRule {
                label: "Témoin".into(),
                path,
                plan_id: HIGH_PERFORMANCE.to_string(),
            })
            .unwrap();
        worker
            .action(UiAction::SetReturnPlan {
                plan_id: BALANCED.to_string(),
            })
            .unwrap();
        assert_eq!(worker.view().observed_plan, Some(BALANCED));
        worker.action(UiAction::SetAutomation(true)).unwrap();
        worker.action(UiAction::DemoStart).unwrap();
        assert_eq!(worker.view().observed_plan, Some(HIGH_PERFORMANCE));
        assert!(worker.view().cycle.is_some());
        worker.action(UiAction::Quit).unwrap();
        assert_eq!(worker.view().observed_plan, Some(BALANCED));
        assert_eq!(worker.view().status, Status::Exited);
        assert!(
            worker
                .options
                .data_directory
                .join("simulation/config.json")
                .is_file()
        );
        assert!(!worker.options.data_directory.join("config.json").exists());
        cleanup(worker);
    }
    #[test]
    fn another_command_forgets_a_quit_that_failed() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let path = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        for action in [
            UiAction::AddRule {
                label: "Témoin".into(),
                path,
                plan_id: HIGH_PERFORMANCE.to_string(),
            },
            UiAction::SetReturnPlan {
                plan_id: BALANCED.to_string(),
            },
            UiAction::SetAutomation(true),
            UiAction::DemoStart,
        ] {
            worker.action(action).unwrap();
        }
        // Un dossier à la place du fichier temporaire empêche d'écrire le journal.
        let obstacle = worker.data_folder().join("recovery.tmp");
        std::fs::create_dir(&obstacle).unwrap();
        worker.action(UiAction::Quit).unwrap();
        assert!(matches!(worker.view().status, Status::Blocked(_)));
        assert!(worker.quit_requested);
        // Consulter la fenêtre ne change pas ce que **Réessayer** doit refaire.
        worker.action(UiAction::WindowOpened).unwrap();
        assert!(worker.quit_requested);
        worker.action(UiAction::Pause).unwrap();
        assert!(matches!(worker.view().status, Status::Blocked(_)));
        assert!(!worker.quit_requested);

        std::fs::remove_dir(&obstacle).unwrap();
        worker.action(UiAction::Retry).unwrap();
        assert_eq!(worker.view().status, Status::Paused);
        assert_eq!(worker.view().observed_plan, Some(BALANCED));

        // La session quittée rend le contrôle, puis le reprend à son retour.
        worker.command(Command::Quit);
        worker.controller = None;
        worker.acquire().unwrap();
        assert!(!worker.quit_requested);
        cleanup(worker);
    }
    #[test]
    fn an_update_waits_for_the_window_and_the_followed_software() {
        let mut worker = following_games();
        let folder = std::env::temp_dir().join(format!("pps-package-{}", std::process::id()));
        worker.updates.package = Some(Package::for_tests(&folder, &[]));
        let ready = |worker: &mut Worker| worker.can_install_update(&worker.view());

        worker.action(UiAction::DemoStart).unwrap();
        assert!(worker.view().cycle.is_some());
        assert!(!ready(&mut worker));
        worker.action(UiAction::DemoStop).unwrap();
        worker.action(UiAction::Pause).unwrap();
        assert!(ready(&mut worker));

        worker.action(UiAction::WindowOpened).unwrap();
        assert!(!ready(&mut worker));
        worker.window_closed();
        assert!(ready(&mut worker));

        worker.install_update();
        assert!(worker.updates.installing);
        assert_eq!(worker.view().status, Status::Exited);
        cleanup(worker);
    }
    /// En pause, rien ne suit les logiciels : `open_rules` garde l'état d'avant.
    #[test]
    fn an_update_sees_software_opened_or_closed_during_a_pause() {
        let mut worker = following_games();
        worker.updates.package = Some(Package::for_tests(Path::new("absent"), &[]));
        let ready = |worker: &mut Worker| worker.can_install_update(&worker.view());

        worker.action(UiAction::Pause).unwrap();
        worker.demo_running = true;
        assert!(worker.view().open_rules.is_empty());
        assert!(!ready(&mut worker));

        worker.action(UiAction::Resume).unwrap();
        worker.observe(true);
        worker.action(UiAction::Pause).unwrap();
        worker.demo_running = false;
        assert!(!worker.view().open_rules.is_empty());
        assert!(ready(&mut worker));
        cleanup(worker);
    }
    #[test]
    fn updates_are_due_each_day_by_the_wall_clock() {
        let now = SystemTime::now();
        let hours = |count: u64| Duration::from_secs(count * 60 * 60);
        assert!(update_is_due(None, now));
        assert!(!update_is_due(Some(now - hours(23)), now));
        assert!(update_is_due(Some(now - hours(24)), now));
        assert!(update_is_due(Some(now + hours(1)), now));
    }
    #[test]
    fn turning_updates_off_forgets_a_ready_package() {
        let mut worker = following_games();
        worker.updates.package = Some(Package::for_tests(Path::new("absent"), &[]));
        worker.action(UiAction::SetAutoUpdate(false)).unwrap();
        assert_eq!(worker.updates.package, None);
        worker.update_fetched(Ok(Some(Package::for_tests(Path::new("absent"), &[]))));
        assert_eq!(worker.updates.package, None);
        assert!(!worker.view().configuration.auto_update);
        cleanup(worker);
    }
    #[test]
    fn undo_puts_the_removed_rule_back_until_another_change_is_saved() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let directory = worker.options.data_directory.clone();
        for label in ["Premier", "Deuxième", "Troisième"] {
            let path = directory.join(format!("{label}.exe"));
            std::fs::write(&path, b"").unwrap();
            worker
                .action(UiAction::AddRule {
                    label: label.into(),
                    path: path.to_string_lossy().into_owned(),
                    plan_id: HIGH_PERFORMANCE.to_string(),
                })
                .unwrap();
        }
        let labels = |worker: &Worker| {
            worker
                .view()
                .configuration
                .rules
                .iter()
                .map(|rule| rule.label.clone())
                .collect::<Vec<_>>()
        };
        let saved = worker.view().configuration.rules;
        let id = |index: usize| saved[index].id.0 as i32;
        worker
            .action(UiAction::DeleteRule { rule_id: id(1) })
            .unwrap();
        assert_eq!(labels(&worker), ["Premier", "Troisième"]);
        worker.action(UiAction::UndoDelete).unwrap();
        assert_eq!(worker.view().configuration.rules, saved);
        assert!(worker.removed.is_none());

        worker
            .action(UiAction::DeleteRule { rule_id: id(0) })
            .unwrap();
        worker
            .action(UiAction::SetRuleEnabled {
                rule_id: id(2),
                enabled: false,
            })
            .unwrap();
        worker.action(UiAction::UndoDelete).unwrap();
        assert_eq!(labels(&worker), ["Deuxième", "Troisième"]);

        worker
            .action(UiAction::DeleteRule { rule_id: id(1) })
            .unwrap();
        worker.action(UiAction::WindowOpened).unwrap();
        worker.action(UiAction::UndoDelete).unwrap();
        assert_eq!(labels(&worker), ["Troisième"]);

        let last = worker.view().configuration.rules[0].id.0 as i32;
        worker
            .action(UiAction::DeleteRule { rule_id: last })
            .unwrap();
        worker.action(UiAction::ReloadConfiguration).unwrap();
        worker.action(UiAction::UndoDelete).unwrap();
        assert!(labels(&worker).is_empty());
        cleanup(worker);
    }
    #[test]
    fn duplicate_path_preserves_saved_configuration_and_stable_rule_id() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let path = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        worker
            .action(UiAction::AddRule {
                label: "Premier".into(),
                path: path.clone(),
                plan_id: HIGH_PERFORMANCE.to_string(),
            })
            .unwrap();
        let saved = worker.view().configuration;
        assert!(
            worker
                .action(UiAction::AddRule {
                    label: "Double".into(),
                    path: path.clone(),
                    plan_id: BALANCED.to_string()
                })
                .is_err()
        );
        assert_eq!(worker.view().configuration, saved);
        worker
            .action(UiAction::UpdateRule {
                rule_id: saved.rules[0].id.0 as i32,
                label: "Modifié".into(),
                path,
                plan_id: BALANCED.to_string(),
            })
            .unwrap();
        assert_eq!(worker.view().configuration.rules[0].id, saved.rules[0].id);
        assert_eq!(worker.view().configuration.rules[0].plan, BALANCED);
        cleanup(worker);
    }
    #[test]
    fn a_moved_software_gets_its_new_file_and_keeps_its_plan() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let folder = |name: &str| {
            let folder = worker.options.data_directory.join(name);
            std::fs::create_dir(&folder).unwrap();
            folder.join("Atom.exe")
        };
        let (before, after) = (folder("avant"), folder("après"));
        std::fs::write(&before, b"").unwrap();
        for (label, path) in [
            ("Atom", &before),
            ("Autre", &std::env::current_exe().unwrap()),
        ] {
            worker
                .action(UiAction::AddRule {
                    label: label.into(),
                    path: path.to_string_lossy().into_owned(),
                    plan_id: HIGH_PERFORMANCE.to_string(),
                })
                .unwrap();
        }
        let saved = worker.view().configuration;
        std::fs::rename(&before, &after).unwrap();
        // Ce que le dialogue renvoie : tout ce qu'il affichait, sauf le fichier.
        worker.select(1, after.clone());
        worker
            .action(UiAction::UpdateRule {
                rule_id: saved.rules[0].id.0 as i32,
                label: "Atom".into(),
                path: after.to_string_lossy().into_owned(),
                plan_id: HIGH_PERFORMANCE.to_string(),
            })
            .unwrap();
        let mut expected = saved;
        expected.rules[0].executable =
            ExecutablePath(windows::processes::normalized_path_units(&after).unwrap());
        assert_eq!(worker.view().configuration, expected);
        let mut store = FileStore::new(worker.data_folder()).unwrap();
        assert_eq!(store.load_configuration().unwrap(), expected);
        cleanup(worker);
    }
    #[test]
    fn a_failed_save_from_the_dialog_reaches_the_dialog() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let path = std::env::current_exe()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        worker
            .action(UiAction::AddRule {
                label: "Témoin".into(),
                path: path.clone(),
                plan_id: HIGH_PERFORMANCE.to_string(),
            })
            .unwrap();
        let saved = worker.view().configuration;
        let directory = worker.options.data_directory.clone();
        std::fs::write(directory.join("simulation/config.json"), b"illisible").unwrap();
        let unsaved = crate::interface::strings::error_message(&Error::Storage(String::new()));

        let update = UiAction::UpdateRule {
            rule_id: saved.rules[0].id.0 as i32,
            label: "Modifié".into(),
            path,
            plan_id: BALANCED.to_string(),
        };
        assert_eq!(worker.action(update), Err(unsaved.clone()));
        let other = directory.join("Autre.exe");
        std::fs::write(&other, b"").unwrap();
        let add = UiAction::AddRule {
            label: "Autre".into(),
            path: other.to_string_lossy().into_owned(),
            plan_id: HIGH_PERFORMANCE.to_string(),
        };
        assert_eq!(worker.action(add), Err(unsaved));
        assert_eq!(worker.view().configuration, saved);
        cleanup(worker);
    }
    #[test]
    fn suspend_keeps_cycle_and_resume_observes_current_processes() {
        let mut worker = demo();
        worker.acquire().unwrap();
        worker
            .action(UiAction::AddRule {
                label: "Témoin".into(),
                path: std::env::current_exe()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                plan_id: HIGH_PERFORMANCE.to_string(),
            })
            .unwrap();
        worker
            .action(UiAction::SetReturnPlan {
                plan_id: BALANCED.to_string(),
            })
            .unwrap();
        worker.action(UiAction::SetAutomation(true)).unwrap();
        worker.action(UiAction::DemoStart).unwrap();
        let journal_path = worker
            .options
            .data_directory
            .join("simulation/recovery.json");
        let journal = std::fs::read(&journal_path).unwrap();
        let cycle = worker.view().cycle;
        worker.power_notification(windows::power::PowerNotification::Suspend);
        assert_eq!(worker.view().observed_plan, Some(HIGH_PERFORMANCE));
        assert_eq!(worker.view().cycle, cycle);
        assert_eq!(std::fs::read(journal_path).unwrap(), journal);
        worker.demo_running = false;
        worker.power_notification(windows::power::PowerNotification::ResumeAutomatic);
        assert!(matches!(worker.view().status, Status::ExitGrace { .. }));
        cleanup(worker);
    }

    #[test]
    fn custom_data_directory_rejects_startup_before_touching_windows() {
        let mut worker = demo();
        worker.acquire().unwrap();
        worker.options.demo = false;
        let original = worker.view().configuration;
        for enabled in [true, false] {
            let error = worker
                .action(UiAction::SetStartAtLogin(enabled))
                .unwrap_err();
            assert!(error.contains("dossier de données personnalisé"));
            assert_eq!(worker.view().configuration, original);
        }
        cleanup(worker);
    }

    #[test]
    fn second_launch_waits_for_the_lease_owners_open_signal() {
        let mut owner = session::current_owner().unwrap();
        owner.session_id = u32::MAX - std::process::id();
        let listener_owner = owner.clone();
        let listener = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(150));
            let signal = OpenWindowSignal::create(&listener_owner).unwrap();
            signal.wait_for(Duration::from_secs(2)).unwrap()
        });
        assert!(request_existing_open(&owner));
        assert!(listener.join().unwrap());
    }
    #[test]
    fn demo_never_consumes_a_live_journal_and_locks_the_directory() {
        let mut worker = demo();
        std::fs::create_dir_all(&worker.options.data_directory).unwrap();
        std::fs::write(
            worker.options.data_directory.join("recovery.json"),
            "live journal untouched",
        )
        .unwrap();
        worker.acquire().unwrap();
        let mut second = demo();
        second.options.data_directory = worker.options.data_directory.clone();
        assert!(second.acquire().is_err());
        assert_eq!(
            std::fs::read_to_string(worker.options.data_directory.join("recovery.json")).unwrap(),
            "live journal untouched"
        );
        cleanup(worker);
    }
    #[test]
    fn reloading_a_repaired_configuration_takes_control_without_changing_the_plan() {
        let mut worker = demo();
        let directory = worker.options.data_directory.join("simulation");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("config.json");
        std::fs::write(&path, "broken configuration").unwrap();
        assert!(worker.acquire().is_err());
        assert!(worker.settings_unreadable);
        assert!(worker.action(UiAction::ReloadConfiguration).is_err());
        assert!(worker.controller.is_none());
        let repaired = Configuration {
            return_plan: Some(BALANCED),
            ..Default::default()
        };
        std::fs::write(&path, serde_json::to_vec(&repaired).unwrap()).unwrap();
        worker.action(UiAction::ReloadConfiguration).unwrap();
        assert!(worker.controller.is_some());
        assert!(!worker.settings_unreadable);
        assert_eq!(worker.view().configuration, repaired);
        assert_eq!(worker.view().observed_plan, Some(BALANCED));
        cleanup(worker);
    }
    #[test]
    fn corrupt_configuration_stays_read_only_and_is_not_reset() {
        let mut worker = demo();
        let directory = worker.options.data_directory.join("simulation");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("config.json"), "broken configuration").unwrap();
        assert!(worker.acquire().is_err());
        assert!(worker.controller.is_none());
        worker.action(UiAction::WindowOpened).unwrap();
        assert_eq!(worker.view().observed_plan, Some(BALANCED));
        assert_eq!(worker.view().plans.len(), 3);
        assert!(worker.action(UiAction::SetAutomation(true)).is_err());
        assert_eq!(
            std::fs::read_to_string(directory.join("config.json")).unwrap(),
            "broken configuration"
        );
        cleanup(worker);
    }

    #[test]
    fn unreadable_settings_keep_control_until_they_are_reloaded() {
        let mut worker = demo();
        let directory = worker.options.data_directory.join("simulation");
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("config.json");
        std::fs::write(&path, "broken configuration").unwrap();
        assert!(worker.acquire().is_err());
        assert!(worker.settings_unreadable);
        assert!(worker.data_lock.is_some());
        let mut second = demo();
        second.options.data_directory = worker.options.data_directory.clone();
        assert!(second.acquire().is_err());
        assert!(!second.settings_unreadable);

        assert!(worker.action(UiAction::ReloadConfiguration).is_err());
        assert!(worker.data_lock.is_some());
        assert!(second.acquire().is_err());
        std::fs::write(
            &path,
            serde_json::to_vec(&Configuration::default()).unwrap(),
        )
        .unwrap();
        worker.action(UiAction::ReloadConfiguration).unwrap();
        assert!(worker.controller.is_some());
        assert!(worker.data_lock.is_some());
        assert!(second.acquire().is_err());
        cleanup(worker);
    }

    #[test]
    fn the_power_source_stays_current_while_paused() {
        let mut worker = following_games();
        worker.action(UiAction::Pause).unwrap();
        worker.command(Command::Observe(Snapshot {
            power_source: PowerSource::Battery,
            session_active: true,
            complete: true,
            ..Default::default()
        }));
        assert_eq!(worker.view().power_source, PowerSource::Battery);
        // La démonstration est toujours sur secteur.
        worker.power_notification(windows::power::PowerNotification::StatusChanged);
        assert_eq!(worker.view().power_source, PowerSource::Ac);
        assert_eq!(worker.view().status, Status::Paused);
        cleanup(worker);
    }

    #[test]
    fn a_power_change_reads_no_process_that_nothing_reads_again() {
        let mut worker = following_games();
        worker.action(UiAction::SetAutomation(false)).unwrap();
        worker.demo_running = true;
        worker.power_notification(windows::power::PowerNotification::StatusChanged);
        assert_eq!(worker.view().open_rules, []);
        cleanup(worker);
    }

    #[test]
    fn a_plan_changed_in_windows_is_shown_without_control() {
        let mut worker = demo();
        let directory = worker.options.data_directory.join("simulation");
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(directory.join("config.json"), "broken configuration").unwrap();
        assert!(worker.acquire().is_err());
        worker.action(UiAction::WindowOpened).unwrap();
        worker.read_only_view.as_mut().unwrap().observed_plan = Some(HIGH_PERFORMANCE);
        worker.windows_changed();
        assert_eq!(worker.view().observed_plan, Some(BALANCED));
        cleanup(worker);
    }

    #[test]
    fn an_unreadable_journal_keeps_the_single_instance() {
        let mut worker = demo();
        let directory = worker.options.data_directory.join("simulation");
        std::fs::create_dir_all(&directory).unwrap();
        let journal = directory.join("recovery.json");
        std::fs::write(&journal, "illisible").unwrap();
        assert!(worker.acquire().is_err());
        assert!(!worker.settings_unreadable);
        let mut second = demo();
        second.options.data_directory = worker.options.data_directory.clone();
        assert!(second.acquire().is_err());
        assert!(worker.data_lock.is_some());
        assert!(second.data_lock.is_none());

        assert!(worker.action(UiAction::Retry).is_err());
        assert!(worker.data_lock.is_some());
        assert_eq!(std::fs::read_to_string(&journal).unwrap(), "illisible");
        std::fs::remove_file(&journal).unwrap();
        worker.action(UiAction::Retry).unwrap();
        assert!(worker.controller.is_some());
        cleanup(worker);
    }

    #[test]
    fn failed_setup_keeps_the_directory_until_the_instance_quits() {
        let future = Configuration {
            schema_version: 2,
            ..Default::default()
        };
        let unsupported_rule = Configuration {
            rules: vec![AppRule {
                id: RuleId(i32::MAX as u64 + 1),
                label: "Témoin".into(),
                executable: ExecutablePath(vec![65]),
                plan: BALANCED,
                enabled: true,
                alternatives: vec![],
            }],
            ..Default::default()
        };
        for contents in [
            b"invalid configuration".to_vec(),
            serde_json::to_vec(&future).unwrap(),
            serde_json::to_vec(&unsupported_rule).unwrap(),
        ] {
            let mut worker = demo();
            let directory = worker.options.data_directory.join("simulation");
            std::fs::create_dir_all(&directory).unwrap();
            let configuration_path = directory.join("config.json");
            std::fs::write(&configuration_path, &contents).unwrap();
            assert!(worker.acquire().is_err());
            assert!(worker.controller.is_none());
            assert_eq!(std::fs::read(&configuration_path).unwrap(), contents);
            assert!(worker.data_lock.is_some());
            assert!(worker.action(UiAction::Retry).is_err());
            assert!(worker.controller.is_none());
            assert!(worker.data_lock.is_some());
            worker.data_lock = None;
            let independently_acquired = OpenOptions::new()
                .read(true)
                .write(true)
                .share_mode(0)
                .open(worker.options.data_directory.join("demo.lock"))
                .unwrap();
            drop(independently_acquired);
            cleanup(worker);
        }
    }

    fn choice(game: u32, file: u32) -> game_list::GameChoice {
        game_list::GameChoice {
            game,
            file: game_list::GameFile::Candidate(file),
        }
    }

    fn add_games(list: u32, games: &[(u32, u32)]) -> UiAction {
        UiAction::AddGames {
            list,
            games: games.iter().map(|(g, f)| choice(*g, *f)).collect(),
            plan_id: HIGH_PERFORMANCE.to_string(),
        }
    }

    /// Une démonstration dont la liste de jeux a été lue.
    fn demo_with_games() -> Worker {
        let mut worker = demo();
        worker.acquire().unwrap();
        worker.action(UiAction::RequestGames).unwrap();
        let (listing, line) = read_games(true);
        worker.games_read(listing, &line);
        worker
    }

    #[test]
    fn chosen_games_are_added_in_order_with_their_other_files() {
        let mut worker = demo_with_games();
        worker.action(add_games(1, &[(0, 0), (3, 1)])).unwrap();
        let rules = worker.view().configuration.rules;
        let labels: Vec<_> = rules.iter().map(|rule| rule.label.as_str()).collect();
        assert_eq!(labels, ["Cendres du Nord", "Le Dernier Phare"]);
        assert_ne!(rules[0].id, rules[1].id);
        assert!(
            rules
                .iter()
                .all(|rule| rule.enabled && rule.plan == HIGH_PERFORMANCE)
        );
        assert_eq!(rules[0].alternatives, []);
        assert!(
            rules[1]
                .executable
                .display()
                .ends_with(r"\PHARE_VULKAN.EXE")
        );
        assert_eq!(rules[1].alternatives.len(), 2);
        let mut store = FileStore::new(worker.data_folder()).unwrap();
        assert_eq!(store.load_configuration().unwrap().rules, rules);

        // Modifier le nom garde les autres fichiers ; changer de fichier les oublie.
        let update = |path: String| UiAction::UpdateRule {
            rule_id: rules[1].id.0 as i32,
            label: "Phare".into(),
            path,
            plan_id: BALANCED.to_string(),
        };
        worker
            .action(update(rules[1].executable.display()))
            .unwrap();
        assert_eq!(worker.view().configuration.rules[1].alternatives.len(), 2);
        let other = std::env::current_exe().unwrap();
        worker
            .action(update(other.to_string_lossy().into_owned()))
            .unwrap();
        assert_eq!(worker.view().configuration.rules[1].alternatives, []);
        cleanup(worker);
    }

    #[test]
    fn games_are_all_saved_or_none() {
        let mut worker = demo_with_games();
        worker.action(add_games(1, &[(0, 0)])).unwrap();
        let saved = worker.view().configuration;
        let missing = UiAction::AddGames {
            list: 1,
            games: vec![
                choice(2, 0),
                game_list::GameChoice {
                    game: 4,
                    file: game_list::GameFile::Other(r"C:\Absent\jeu.exe".into()),
                },
            ],
            plan_id: HIGH_PERFORMANCE.to_string(),
        };
        for refused in [
            add_games(1, &[]),
            add_games(1, &[(2, 0), (0, 0)]),
            add_games(1, &[(2, 0), (2, 0)]),
            add_games(1, &[(2, 0), (99, 0)]),
            missing,
        ] {
            assert!(worker.action(refused).is_err());
            assert_eq!(worker.view().configuration, saved);
        }
        let path = worker.data_folder().join("config.json");
        std::fs::write(&path, b"illisible").unwrap();
        assert!(worker.action(add_games(1, &[(2, 0), (5, 0)])).is_err());
        assert_eq!(worker.view().configuration, saved);
        assert_eq!(std::fs::read(&path).unwrap(), b"illisible");
        cleanup(worker);
    }

    #[test]
    fn a_replaced_or_released_list_is_refused() {
        let mut worker = demo_with_games();
        worker.action(UiAction::RequestGames).unwrap();
        let (listing, line) = read_games(true);
        worker.games_read(listing, &line);
        let stale = Err(game_list::STALE_LIST.to_string());
        assert_eq!(worker.action(add_games(1, &[(0, 0)])), stale);
        worker.window_closed();
        assert!(worker.games.listing.is_none());
        assert_eq!(worker.action(add_games(2, &[(0, 0)])), stale);
        assert!(worker.view().configuration.rules.is_empty());
        cleanup(worker);
    }

    #[test]
    fn one_thread_reads_the_games_and_a_closed_window_keeps_none() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let (sender, events) = mpsc::channel();
        worker.sender = Some(sender);
        let read = |worker: &mut Worker| {
            let AppEvent::GamesRead(listing, line) =
                events.recv_timeout(Duration::from_secs(10)).unwrap()
            else {
                panic!()
            };
            worker.games_read(listing, &line);
            assert!(events.try_recv().is_err());
        };
        worker.action(UiAction::RequestGames).unwrap();
        worker.action(UiAction::RequestGames).unwrap();
        worker.window_closed();
        read(&mut worker);
        assert!(worker.games.listing.is_none());

        // La fenêtre rouverte pendant une lecture en reçoit la liste.
        worker.action(UiAction::RequestGames).unwrap();
        worker.window_closed();
        worker.action(UiAction::RequestGames).unwrap();
        read(&mut worker);
        assert!(worker.games.listing.is_some());
        assert_eq!(worker.games.number, 1);
        cleanup(worker);
    }

    #[test]
    fn a_file_chosen_for_a_closed_window_is_ignored() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let file = || Ok(Some(PathBuf::from(r"C:\Jeux\jeu.exe")));
        worker.window_closed();
        worker.file_chosen(0, 1, file());
        worker.file_chosen(0, 1, Err("refusé".into()));
        assert!(worker.chosen.is_empty());
        assert!(worker.error.is_none());
        worker.file_chosen(1, 1, file());
        assert_eq!(worker.chosen.len(), 1);
        cleanup(worker);
    }

    fn stored(path: &str) -> ExecutablePath {
        let path = std::path::Path::new(path);
        ExecutablePath(windows::processes::normalized_path_units(path).unwrap())
    }

    /// Deux jeux suivis, dont le premier a deux autres fichiers, automatisation activée.
    fn following_games() -> Worker {
        let mut worker = demo();
        let rule = |id, path: &str, plan, alternatives: &[&str]| AppRule {
            id: RuleId(id),
            label: format!("Jeu {id}"),
            executable: stored(path),
            plan,
            enabled: true,
            alternatives: alternatives.iter().map(|path| stored(path)).collect(),
        };
        let configuration = Configuration {
            rules: vec![
                rule(
                    1,
                    r"C:\Jeu\a.exe",
                    HIGH_PERFORMANCE,
                    &[r"C:\Jeu\b.exe", r"C:\Jeu\c.exe"],
                ),
                rule(2, r"C:\Autre\x.exe", HIGH_PERFORMANCE, &[]),
            ],
            return_plan: Some(BALANCED),
            automation_enabled: true,
            ..Default::default()
        };
        FileStore::new(worker.data_folder())
            .unwrap()
            .save_configuration(&configuration)
            .unwrap();
        worker.acquire().unwrap();
        worker
    }

    /// Une observation où ces fichiers sont ouverts et où ces noms sont illisibles, suivie de ce
    /// que fait la boucle du coordinateur.
    fn observed(worker: &mut Worker, seconds: u64, open: &[&str], unreadable: &[&str]) {
        use crate::windows::processes as p;
        let snapshot = p::ProcessSnapshot {
            verified: open
                .iter()
                .enumerate()
                .map(|(index, path)| p::ProcessInstance {
                    key: p::ProcessKey {
                        pid: index as u32 + 1,
                        creation_time: 1,
                        session_id: 1,
                    },
                    image_name: std::path::Path::new(path).file_name().unwrap().into(),
                    executable_path: path.into(),
                })
                .collect(),
            uncertain: unreadable
                .iter()
                .map(|name| p::ProcessIssue {
                    pid: 90,
                    image_name: name.into(),
                    reason: String::new(),
                })
                .collect(),
        };
        let files = worker.expected.sort(snapshot);
        let mut result = Snapshot {
            now_ms: seconds * 1_000,
            power_source: PowerSource::Ac,
            session_active: true,
            ..Default::default()
        };
        worker.record_files(&mut result, files);
        worker.command(Command::Observe(result));
        let view = worker.view();
        worker.refresh_other_files(&view);
    }

    #[test]
    fn another_file_of_a_game_is_reported_without_changing_the_plan() {
        let mut worker = following_games();
        for (seconds, open, unreadable) in [
            (100, vec![r"C:\Jeu\b.exe"], vec![]),
            (110, vec![r"C:\Jeu\b.exe"], vec![]),
            (121, vec![r"C:\Jeu\b.exe", r"C:\Jeu\c.exe"], vec!["c.exe"]),
            (140, vec![], vec!["b.exe", "a.exe"]),
            (200, vec![], vec!["a.exe"]),
        ] {
            observed(&mut worker, seconds, &open, &unreadable);
            let view = worker.view();
            assert_eq!(view.observed_plan, Some(BALANCED));
            assert_eq!((view.status, view.cycle), (Status::Idle, None));
            assert!(view.open_rules.is_empty());
        }
        let shown = worker.other_files.display().unwrap();
        assert_eq!(shown.label, "Jeu 1");
        assert_eq!((&*shown.followed, &*shown.opened), ("A.EXE", "B.EXE"));
        assert!(shown.plan_unchanged);

        observed(&mut worker, 201, &[r"C:\Autre\x.exe"], &[]);
        assert_eq!(worker.view().observed_plan, Some(HIGH_PERFORMANCE));
        assert!(!worker.other_files.display().unwrap().plan_unchanged);
        // Un autre fichier illisible ne met pas en doute le logiciel qui décide.
        for seconds in 202..=230 {
            observed(&mut worker, seconds, &[r"C:\Autre\x.exe"], &["b.exe"]);
            assert_eq!(worker.view().status, Status::Active);
        }
        cleanup(worker);
    }

    #[test]
    fn time_asleep_or_without_control_does_not_count_as_open() {
        let mut worker = following_games();
        let open = [r"C:\Jeu\b.exe"];
        observed(&mut worker, 100, &open, &[]);
        worker.power_notification(windows::power::PowerNotification::ResumeAutomatic);
        observed(&mut worker, 160, &open, &[]);
        assert_eq!(worker.other_files.display(), None);

        worker.controller = None;
        worker.data_lock = None;
        worker.acquire().unwrap();
        observed(&mut worker, 220, &open, &[]);
        assert_eq!(worker.other_files.display(), None);
        observed(&mut worker, 230, &open, &[]);
        assert!(worker.other_files.display().is_some());
        cleanup(worker);
    }

    #[test]
    fn keeping_or_replacing_the_file_answers_the_message_once() {
        let mut worker = following_games();
        let report = |worker: &mut Worker, seconds, path: &str| {
            observed(worker, seconds, &[path], &[]);
            observed(worker, seconds + 10, &[path], &[]);
            worker.other_files.display().unwrap().id
        };
        let answer = |id, answer| UiAction::AnswerOtherFile { id, answer };
        let files = |worker: &Worker| {
            let rule = worker.view().configuration.rules.remove(0);
            (rule.executable, rule.alternatives)
        };

        let first = report(&mut worker, 100, r"C:\Jeu\b.exe");
        worker.action(answer(first, OtherFileAnswer::Keep)).unwrap();
        let view = worker.view();
        worker.refresh_other_files(&view);
        assert_eq!(worker.other_files.display(), None);
        let kept = (stored(r"C:\Jeu\a.exe"), vec![stored(r"C:\Jeu\c.exe")]);
        assert_eq!(files(&worker), kept);
        observed(&mut worker, 120, &[r"C:\Jeu\b.exe"], &[]);
        observed(&mut worker, 140, &[r"C:\Jeu\b.exe"], &[]);
        assert_eq!(worker.other_files.display(), None);

        let second = report(&mut worker, 200, r"C:\Jeu\c.exe");
        // Une réponse à l'ancien message n'agit pas sur le nouveau.
        worker
            .action(answer(first, OtherFileAnswer::Replace))
            .unwrap();
        assert_eq!(files(&worker), kept);
        worker
            .action(answer(second, OtherFileAnswer::Replace))
            .unwrap();
        let view = worker.view();
        worker.refresh_other_files(&view);
        assert_eq!(worker.other_files.display(), None);
        let replaced = (stored(r"C:\Jeu\c.exe"), vec![stored(r"C:\Jeu\a.exe")]);
        assert_eq!(files(&worker), replaced);
        observed(&mut worker, 220, &[r"C:\Jeu\c.exe"], &[]);
        assert_eq!(worker.view().observed_plan, Some(HIGH_PERFORMANCE));
        cleanup(worker);
    }

    #[test]
    fn diagnostics_never_name_a_game_or_its_files() {
        let mut worker = demo_with_games();
        assert!(worker.action(add_games(1, &[(2, 0), (2, 0)])).is_err());
        worker.action(add_games(1, &[(3, 0)])).unwrap();
        std::fs::write(worker.data_folder().join("config.json"), b"illisible").unwrap();
        assert!(worker.action(add_games(1, &[(2, 0)])).is_err());
        let log = std::fs::read_to_string(worker.data_folder().join("activity.log")).unwrap();
        assert!(log.contains("\tjeux\t6 jeux lus\n"), "{log}");
        for game in game_list::demo_catalogue().games {
            assert!(!log.contains(&game.name), "{log}");
        }
        assert!(!log.to_lowercase().contains(".exe"), "{log}");
        cleanup(worker);
    }

    /// De vrais processus témoins : la même copie d'un outil Windows sous deux noms.
    #[test]
    fn real_processes_of_another_file_are_reported_with_their_name_on_disk() {
        let mut worker = demo();
        worker.acquire().unwrap();
        let directory = worker.options.data_directory.clone();
        let ping =
            PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\PING.EXE");
        let [followed, other] = ["Suivi.exe", "Suivi_dx11.exe"].map(|name| {
            let path = directory.join(name);
            std::fs::copy(&ping, &path).unwrap();
            path
        });
        let configuration = Configuration {
            rules: vec![AppRule {
                id: RuleId(1),
                label: "Témoin".into(),
                executable: stored(followed.to_str().unwrap()),
                plan: HIGH_PERFORMANCE,
                enabled: true,
                alternatives: vec![stored(other.to_str().unwrap())],
            }],
            ..Default::default()
        };
        // La lecture des processus est réelle ; les plans restent ceux de la démonstration.
        worker.options.demo = false;
        worker.owner.session_id = session::current_owner().unwrap().session_id;
        let start = |path: &PathBuf| {
            std::process::Command::new(path)
                .args(["-n", "60", "127.0.0.1"])
                .stdout(std::process::Stdio::null())
                .spawn()
                .unwrap()
        };
        let mut other_process = start(&other);
        let first = worker.snapshot(&configuration, true);
        worker.started -= Duration::from_secs(10);
        let second = worker.snapshot(&configuration, true);
        let shown = worker.other_files.display();
        let mut followed_process = start(&followed);
        let third = worker.snapshot(&configuration, true);
        let after = worker.other_files.display();
        for process in [&mut other_process, &mut followed_process] {
            let _ = process.kill();
            let _ = process.wait();
        }
        worker.options.demo = true;
        assert!(first.verified.is_empty() && second.verified.is_empty());
        let shown = shown.expect("message");
        assert_eq!(
            (&*shown.followed, &*shown.opened),
            ("Suivi.exe", "Suivi_dx11.exe")
        );
        assert_eq!(third.verified.len(), 1);
        assert_eq!(
            third.verified[0].executable,
            configuration.rules[0].executable
        );
        assert_eq!(after, None);
        cleanup(worker);
    }
}
