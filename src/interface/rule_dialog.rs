//! Les dialogues **Ajouter un logiciel** et **Modifier** (FR-002, FR-003, FR-004, FR-023) : le
//! fichier vient des **Jeux installés**, d'une des **Applications ouvertes** au chemin vérifiable
//! ou de **Parcourir…**, avec **Plan pendant l'exécution**. Entrée valide, Échap annule ; un dialogue
//! invalide dit quel champ corriger et garde la saisie. Le coordinateur vérifie le fichier
//! choisi et renvoie l'erreur s'il refuse l'enregistrement.

use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

use gpui::{
    App, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement,
    KeyBinding, ParentElement, Pixels, Rems, Render, Role, ScrollHandle, SharedString, Styled,
    Subscription, Task, Window, actions, div, prelude::*, px, rems,
};

use crate::game_list::GameSearch;
use crate::interface::first_launch;
use crate::interface::motion::{self, Entrance};
use crate::interface::palette::fold_for_search;
use crate::interface::reveal::{reveal, scrolling};
use crate::interface::rule_dialog::games::{GamesEvent, GamesTab};
use crate::interface::strings;
use crate::interface::text_input::TextInput;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{Theme, TypeStyled as _, radius, rem, size as token, text};
use crate::interface::widgets::{
    self, Button, ButtonStyle, FocusRing, Message, MessageKind, Select, SelectChanged,
    SelectOption, Tooltip,
};
use crate::interface::window::is_narrow;
use crate::presentation::{
    Badge, PlanDisplay, RuleDisplay, RunningAppDisplay, UiAction, UiDisplayModel, short_path,
};

mod games;

actions!(
    rule_dialog,
    [
        Confirm,
        Cancel,
        FocusNext,
        FocusPrevious,
        NextApp,
        PreviousApp
    ]
);

const KEY_CONTEXT: &str = "RuleDialog";
const LIST_CONTEXT: &str = "RunningApps";
const GAME_CONTEXT: &str = "InstalledGame";
const CARD_WIDTH: Rems = rem(520.);
/// **Ajouter un logiciel** garde cette taille d'un onglet à l'autre.
const ADD_WIDTH: Rems = rem(600.);
const ADD_HEIGHT: Rems = rem(572.);
const PLAN_WIDTH: Rems = rem(270.);
const PADDING: Pixels = px(22.);
/// Deux lignes et demie : la troisième, coupée, montre que la liste défile.
const LIST_MINIMUM: Rems = rem(124.);
const NAME_LENGTH: usize = 80;

pub fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        // Entrée valide depuis un champ ou la liste ; sur un bouton, elle presse ce bouton.
        KeyBinding::new("enter", Confirm, Some("RuleDialog > TextInput")),
        KeyBinding::new("enter", Confirm, Some("RuleDialog > RunningApps")),
        KeyBinding::new("enter", Confirm, Some("RuleDialog > Select")),
        KeyBinding::new("enter", Confirm, Some("RuleDialog > InstalledGame")),
        KeyBinding::new("escape", Cancel, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
        KeyBinding::new("down", NextApp, Some(LIST_CONTEXT)),
        KeyBinding::new("up", PreviousApp, Some(LIST_CONTEXT)),
    ]);
}

/// Un onglet de **Ajouter un logiciel**.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AddTab {
    #[default]
    Games,
    Applications,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleDialogMode {
    Add(AddTab),
    /// `missing` : le fichier enregistré n'est plus à son emplacement. Faux tant que
    /// [`RuleDialog::check_file`] n'a pas répondu.
    Edit {
        rule: Box<RuleDisplay>,
        missing: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleDialogEvent {
    Closed,
}

/// Un champ à corriger avant d'enregistrer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Field {
    File,
    Name,
    Plan,
}

/// Les applications qui répondent au filtre, par leur rang dans `apps`.
pub fn matching(apps: &[RunningAppDisplay], query: &str) -> Vec<usize> {
    let fold = |text: &str| text.chars().map(fold_for_search).collect::<String>();
    let query = fold(query.trim());
    apps.iter()
        .enumerate()
        .filter(|(_, app)| {
            query.is_empty()
                || fold(&app.label).contains(&query)
                || fold(&app.path).contains(&query)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Les champs à corriger : un fichier choisi, un nom, un plan qui existe dans Windows.
pub fn invalid_fields(path: &str, name: &str, plan_exists: bool) -> Vec<Field> {
    [
        (path.is_empty(), Field::File),
        (name.trim().is_empty(), Field::Name),
        (!plan_exists, Field::Plan),
    ]
    .into_iter()
    .filter_map(|(invalid, field)| invalid.then_some(field))
    .collect()
}

/// L'application suivante ou précédente qu'on peut choisir parmi `visible`.
fn step(
    apps: &[RunningAppDisplay],
    visible: &[usize],
    from: Option<usize>,
    down: bool,
) -> Option<usize> {
    let choosable: Vec<usize> = visible
        .iter()
        .copied()
        .filter(|index| apps[*index].accessible)
        .collect();
    let position = from.and_then(|from| choosable.iter().position(|index| *index == from));
    let next = match (position, down) {
        (None, true) => Some(0),
        (None, false) => choosable.len().checked_sub(1),
        (Some(position), true) => Some((position + 1).min(choosable.len() - 1)),
        (Some(position), false) => Some(position.saturating_sub(1)),
    };
    next.and_then(|position| choosable.get(position).copied())
}

type OnAction = Rc<dyn Fn(UiAction, &mut App)>;

/// Un numéro jamais repris, même par le dialogue suivant : le sélecteur de fichier peut répondre
/// après la fermeture du dialogue qui l'a ouvert.
fn new_request() -> u32 {
    static LAST: AtomicU32 = AtomicU32::new(0);
    LAST.fetch_add(1, Ordering::Relaxed) + 1
}

/// Un fichier demandé et pas encore reçu.
struct FileRequest {
    id: u32,
    /// Par **Parcourir…**, qui montre ensuite le fichier dans **Applications ouvertes**.
    browsed: bool,
}

fn search_field(name: &'static str, cx: &mut App) -> Entity<TextInput> {
    cx.new(|cx| {
        let mut input = TextInput::new(name, name, None, cx);
        input.icon = Some("search");
        input
    })
}

/// La phrase d'une liste vide.
fn note(id: &'static str, message: &'static str, theme: &Theme) -> impl IntoElement + use<> {
    div()
        .p(BASE_08)
        .type_style(text::SECONDARY)
        .text_color(theme.text_muted)
        .child(widgets::readable(id, message))
}

pub struct RuleDialog {
    focus_handle: FocusHandle,
    list_focus: FocusHandle,
    list_scroll: ScrollHandle,
    scroll: ScrollHandle,
    mode: RuleDialogMode,
    plans: Vec<PlanDisplay>,
    path: String,
    /// Le nom proposé avec le dernier fichier : une saisie de l'utilisateur n'est pas remplacée.
    suggested_name: String,
    tab: AddTab,
    games: Entity<GamesTab>,
    /// Les **Applications ouvertes**, dès que leur onglet a été montré ; vide jusqu'à la réponse.
    running: Option<Vec<RunningAppDisplay>>,
    /// Vrai entre la demande de la liste et sa réponse.
    loading: bool,
    requests: Vec<FileRequest>,
    /// Le fichier de **Parcourir…** vient de changer d'onglet : le focus passe à **Nom affiché**.
    focus_name: bool,
    chosen_app: Option<usize>,
    error: Option<String>,
    /// La recherche du fichier enregistré, abandonnée avec le dialogue ou pour un autre fichier.
    file_check: Option<Task<()>>,
    /// Après une validation refusée : chaque champ invalide dit quoi corriger.
    show_errors: bool,
    filter: Entity<TextInput>,
    name: Entity<TextInput>,
    plan: Entity<Select>,
    entrance: Entrance,
    on_action: OnAction,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<RuleDialogEvent> for RuleDialog {}

impl RuleDialog {
    /// `animate` joue l'entrée du dialogue ; ouvert au clavier, il paraît d'emblée.
    pub fn new(
        mode: RuleDialogMode,
        model: &UiDisplayModel,
        search: Entity<GameSearch>,
        animate: bool,
        on_action: impl Fn(UiAction, &mut App) + 'static,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_action: OnAction = Rc::new(on_action);
        let filter = search_field(strings::FILTER_RUNNING, cx);
        let games = cx.new(|cx| GamesTab::new(search, Rc::clone(&on_action), cx));
        let name = cx.new(|cx| {
            TextInput::new(
                strings::DISPLAY_NAME,
                strings::NAME_PLACEHOLDER,
                Some(NAME_LENGTH),
                cx,
            )
        });
        let plan = cx.new(|cx| Select::new(strings::PLAN_DURING, window, cx));
        let subscriptions = vec![
            cx.observe(&filter, |_, _, cx| cx.notify()),
            cx.observe(&name, |_, _, cx| cx.notify()),
            cx.subscribe(&plan, |_, _, _: &SelectChanged, cx| cx.notify()),
            cx.observe(&games, |_, _, cx| cx.notify()),
            cx.subscribe_in(
                &games,
                window,
                |this: &mut Self, _, event, window, cx| match event {
                    GamesEvent::Browse => this.browse(cx),
                    GamesEvent::Changed => this.error = None,
                    GamesEvent::ShowApplications => {
                        this.show_tab(AddTab::Applications, cx);
                        window.focus(&this.filter.focus_handle(cx), cx);
                    }
                },
            ),
        ];
        let path = match &mode {
            RuleDialogMode::Add(_) => String::new(),
            RuleDialogMode::Edit { rule, .. } => {
                name.update(cx, |name, cx| name.set_text(&rule.label, cx));
                rule.path.clone()
            }
        };
        let tab = match &mode {
            RuleDialogMode::Add(tab) => *tab,
            RuleDialogMode::Edit { .. } => AddTab::Applications,
        };
        let mut dialog = Self {
            focus_handle: cx.focus_handle(),
            list_focus: widgets::tab_stop(cx),
            list_scroll: ScrollHandle::new(),
            scroll: ScrollHandle::new(),
            mode,
            plans: Vec::new(),
            path,
            suggested_name: String::new(),
            tab,
            games,
            running: None,
            loading: false,
            requests: Vec::new(),
            focus_name: false,
            chosen_app: None,
            error: None,
            file_check: None,
            show_errors: false,
            filter,
            name,
            plan,
            entrance: if animate {
                Entrance::default()
            } else {
                Entrance::at_rest()
            },
            on_action,
            _subscriptions: subscriptions,
        };
        let selected = match &dialog.mode {
            RuleDialogMode::Add(_) => None,
            RuleDialogMode::Edit { rule, .. } => {
                Some(usize::try_from(rule.plan_index).unwrap_or(model.plans.len()))
            }
        };
        dialog.set_plans(model.plans.clone(), selected, cx);
        let focus = match (&dialog.mode, tab) {
            (RuleDialogMode::Add(_), AddTab::Games) => dialog.games.focus_handle(cx),
            (RuleDialogMode::Add(_), AddTab::Applications) => dialog.filter.focus_handle(cx),
            (RuleDialogMode::Edit { .. }, _) => dialog.name.focus_handle(cx),
        };
        if dialog.rule_id().is_none() {
            dialog.show_tab(tab, cx);
        }
        window.focus(&focus, cx);
        dialog
    }

    /// Montre un onglet et relit sa liste. L'autre garde sa sélection.
    pub fn show_tab(&mut self, tab: AddTab, cx: &mut Context<Self>) {
        // Une validation refusée dans un onglet ne signale rien dans l'autre.
        self.show_errors &= self.tab == tab;
        self.tab = tab;
        match tab {
            AddTab::Games => self.games.update(cx, |games, cx| games.refresh(cx)),
            AddTab::Applications => {
                self.games.update(cx, |games, cx| games.close_menu(cx));
                self.open_running(cx);
            }
        }
        cx.notify();
    }

    /// Le dialogue ajoute des jeux, pas un seul fichier.
    fn adds_games(&self) -> bool {
        self.rule_id().is_none() && self.tab == AddTab::Games
    }

    pub fn games(&self) -> &Entity<GamesTab> {
        &self.games
    }

    fn rule_id(&self) -> Option<i32> {
        match &self.mode {
            RuleDialogMode::Add(_) => None,
            RuleDialogMode::Edit { rule, .. } => Some(rule.id),
        }
    }

    pub(super) fn missing(&self) -> bool {
        matches!(self.mode, RuleDialogMode::Edit { missing: true, .. })
    }

    /// Cherche le fichier enregistré hors du thread de la fenêtre : un partage réseau éteint ne
    /// répond qu'après une vingtaine de secondes.
    pub fn check_file(&mut self, cx: &mut Context<Self>) {
        let RuleDialogMode::Edit { rule, .. } = &self.mode else {
            return;
        };
        let path = std::path::PathBuf::from(&rule.path);
        let found = cx.background_spawn(async move { path.is_file() });
        self.file_check = Some(cx.spawn(async move |this, cx| {
            let found = found.await;
            let _ = this.update(cx, |this, cx| {
                if let RuleDialogMode::Edit { missing, .. } = &mut this.mode {
                    *missing = !found;
                    cx.notify();
                }
            });
        }));
    }

    /// Les plans de Windows ; en modification, un plan disparu reste affiché à la fin, signalé.
    pub fn set_plans(
        &mut self,
        plans: Vec<PlanDisplay>,
        selected: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let mut options: Vec<SelectOption> = plans.iter().map(SelectOption::plan).collect();
        if selected == Some(plans.len()) {
            options.push(SelectOption {
                label: strings::PLAN_UNAVAILABLE.into(),
                mark: None,
            });
        }
        self.plans = plans;
        self.plan
            .update(cx, |plan, cx| plan.set_options(options, selected, cx));
    }

    /// Les plans peuvent changer pendant que le dialogue est ouvert : le choix suit son plan.
    pub fn set_model(&mut self, model: &UiDisplayModel, cx: &mut Context<Self>) {
        if model.plans == self.plans {
            return;
        }
        let selected = self.plan.read(cx).selected().map(|index| {
            self.plans
                .get(index)
                .and_then(|chosen| model.plans.iter().position(|plan| plan.id == chosen.id))
                .unwrap_or(model.plans.len())
        });
        self.set_plans(model.plans.clone(), selected, cx);
        cx.notify();
    }

    fn plan_id(&self, cx: &App) -> Option<String> {
        self.plan
            .read(cx)
            .selected()
            .and_then(|index| self.plans.get(index))
            .map(|plan| plan.id.clone())
    }

    fn plan_gone(&self, cx: &App) -> bool {
        self.plan
            .read(cx)
            .selected()
            .is_some_and(|index| index >= self.plans.len())
    }

    fn invalid(&self, cx: &App) -> Vec<Field> {
        invalid_fields(
            &self.path,
            self.name.read(cx).text(),
            self.plan_id(cx).is_some(),
        )
    }

    /// Le fichier vérifié par le coordinateur, avec le nom qu'il propose.
    pub fn set_executable(
        &mut self,
        request: u32,
        path: String,
        name: String,
        cx: &mut Context<Self>,
    ) {
        if self
            .games
            .update(cx, |games, cx| games.receive_file(request, &path, cx))
        {
            return;
        }
        // Un sélecteur resté ouvert après la fermeture d'un autre dialogue ne change pas
        // celui-ci.
        let Some(position) = self.requests.iter().position(|asked| asked.id == request) else {
            return;
        };
        if self.requests.remove(position).browsed {
            if self.adds_games() {
                self.show_tab(AddTab::Applications, cx);
                self.focus_name = true;
            }
            self.chosen_app = self.running.as_ref().and_then(|apps| {
                apps.iter()
                    .position(|app| app.accessible && app.path == path)
            });
        }
        self.show_file(path, name, cx);
    }

    /// Le fichier à suivre, avec le nom qu'il propose.
    pub fn show_file(&mut self, path: String, name: String, cx: &mut Context<Self>) {
        let typed = self.name.read(cx).text().to_owned();
        if typed.trim().is_empty() || typed == self.suggested_name {
            self.name.update(cx, |input, cx| input.set_text(&name, cx));
        }
        if let RuleDialogMode::Edit { missing, .. } = &mut self.mode {
            *missing = false;
        }
        self.file_check = None;
        self.suggested_name = name;
        self.path = path;
        self.error = None;
        cx.notify();
    }

    #[cfg(test)]
    pub fn running_filter(&self, cx: &App) -> FocusHandle {
        self.filter.focus_handle(cx)
    }

    pub fn set_running_apps(&mut self, apps: Vec<RunningAppDisplay>, cx: &mut Context<Self>) {
        self.chosen_app = apps
            .iter()
            .position(|app| app.accessible && app.path == self.path);
        self.running = Some(apps);
        self.loading = false;
        cx.notify();
    }

    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    pub fn set_error(&mut self, error: String, cx: &mut Context<Self>) {
        self.error = Some(error);
        self.loading = false;
        cx.notify();
    }

    fn open_running(&mut self, cx: &mut Context<Self>) {
        if self.running.is_none() {
            self.running = Some(Vec::new());
            self.loading = true;
        }
        (self.on_action)(
            UiAction::ChooseRunningApplication {
                editing_rule_id: self.rule_id(),
            },
            cx,
        );
        cx.notify();
    }

    fn browse(&mut self, cx: &mut Context<Self>) {
        let request = new_request();
        self.requests.push(FileRequest {
            id: request,
            browsed: true,
        });
        (self.on_action)(UiAction::BrowseForExecutable { request }, cx);
        cx.notify();
    }

    /// L'application `index` de la liste, comme cliquée.
    pub fn choose(&mut self, index: usize, cx: &mut Context<Self>) {
        if self
            .running
            .as_ref()
            .and_then(|apps| apps.get(index))
            .is_some_and(|app| app.accessible)
        {
            self.chosen_app = Some(index);
            let request = new_request();
            self.requests.push(FileRequest {
                id: request,
                browsed: false,
            });
            (self.on_action)(UiAction::SelectRunningApplication { request, index }, cx);
            cx.notify();
        }
    }

    fn step_app(&mut self, down: bool, cx: &mut Context<Self>) {
        let Some(apps) = &self.running else { return };
        let visible = matching(apps, self.filter.read(cx).text());
        if let Some(index) = step(apps, &visible, self.chosen_app, down) {
            self.choose(index, cx);
        }
    }

    /// Le plan `index` de Windows, comme choisi dans la liste.
    pub fn select_plan(&mut self, index: usize, cx: &mut Context<Self>) {
        let options = self.plan.read(cx).options().to_vec();
        self.plan
            .update(cx, |plan, cx| plan.set_options(options, Some(index), cx));
        cx.notify();
    }

    /// Entrée ou le bouton principal : enregistre, ou montre les champs à corriger.
    pub fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.adds_games() {
            self.confirm_games(window, cx);
            return;
        }
        if let Some(field) = self.invalid(cx).first() {
            self.show_errors = true;
            // Le focus va au premier champ à corriger ; le fichier se choisit dans la liste.
            let focus = match field {
                Field::File => self
                    .rule_id()
                    .is_none()
                    .then(|| self.filter.focus_handle(cx)),
                Field::Name => Some(self.name.focus_handle(cx)),
                Field::Plan => Some(self.plan.focus_handle(cx)),
            };
            if let Some(focus) = focus {
                window.focus(&focus, cx);
            }
            cx.notify();
            return;
        }
        let label = self.name.read(cx).text().trim().to_owned();
        let path = self.path.clone();
        let Some(plan_id) = self.plan_id(cx) else {
            return;
        };
        let action = match self.rule_id() {
            None => UiAction::AddRule {
                label,
                path,
                plan_id,
            },
            Some(rule_id) => UiAction::UpdateRule {
                rule_id,
                label,
                path,
                plan_id,
            },
        };
        first_launch::note_validating_input(window.last_input_was_keyboard(), cx);
        (self.on_action)(action, cx);
    }

    fn confirm_games(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (count, choices, missing) = {
            let games = self.games.read(cx);
            (
                games.count(),
                games.choices(),
                games.missing_file().is_some(),
            )
        };
        // Le pied dit déjà ce qui manque.
        if count == 0 {
            return;
        }
        if missing {
            self.games
                .update(cx, |games, cx| games.show_missing_file(window, cx));
            return;
        }
        let Some(plan_id) = self.plan_id(cx) else {
            self.show_errors = true;
            window.focus(&self.plan.focus_handle(cx), cx);
            cx.notify();
            return;
        };
        if let Some((list, games)) = choices {
            first_launch::note_validating_input(window.last_input_was_keyboard(), cx);
            (self.on_action)(
                UiAction::AddGames {
                    list,
                    games,
                    plan_id,
                },
                cx,
            );
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        cx.emit(RuleDialogEvent::Closed);
    }

    /// Tab reste dans le dialogue : le reste de la fenêtre est sous le voile.
    fn cycle_focus(&mut self, forward: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.games.update(cx, |games, cx| games.close_menu(cx));
        // Jusqu'à revenir dans le dialogue, ou au point de départ après un tour complet.
        let start = window.focused(cx);
        loop {
            if forward {
                window.focus_next(cx);
            } else {
                window.focus_prev(cx);
            }
            if self.focus_handle.contains_focused(window, cx) || window.focused(cx) == start {
                return;
            }
        }
    }

    /// La bordure d'erreur des champs à corriger, qui suit la saisie.
    fn mark_invalid_fields(&mut self, cx: &mut Context<Self>) {
        let name_invalid = self.show_errors && self.name.read(cx).text().trim().is_empty();
        let plan_error: Option<SharedString> = if self.plan_gone(cx) {
            Some(strings::PLAN_GONE.into())
        } else if self.show_errors && self.plan_id(cx).is_none() {
            Some(strings::CHOOSE_PLAN.into())
        } else {
            None
        };
        if self.name.read(cx).invalid != name_invalid {
            self.name.update(cx, |name, cx| {
                name.invalid = name_invalid;
                cx.notify();
            });
        }
        if self.plan.read(cx).error != plan_error {
            self.plan.update(cx, |plan, cx| {
                plan.error = plan_error;
                cx.notify();
            });
        }
    }

    fn header(&self, side: Pixels, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let title = match &self.mode {
            RuleDialogMode::Add(_) => strings::ADD_SOFTWARE.to_owned(),
            RuleDialogMode::Edit { rule, .. } => strings::edit_title(&rule.label),
        };
        div()
            .flex()
            .items_center()
            .justify_between()
            .flex_none()
            .gap(BASE_12)
            .px(side)
            .pt(px(17.))
            .pb(BASE_08)
            .child(
                div()
                    .type_style(text::TITLE)
                    .text_color(theme.text)
                    .truncate()
                    .child(title),
            )
            .child(
                Button::icon_only("close", "x", strings::CLOSE)
                    .backdrop(theme.surface)
                    .on_click(cx.listener(|this, _, _, cx| this.cancel(cx))),
            )
    }

    /// Les deux onglets et **Parcourir…**, au bout de la ligne ou, étroite, sous la liste.
    fn tabs(
        &self,
        narrow: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let ring = FocusRing::on(theme, None);
        let tabs = [
            (AddTab::Games, "tab-games", strings::INSTALLED_GAMES),
            (AddTab::Applications, "tab-running", strings::RUNNING_APPS),
        ];
        let count = tabs.len();
        let tabs = tabs
            .into_iter()
            .enumerate()
            .map(|(index, (tab, id, name))| {
                let selected = tab == self.tab;
                let hover = theme.text;
                let focus = widgets::own_focus(id, window, cx);
                div()
                    .debug_selector(|| id.into())
                    .id(id)
                    .role(Role::Tab)
                    .aria_label(name)
                    .aria_selected(selected)
                    .aria_position_in_set(index)
                    .children(focus.is_focused(window).then(reveal))
                    .track_focus(&focus.tab_index(0).tab_stop(true))
                    .relative()
                    .h(token::FIELD)
                    .px(BASE_02)
                    .flex()
                    .items_center()
                    .rounded(radius::SM)
                    .whitespace_nowrap()
                    .type_style(text::CONTROL)
                    .cursor_pointer()
                    .focus_visible(move |style| ring.apply_inside(style))
                    .map(|tab| {
                        if selected {
                            tab.font_weight(FontWeight::BOLD)
                                .text_color(theme.text)
                                .child(
                                    div()
                                        .absolute()
                                        .bottom(px(-1.))
                                        .left_0()
                                        .right_0()
                                        .h(px(3.))
                                        .bg(theme.text),
                                )
                        } else {
                            tab.text_color(theme.text_muted)
                                .hover(move |style| style.text_color(hover))
                        }
                    })
                    .child(name)
                    .on_click(cx.listener(move |this, _, _, cx| this.show_tab(tab, cx)))
            });
        div()
            .flex_none()
            .flex()
            .items_end()
            .justify_between()
            .border_b_1()
            .border_color(theme.border_variant)
            .child(
                div()
                    .id("sources")
                    .role(Role::TabList)
                    .aria_label(strings::SOURCES)
                    .aria_size_of_set(count)
                    .flex()
                    .flex_wrap()
                    .gap_x(BASE_20)
                    .children(tabs),
            )
            .when(!narrow, |row| row.child(self.browse_button(theme, cx)))
    }

    fn browse_button(&self, theme: &Theme, cx: &mut Context<Self>) -> Button {
        Button::new("browse", strings::BROWSE, ButtonStyle::Subtle)
            .icon("folder-open")
            .backdrop(theme.surface)
            .on_click(cx.listener(|this, _, _, cx| this.browse(cx)))
    }

    fn running_list(
        &self,
        apps: &[RunningAppDisplay],
        focused: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let visible = matching(apps, self.filter.read(cx).text());
        let ring = FocusRing::on(theme, Some(theme.background));
        let mut rows = Vec::with_capacity(visible.len());
        let count = visible.len();
        let shows_chosen = self.chosen_app.is_some_and(|app| visible.contains(&app));
        for (position, index) in visible.into_iter().enumerate() {
            let app = &apps[index];
            let chosen = self.chosen_app == Some(index);
            let detail = if app.accessible {
                short_path(&app.path)
            } else {
                strings::INACCESSIBLE.to_owned()
            };
            let (icon, color) = if app.accessible {
                ("app-window", theme.text_muted)
            } else {
                ("triangle-alert", theme.warning)
            };
            let text_color = if app.accessible {
                theme.text
            } else {
                theme.text_muted
            };
            let row = div()
                .id(("app", index))
                .role(Role::ListBoxOption)
                .aria_label(format!("{}, {detail}", app.label))
                .aria_selected(chosen)
                .aria_position_in_set(position)
                .when(chosen, |row| row.aria_active_descendant())
                .when(!app.accessible, |row| {
                    row.a11y_synthetic_children(|children| children.parent_node().set_disabled())
                })
                .flex()
                .items_center()
                .gap(BASE_08)
                .px(BASE_08)
                .py(BASE_02)
                .rounded(radius::SM)
                .when(chosen, |row| row.bg(theme.element_hover))
                .when(chosen && focused, |mut row| {
                    let style = row.style();
                    *style = ring.apply(style.clone());
                    row.child(reveal())
                })
                .child(widgets::icon(icon, color).size(token::ICON_MD))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .type_style(text::BODY)
                                .text_color(text_color)
                                .truncate()
                                .child(app.label.clone()),
                        )
                        .child(
                            div()
                                .type_style(text::SECONDARY)
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(detail),
                        ),
                )
                .when(chosen, |row| {
                    row.child(widgets::icon("check", theme.text).size(token::ICON_SM))
                });
            let row = if app.accessible {
                let path = app.path.clone();
                row.cursor_pointer()
                    .when(!chosen, |row| {
                        let hover = theme.element_hover;
                        row.hover(move |style| style.bg(hover))
                    })
                    .tooltip(Tooltip::text(path))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        window.focus(&this.list_focus, cx);
                        this.choose(index, cx);
                    }))
            } else {
                row
            };
            rows.push(row);
        }
        let empty = rows.is_empty();
        let message = if self.loading {
            strings::RUNNING_LOADING
        } else if apps.is_empty() {
            strings::NO_RUNNING
        } else {
            strings::NO_RUNNING_MATCH
        };
        // Sans ligne choisie à montrer, c'est la liste qui porte le focus.
        let reached = focused && !shows_chosen;
        let list_ring = FocusRing::on(theme, None);
        let list = scrolling("running-apps", &self.list_scroll)
            .key_context(LIST_CONTEXT)
            .track_focus(&self.list_focus)
            .role(Role::ListBox)
            .aria_label(strings::RUNNING_APPS)
            .aria_size_of_set(count)
            .flex_1()
            .min_h_0()
            .when(reached, |list| {
                list.focus_visible(move |style| list_ring.apply(style))
            })
            .rounded(radius::LG)
            .border_1()
            .border_color(theme.border_variant)
            .p(BASE_04)
            .flex()
            .flex_col()
            .gap(BASE_02)
            .on_action(cx.listener(|this, _: &NextApp, _, cx| this.step_app(true, cx)))
            .on_action(cx.listener(|this, _: &PreviousApp, _, cx| this.step_app(false, cx)))
            .children(rows)
            .when(empty, |list| {
                list.child(note("running-note", message, theme))
            });
        // Autour de la zone qui défile : dedans, la demande suivrait son contenu.
        div()
            .id("running-place")
            .flex_1()
            .min_h(LIST_MINIMUM)
            .flex()
            .flex_col()
            .child(list)
            .children(reached.then(reveal))
    }

    fn file(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let missing = self.missing();
        let editing = self.rule_id().is_some();
        div()
            .flex_none()
            .flex()
            .flex_col()
            .gap(BASE_04)
            .child(label(strings::FILE, theme))
            .when(missing, |file| {
                file.child(div().flex().child(not_found_badge(theme)))
            })
            .when(!self.path.is_empty(), |file| {
                file.child(
                    div()
                        .type_style(text::SECONDARY)
                        .text_color(theme.text)
                        .child(widgets::readable("path", self.path.clone())),
                )
                .child(
                    div()
                        .type_style(text::SECONDARY)
                        .text_color(theme.text_muted)
                        .child(widgets::readable("same-name", strings::SAME_NAME)),
                )
            })
            .when(self.show_errors && self.path.is_empty(), |file| {
                file.child(widgets::field_error(
                    "file-error",
                    strings::CHOOSE_FILE,
                    theme,
                ))
            })
            .when(editing, |file| {
                file.child(
                    div().pt(BASE_04).flex().child(
                        Button::new(
                            "choose-file",
                            if missing {
                                strings::CHOOSE_NEW_FILE
                            } else {
                                strings::BROWSE
                            },
                            ButtonStyle::Outlined,
                        )
                        .icon("folder-open")
                        .backdrop(theme.surface)
                        .on_click(cx.listener(|this, _, _, cx| this.browse(cx))),
                    ),
                )
            })
    }

    fn plan_error(&self, cx: &App) -> Option<&'static str> {
        if self.plan_gone(cx) {
            Some(strings::PLAN_GONE)
        } else if self.show_errors && self.plan_id(cx).is_none() {
            Some(strings::CHOOSE_PLAN)
        } else {
            None
        }
    }

    /// **Nom affiché** et **Plan pendant l'exécution**, côte à côte si `beside`.
    fn fields(&self, beside: bool, theme: &Theme, cx: &App) -> impl IntoElement {
        let name_error = self.show_errors && self.name.read(cx).text().trim().is_empty();
        let field = |name| {
            div()
                .flex()
                .flex_col()
                .gap(BASE_04)
                .when(beside, |field| field.flex_1().min_w_0())
                .child(label(name, theme))
        };
        div()
            .flex_none()
            .flex()
            .gap(BASE_12)
            .when(!beside, |fields| fields.flex_col())
            .child(field(strings::DISPLAY_NAME).child(self.name.clone()).when(
                name_error,
                |field| {
                    field.child(widgets::field_error(
                        "name-error",
                        strings::ENTER_NAME,
                        theme,
                    ))
                },
            ))
            .child(
                field(strings::PLAN_DURING)
                    .child(self.plan.clone())
                    .children(
                        self.plan_error(cx)
                            .map(|error| widgets::field_error("plan-error", error, theme)),
                    ),
            )
    }

    /// **Plan pendant l'exécution** des jeux cochés : le nom à gauche de la liste ou, étroite,
    /// au-dessus.
    fn games_plan(&self, narrow: bool, theme: &Theme, cx: &App) -> impl IntoElement {
        div()
            .flex_none()
            .flex()
            .when(narrow, |row| row.flex_col().gap(BASE_04))
            .when(!narrow, |row| row.items_center().justify_between())
            .child(label(strings::PLAN_DURING, theme))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(BASE_04)
                    .child(self.plan.clone())
                    .children(
                        self.plan_error(cx)
                            .map(|error| widgets::field_error("plan-error", error, theme)),
                    ),
            )
    }

    /// Le compte des jeux cochés, ou ce qui manque pour les ajouter.
    fn games_status(&self, cx: &App) -> Option<String> {
        let games = self.games.read(cx);
        if games.is_empty() {
            return None;
        }
        Some(match (games.count(), games.missing_file()) {
            (0, _) => strings::CHOOSE_GAME.into(),
            (_, Some(game)) => strings::choose_file_of(game),
            _ if self.plan_id(cx).is_none() => strings::CHOOSE_PLAN.into(),
            (count, None) => strings::games_chosen(count),
        })
    }

    fn footer(
        &self,
        side: Pixels,
        key_caps: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (primary, ready, status): (SharedString, bool, _) = if self.adds_games() {
            let games = self.games.read(cx);
            (
                strings::add_games(games.count()).into(),
                games.choices().is_some() && self.plan_id(cx).is_some(),
                self.games_status(cx),
            )
        } else {
            let primary = if self.rule_id().is_some() {
                strings::SAVE
            } else {
                strings::ADD
            };
            (primary.into(), self.invalid(cx).is_empty(), None)
        };
        let mut confirm = Button::new("confirm", primary, ButtonStyle::Primary)
            .backdrop(theme.surface)
            .disabled(!ready)
            .on_click(cx.listener(|this, _, window, cx| this.confirm(window, cx)));
        if ready {
            confirm = confirm.keys(strings::ENTER_KEYS);
        }
        let mut cancel = Button::new("cancel", strings::CANCEL, ButtonStyle::Outlined)
            .keys(strings::ESCAPE_KEYS)
            .backdrop(theme.surface)
            .on_click(cx.listener(|this, _, _, cx| this.cancel(cx)));
        if !key_caps {
            (confirm, cancel) = (confirm.quiet_keys(), cancel.quiet_keys());
        }
        div()
            .flex_none()
            .flex()
            .flex_wrap()
            .justify_end()
            .items_center()
            .gap(BASE_08)
            .px(side)
            .pt(BASE_04)
            .pb(px(18.))
            .children(status.map(|status| {
                div()
                    .id("games-status")
                    .role(Role::Status)
                    .aria_label(status.clone())
                    .a11y_synthetic_children(|children| {
                        children
                            .parent_node()
                            .set_live(gpui::accesskit::Live::Polite)
                    })
                    .flex_1()
                    .min_w(rem(110.))
                    .type_style(text::SECONDARY)
                    .text_color(theme.text_muted)
                    .child(status)
            }))
            .child(cancel)
            .child(confirm)
    }
}

fn label(text: &'static str, theme: &Theme) -> impl IntoElement {
    div()
        .type_style(text::NAME)
        .text_color(theme.text)
        .child(widgets::readable(text, text))
}

/// **Introuvable**, dans les couleurs du badge **Suspendu**.
fn not_found_badge(theme: &Theme) -> impl IntoElement {
    let colors = widgets::badge_colors(Badge::Suspended, None, theme);
    div()
        .px(BASE_06)
        .rounded(radius::SM)
        .bg(colors.background)
        .text_color(colors.text)
        .type_style(text::SECONDARY)
        .font_weight(FontWeight::MEDIUM)
        .child(strings::NOT_FOUND_BADGE)
}

impl Focusable for RuleDialog {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for RuleDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        self.mark_invalid_fields(cx);
        let time = self.entrance.time(motion::DIALOG, window, cx);
        if std::mem::take(&mut self.focus_name) {
            window.focus(&self.name.focus_handle(cx), cx);
        }
        let adding = self.rule_id().is_none();
        let narrow = is_narrow(window);
        // Étroite, **Ajouter un logiciel** prend toute la place sous la barre de titre.
        let filling = adding && narrow;
        let viewport = window.viewport_size();
        let rem_size = window.rem_size();
        let available = viewport.height - token::TITLEBAR_HEIGHT.to_pixels(rem_size);
        let widest = if adding { ADD_WIDTH } else { CARD_WIDTH };
        let (side, width) = if filling {
            (BASE_16, viewport.width)
        } else {
            (
                PADDING,
                (viewport.width - BASE_16 * 2.).min(widest.to_pixels(rem_size)),
            )
        };
        let content = width - px(2.) - side * 2.;
        let field = if narrow || !adding {
            content / rem_size
        } else if self.tab == AddTab::Games {
            PLAN_WIDTH.0
        } else {
            (content - BASE_12) / 2. / rem_size
        };
        self.plan
            .update(cx, |select, _| select.set_width(rems(field)));
        let title: SharedString = match &self.mode {
            RuleDialogMode::Add(_) => strings::ADD_SOFTWARE.into(),
            RuleDialogMode::Edit { rule, .. } => strings::edit_title(&rule.label).into(),
        };
        let mut body = scrolling("dialog-body", &self.scroll)
            .flex_1()
            .min_h_0()
            .px(side)
            .pt(BASE_04)
            .pb(BASE_12)
            .flex()
            .flex_col()
            .gap(BASE_12);
        if let Some(error) = &self.error {
            body = body.child(Message::new(
                "dialog-error",
                MessageKind::Error,
                error.clone(),
            ));
        }
        if let RuleDialogMode::Edit {
            rule,
            missing: true,
        } = &self.mode
        {
            body = body.child(
                Message::new(
                    "file-missing",
                    MessageKind::Warning,
                    strings::file_moved(&rule.label),
                )
                .title(strings::FILE_NOT_FOUND),
            );
        }
        if adding {
            body = body.child(self.tabs(narrow, &theme, window, cx));
        }
        let browse = |this: &Self, cx: &mut Context<Self>| {
            // Le libellé s'aligne sur les champs, pas le bord du bouton.
            narrow.then(|| {
                div()
                    .flex_none()
                    .flex()
                    .ml(px(-13.))
                    .child(this.browse_button(&theme, cx))
            })
        };
        if self.adds_games() {
            body = body.child(self.games.clone());
            if !self.games.read(cx).nothing_found(cx) {
                body = body
                    .children(browse(self, cx))
                    .child(self.games_plan(narrow, &theme, cx));
            }
        } else {
            if adding {
                let list_focused = self.list_focus.is_focused(window);
                let apps = self.running.as_deref().unwrap_or_default();
                body = body
                    .child(div().flex_none().child(self.filter.clone()))
                    .child(self.running_list(apps, list_focused, &theme, cx))
                    .children(browse(self, cx));
            }
            if !adding || !self.path.is_empty() || self.show_errors {
                body = body.child(self.file(&theme, cx));
            }
            body = body.child(self.fields(adding && !narrow, &theme, cx));
        }
        let card = div()
            .debug_selector(|| "rule-dialog".into())
            .id("rule-dialog")
            .role(Role::Dialog)
            .aria_label(title)
            .w(width)
            .map(|card| {
                let limit = available - BASE_16 * 2.;
                if filling {
                    card.h(available)
                } else if adding {
                    card.h(limit.min(ADD_HEIGHT.to_pixels(rem_size)))
                } else {
                    card.max_h(limit)
                }
            })
            .flex()
            .flex_col()
            .when(!filling, |card| {
                card.rounded(radius::XL).shadow(theme.shadow_modal())
            })
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .child(self.header(side, &theme, cx))
            .child(body)
            .child(self.footer(side, !filling, &theme, cx));
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|this, _: &Confirm, window, cx| {
                if this.plan.read(cx).is_open() || this.games.read(cx).menu_is_open() {
                    cx.propagate();
                } else {
                    this.confirm(window, cx)
                }
            }))
            .on_action(cx.listener(|this, _: &Cancel, _, cx| this.cancel(cx)))
            .on_action(
                cx.listener(|this, _: &FocusNext, window, cx| this.cycle_focus(true, window, cx)),
            )
            .on_action(cx.listener(|this, _: &FocusPrevious, window, cx| {
                this.cycle_focus(false, window, cx)
            }))
            // Le voile laisse la barre de titre, qui garde ses boutons de fenêtre.
            .absolute()
            .top(token::TITLEBAR_HEIGHT)
            .bottom_0()
            .left_0()
            .right_0()
            .occlude()
            .flex()
            .items_center()
            .justify_center()
            .font_family(crate::interface::theme::FONT_FAMILY)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .bg(theme.scrim)
                    .opacity(motion::ease_out()(time)),
            )
            .child(motion::slide_over(time, px(6.)).apply(card))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(label: &str, path: &str, accessible: bool) -> RunningAppDisplay {
        RunningAppDisplay {
            label: label.into(),
            path: path.into(),
            accessible,
        }
    }

    fn apps() -> Vec<RunningAppDisplay> {
        vec![
            app("bf6.exe", r"C:\Jeux\EA\Battlefield 6\bf6.exe", true),
            app(
                "EADesktop.exe",
                r"C:\Program Files\Electronic Arts\EADesktop.exe",
                true,
            ),
            app("AntiCheat.exe", "", false),
        ]
    }

    #[test]
    fn the_filter_matches_the_name_or_the_folder() {
        assert_eq!(matching(&apps(), ""), vec![0, 1, 2]);
        assert_eq!(matching(&apps(), "battle"), vec![0]);
        assert_eq!(matching(&apps(), " ELECTRONIC "), vec![1]);
        assert_eq!(matching(&apps(), "cheat"), vec![2]);
        assert!(matching(&apps(), "blender").is_empty());
    }

    #[test]
    fn the_arrows_skip_inaccessible_processes() {
        let apps = apps();
        let all = matching(&apps, "");
        assert_eq!(step(&apps, &all, None, true), Some(0));
        assert_eq!(step(&apps, &all, Some(0), true), Some(1));
        assert_eq!(step(&apps, &all, Some(1), true), Some(1));
        assert_eq!(step(&apps, &all, Some(1), false), Some(0));
        assert_eq!(step(&apps, &all, None, false), Some(1));
        assert_eq!(step(&apps, &matching(&apps, "cheat"), None, true), None);
    }

    #[test]
    fn an_invalid_dialog_names_each_field_to_fix() {
        assert_eq!(
            invalid_fields("", " ", false),
            vec![Field::File, Field::Name, Field::Plan]
        );
        assert_eq!(invalid_fields(r"C:\a.exe", "A", false), vec![Field::Plan]);
        assert!(invalid_fields(r"C:\a.exe", "A", true).is_empty());
    }
}
