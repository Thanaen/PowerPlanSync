//! L'onglet **Jeux installés** : cocher des jeux et choisir le fichier de ceux dont le lanceur ne
//! le dit pas (FR-003, FR-028). Rien n'est coché ni choisi d'avance.

use gpui::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, IntoElement, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Point, Rems, Render, Role, ScrollHandle,
    StatefulInteractiveElement as _, StyleRefinement, Styled, Subscription, Toggled, Window,
    anchored, deferred, div, prelude::*, px,
};

use super::{GAME_CONTEXT, LIST_MINIMUM, OnAction, new_request, note, search_field};
use crate::game_list::{GameChoice, GameDisplay, GameFile, GameSearch};
use crate::interface::palette::fold_for_search;
use crate::interface::route;
use crate::interface::strings;
use crate::interface::text_input::TextInput;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{Theme, TypeStyled as _, radius, rem, size as token, text};
use crate::interface::widgets::{
    self, Button, ButtonStyle, Choice, FocusRing, SELECT_CONTEXT, SelectActivate, SelectConfirm,
    SelectDismiss, SelectNext, SelectPrevious, Tooltip,
};
use crate::interface::window::is_narrow;
use crate::presentation::{UiAction, short_path};

const CHECK_BOX: Rems = rem(20.);
const FILE_BUTTON: Rems = rem(30.);
const FILE_BUTTON_MAX: Rems = rem(200.);
const FILE_MENU: Rems = rem(330.);

/// Ce que l'onglet demande au dialogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamesEvent {
    Browse,
    ShowApplications,
    /// Un choix a changé : l'erreur du précédent ne vaut plus.
    Changed,
}

struct Row {
    game: GameDisplay,
    checked: bool,
    file: Option<GameFile>,
    /// Les demandes de **Autre fichier…** sans réponse. Le suivi refuse la seconde tant que le
    /// sélecteur de la première est ouvert, sans dire laquelle : toutes restent valables.
    asked: Vec<u32>,
    check_focus: FocusHandle,
    file_focus: FocusHandle,
}

impl Row {
    fn new(game: GameDisplay, cx: &App) -> Self {
        Self {
            file: game.proposed.map(GameFile::Candidate),
            game,
            checked: false,
            asked: Vec::new(),
            check_focus: widgets::tab_stop(cx),
            file_focus: widgets::tab_stop(cx),
        }
    }

    /// Le choix fait dans la liste précédente, s'il existe encore dans celle-ci.
    fn keep(&mut self, before: &Row) {
        self.checked = before.checked && self.game.followed.is_none();
        self.asked = before.asked.clone();
        self.check_focus = before.check_focus.clone();
        self.file_focus = before.file_focus.clone();
        let kept = match &before.file {
            Some(GameFile::Candidate(index)) => before
                .game
                .files
                .get(*index as usize)
                .and_then(|path| self.game.files.iter().position(|file| file == path))
                .map(|index| GameFile::Candidate(index as u32)),
            other => other.clone(),
        };
        if kept.is_some() {
            self.file = kept;
        }
    }

    fn chosen(&self) -> bool {
        self.checked && self.game.followed.is_none()
    }

    fn path(&self) -> Option<&str> {
        match (&self.file, self.game.followed) {
            (_, Some(index)) => self.game.files.get(index as usize).map(String::as_str),
            (Some(GameFile::Candidate(index)), _) => {
                self.game.files.get(*index as usize).map(String::as_str)
            }
            (Some(GameFile::Other(path)), _) => Some(path),
            (None, _) => None,
        }
    }

    fn detail(&self) -> String {
        let file = match self.path() {
            Some(path) => short_path(path),
            None => strings::possible_files(self.game.files.len()),
        };
        format!("{} · {file}", self.game.launcher.name())
    }

    /// Un fichier proposé seul n'a pas besoin d'un bouton.
    fn picks_file(&self) -> bool {
        self.game.followed.is_none()
            && (self.game.files.len() != 1 || !matches!(self.file, Some(GameFile::Candidate(_))))
    }

    fn selected_option(&self) -> Option<usize> {
        match self.file {
            Some(GameFile::Candidate(index)) => Some(index as usize),
            _ => None,
        }
    }
}

struct FileMenu {
    row: usize,
    /// Les fichiers du jeu, puis **Autre fichier…**.
    choice: Choice,
}

pub struct GamesTab {
    search: Entity<GameSearch>,
    number: Option<u32>,
    rows: Vec<Row>,
    pub filter: Entity<TextInput>,
    menu: Option<FileMenu>,
    /// Voir [`widgets::Select`] : le clic qui ferme la liste ne la rouvre pas.
    dismissed_at: Option<Point<Pixels>>,
    scroll: ScrollHandle,
    /// La ligne qui avait le focus : la liste défile jusqu'à la suivante.
    focused: Option<usize>,
    on_action: OnAction,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<GamesEvent> for GamesTab {}

impl GamesTab {
    pub fn new(search: Entity<GameSearch>, on_action: OnAction, cx: &mut Context<Self>) -> Self {
        let filter = search_field(strings::FILTER_GAMES, cx);
        let subscriptions = vec![
            cx.observe(&filter, |this: &mut Self, _, cx| {
                this.menu = None;
                cx.notify()
            }),
            cx.observe(&search, |this: &mut Self, _, cx| this.sync(cx)),
        ];
        let mut this = Self {
            search,
            number: None,
            rows: Vec::new(),
            filter,
            menu: None,
            dismissed_at: None,
            scroll: ScrollHandle::new(),
            focused: None,
            on_action,
            _subscriptions: subscriptions,
        };
        this.sync(cx);
        this
    }

    /// Relit les lanceurs ; la liste précédente reste affichée jusqu'à la suivante.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.search.read(cx).searching {
            return;
        }
        let action = self.search.update(cx, |search, cx| {
            cx.notify();
            search.ask()
        });
        (self.on_action)(action, cx);
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let Some(list) = self.search.read(cx).list.clone() else {
            cx.notify();
            return;
        };
        let unchanged = self.number == Some(list.number)
            && self.rows.iter().map(|row| &row.game).eq(&list.games);
        if !unchanged {
            let mut before = std::mem::take(&mut self.rows);
            self.rows = list
                .games
                .into_iter()
                .map(|game| {
                    let mut row = Row::new(game, cx);
                    let same = before.iter().position(|old| {
                        old.game.launcher == row.game.launcher && old.game.name == row.game.name
                    });
                    if let Some(same) = same {
                        row.keep(&before.remove(same));
                    }
                    row
                })
                .collect();
            self.number = Some(list.number);
            self.menu = None;
        }
        cx.notify();
    }

    /// La recherche est finie et n'a rien donné.
    pub fn nothing_found(&self, cx: &App) -> bool {
        self.rows.is_empty() && !self.search.read(cx).searching && self.number.is_some()
    }

    /// Aucune ligne : la recherche est en cours, ou n'a rien donné.
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub fn count(&self) -> usize {
        self.rows.iter().filter(|row| row.chosen()).count()
    }

    fn without_file(&self) -> Option<usize> {
        self.rows
            .iter()
            .position(|row| row.chosen() && row.file.is_none())
    }

    /// Le jeu coché qui attend encore son fichier.
    pub fn missing_file(&self) -> Option<&str> {
        self.without_file()
            .map(|index| self.rows[index].game.name.as_str())
    }

    /// Les jeux cochés, dans l'ordre de la liste, avec le numéro de celle-ci.
    pub fn choices(&self) -> Option<(u32, Vec<GameChoice>)> {
        let games = self
            .rows
            .iter()
            .filter(|row| row.chosen())
            .map(|row| {
                Some(GameChoice {
                    game: row.game.id,
                    file: row.file.clone()?,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        (!games.is_empty()).then_some((self.number?, games))
    }

    /// Entrée quand un jeu coché n'a pas de fichier : va à son bouton, puis ouvre sa liste.
    pub fn show_missing_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(index) = self.without_file() else {
            return;
        };
        if !self.visible(cx).contains(&index) {
            self.filter.update(cx, |filter, cx| filter.set_text("", cx));
        }
        let focus = self.rows[index].file_focus.clone();
        if focus.is_focused(window) {
            self.open_menu(index);
        } else {
            window.focus(&focus, cx);
        }
        cx.notify();
    }

    /// Le fichier choisi par **Autre fichier…**. Rend faux s'il répond à une autre demande.
    pub fn receive_file(&mut self, request: u32, path: &str, cx: &mut Context<Self>) -> bool {
        let Some(row) = self
            .rows
            .iter_mut()
            .find(|row| row.asked.contains(&request))
        else {
            return false;
        };
        row.asked.clear();
        row.file = Some(GameFile::Other(path.into()));
        cx.emit(GamesEvent::Changed);
        cx.notify();
        true
    }

    pub fn menu_is_open(&self) -> bool {
        self.menu.is_some()
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        if self.menu.take().is_some() {
            cx.notify();
        }
    }

    /// Coche ou décoche le jeu `index` de la liste.
    pub fn toggle(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(row) = self.rows.get_mut(index)
            && row.game.followed.is_none()
        {
            row.checked = !row.checked;
            cx.emit(GamesEvent::Changed);
            cx.notify();
        }
    }

    /// Ouvre la liste des fichiers du jeu `index`.
    pub fn open_menu(&mut self, index: usize) {
        if let Some(row) = self.rows.get(index) {
            let mut choice = Choice::new(row.game.files.len() + 1, row.selected_option());
            choice.toggle();
            self.menu = Some(FileMenu { row: index, choice });
        }
    }

    /// Le fichier `option` du jeu `index`, ou **Autre fichier…** après le dernier.
    pub fn choose_file(&mut self, index: usize, option: usize, cx: &mut Context<Self>) {
        self.menu = None;
        let Some(row) = self.rows.get_mut(index) else {
            return;
        };
        if option < row.game.files.len() {
            row.file = Some(GameFile::Candidate(option as u32));
            cx.emit(GamesEvent::Changed);
        } else {
            let request = new_request();
            row.asked.push(request);
            (self.on_action)(UiAction::BrowseForExecutable { request }, cx);
        }
        cx.notify();
    }

    fn visible(&self, cx: &App) -> Vec<usize> {
        let fold = |text: &str| text.chars().map(fold_for_search).collect::<String>();
        let query = fold(self.filter.read(cx).text().trim());
        self.rows
            .iter()
            .enumerate()
            .filter(|(_, row)| fold(&row.game.name).contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    fn step_menu(&mut self, index: usize, down: bool, cx: &mut Context<Self>) {
        match &mut self.menu {
            Some(menu) if menu.row == index => menu.choice.step(down),
            _ => self.open_menu(index),
        }
        cx.notify();
    }

    /// Espace, ou Entrée quand la liste est ouverte.
    fn press_menu(&mut self, index: usize, cx: &mut Context<Self>) {
        match &self.menu {
            Some(menu) if menu.row == index => {
                self.choose_file(index, menu.choice.highlighted(), cx)
            }
            _ => {
                self.open_menu(index);
                cx.notify();
            }
        }
    }

    fn check_box(
        &self,
        index: usize,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row = &self.rows[index];
        let followed = row.game.followed.is_some();
        let checked = row.checked || followed;
        let backdrop = if row.chosen() {
            theme.element_hover
        } else {
            theme.surface
        };
        let focused = row.check_focus.is_focused(window) && window.last_input_was_keyboard();
        let ring = FocusRing::on(theme, Some(backdrop));
        let square = div()
            .size(CHECK_BOX)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(radius::SM)
            .map(|square| {
                if checked {
                    let fill = if followed {
                        theme.border
                    } else {
                        theme.control
                    };
                    square
                        .bg(fill)
                        .child(widgets::icon("check", theme.on_control).size(token::ICON_SM))
                } else {
                    square.border_2().border_color(theme.border)
                }
            })
            .when(focused, |mut square| {
                let style: &mut StyleRefinement = square.style();
                *style = ring.apply(style.clone());
                square
            });
        let detail = row.detail();
        let description = if followed {
            format!("{detail}, {}", strings::ALREADY_LISTED)
        } else {
            detail.clone()
        };
        let path = row.path().map(str::to_owned);
        let game = div()
            .debug_selector(|| format!("game-{index}"))
            .id(("game", index))
            .role(Role::CheckBox)
            .aria_label(row.game.name.clone())
            .aria_description(description)
            .aria_toggled(if checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(BASE_12)
            .child(square)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .type_style(text::BODY)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(if followed {
                                theme.text_muted
                            } else {
                                theme.text
                            })
                            .truncate()
                            .child(row.game.name.clone()),
                    )
                    .child(
                        div()
                            .type_style(text::CAPTION)
                            .text_color(theme.text_muted)
                            .truncate()
                            .child(detail),
                    ),
            )
            .when_some(path, |game, path| game.tooltip(Tooltip::text(path)));
        if followed {
            return game.a11y_synthetic_children(|children| children.parent_node().set_disabled());
        }
        game.key_context(GAME_CONTEXT)
            .track_focus(&row.check_focus)
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.toggle(index, cx)))
    }

    fn file_button(
        &self,
        index: usize,
        narrow: bool,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row = &self.rows[index];
        let open = self.menu.as_ref().filter(|menu| menu.row == index);
        let label = row
            .path()
            .and_then(|path| path.rsplit('\\').next())
            .unwrap_or(strings::CHOOSE_GAME_FILE)
            .to_owned();
        let announced = match open.map(|menu| menu.choice.highlighted()) {
            Some(option) if option < row.game.files.len() => row
                .game
                .file_name(option as u32)
                .unwrap_or_default()
                .to_owned(),
            Some(_) => strings::OTHER_FILE.to_owned(),
            None => label.clone(),
        };
        let backdrop = if row.chosen() {
            theme.element_hover
        } else {
            theme.surface
        };
        let ring = FocusRing::on(theme, Some(backdrop));
        let hover = theme.element_hover;
        let button =
            div()
                .debug_selector(|| format!("game-file-{index}"))
                .id(("game-file", index))
                .role(Role::ComboBox)
                .aria_label(strings::game_file(&row.game.name))
                .aria_value(announced)
                .aria_expanded(open.is_some())
                .key_context(SELECT_CONTEXT)
                .track_focus(&row.file_focus)
                .h(FILE_BUTTON)
                .max_w(FILE_BUTTON_MAX)
                .px(px(11.))
                .flex()
                .items_center()
                .gap(px(9.))
                .rounded(radius::MD)
                .border_1()
                .border_color(theme.border)
                .bg(theme.surface)
                .type_style(text::CONTROL)
                .text_color(theme.text)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .focus_visible(move |style| ring.apply(style))
                .child(div().min_w_0().truncate().child(label))
                .child(widgets::icon("chevron-down", theme.text))
                .on_action(cx.listener(move |this, _: &SelectPrevious, _, cx| {
                    this.step_menu(index, false, cx)
                }))
                .on_action(
                    cx.listener(move |this, _: &SelectNext, _, cx| this.step_menu(index, true, cx)),
                )
                .on_action(cx.listener(move |this, _: &SelectConfirm, _, cx| {
                    if this.menu_is_open() {
                        this.press_menu(index, cx)
                    } else {
                        cx.propagate()
                    }
                }))
                .on_action(
                    cx.listener(move |this, _: &SelectActivate, _, cx| this.press_menu(index, cx)),
                )
                .on_action(cx.listener(|this, _: &SelectDismiss, _, cx| {
                    if this.menu_is_open() {
                        this.close_menu(cx)
                    } else {
                        cx.propagate()
                    }
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, event: &MouseDownEvent, _, _| {
                        if this.dismissed_at != Some(event.position) {
                            this.dismissed_at = None;
                        }
                    }),
                )
                .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    window.focus(&this.rows[index].file_focus, cx);
                    let dismissed_at = this.dismissed_at.take();
                    if let ClickEvent::Mouse(click) = event
                        && dismissed_at == Some(click.down.position)
                    {
                        return;
                    }
                    this.open_menu(index);
                    cx.notify();
                }));
        let menu = open.map(|menu| self.file_menu(menu, theme, window, cx));
        div()
            .flex_none()
            .max_w_full()
            .flex()
            .flex_col()
            .child(button)
            // Hors du flux, la liste suit l'alignement de sa rangée : à droite sous le bouton.
            .children(menu.map(|menu| {
                div()
                    .flex()
                    .when(!narrow, |place| place.justify_end())
                    .child(menu)
            }))
    }

    fn file_menu(
        &self,
        menu: &FileMenu,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row_index = menu.row;
        let game = &self.rows[row_index].game;
        let highlighted = menu.choice.highlighted();
        let selected = menu.choice.selected();
        // Voir `Select` : en contraste élevé, l'option survolée prend la paire Highlight.
        let (highlight, name_color, folder_color) = if theme.high_contrast {
            (
                theme.element_active,
                theme.text_on_active,
                theme.text_muted_on_active,
            )
        } else {
            (theme.element_hover, theme.text, theme.text_muted)
        };
        let hover = theme.element_hover;
        let option = |index: usize| {
            div()
                .debug_selector(|| format!("file-option-{index}"))
                .id(("file-option", index))
                .role(Role::ListBoxOption)
                .aria_selected(selected == Some(index))
                .aria_position_in_set(index)
                .px(BASE_12)
                .rounded(radius::SM)
                .cursor_pointer()
                .when(index == highlighted, |option| option.bg(highlight))
                .when(index != highlighted, |option| {
                    option.hover(move |style| style.bg(hover))
                })
                .on_click(cx.listener(move |this, _, _, cx| this.choose_file(row_index, index, cx)))
        };
        let colors = |index: usize| {
            if index == highlighted {
                (name_color, folder_color)
            } else {
                (theme.text, theme.text_muted)
            }
        };
        let files = game.files.iter().enumerate().map(|(index, path)| {
            let (folder, name) = path.rsplit_once('\\').unwrap_or(("", path));
            let (name_color, folder_color) = colors(index);
            let folder = short_path(folder);
            option(index)
                .aria_label(format!("{name}, {folder}"))
                .py(BASE_04)
                .child(
                    div()
                        .type_style(text::BODY)
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(name_color)
                        .truncate()
                        .child(name.to_owned()),
                )
                .child(
                    div()
                        .type_style(text::CAPTION)
                        .text_color(folder_color)
                        .truncate()
                        .child(folder),
                )
        });
        let separator = || div().h(px(1.)).flex_none().bg(theme.border_variant);
        let other = game.files.len();
        let (other_color, _) = colors(other);
        let viewport = window.viewport_size();
        let list = div()
            .id("file-options")
            .role(Role::ListBox)
            .aria_label(strings::game_file(&game.name))
            .aria_size_of_set(other + 1)
            .when(other > 0, |list| list.aria_description(strings::FILE_HELP))
            .occlude()
            .mt(BASE_04)
            .w(FILE_MENU)
            .max_w(viewport.width - BASE_08 * 2.)
            .max_h(viewport.height - BASE_08 * 2.)
            .overflow_y_scroll()
            .p(BASE_04)
            .flex()
            .flex_col()
            .gap(BASE_02)
            .rounded(radius::MD)
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .shadow(theme.shadow_elevated())
            .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                this.dismissed_at = (event.button == MouseButton::Left).then_some(event.position);
                this.close_menu(cx)
            }))
            .children(files)
            .when(other > 0, |list| list.child(separator()))
            .child(
                option(other)
                    .aria_label(strings::OTHER_FILE)
                    .h(token::BUTTON)
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(BASE_08)
                    .type_style(text::CONTROL)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(other_color)
                    .child(widgets::icon("folder-open", other_color))
                    .child(strings::OTHER_FILE),
            )
            .when(other > 0, |list| {
                list.child(separator()).child(
                    div()
                        .px(BASE_12)
                        .py(BASE_08)
                        .type_style(text::CAPTION)
                        .text_color(theme.text_muted)
                        .child(strings::FILE_HELP),
                )
            });
        deferred(anchored().snap_to_window_with_margin(BASE_08).child(list)).with_priority(1)
    }

    fn row(
        &self,
        index: usize,
        position: usize,
        narrow: bool,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let row = &self.rows[index];
        let button = row
            .picks_file()
            .then(|| self.file_button(index, narrow, theme, window, cx));
        div()
            .id(("game-row", index))
            .role(Role::ListItem)
            .aria_label(row.game.name.clone())
            .aria_position_in_set(position)
            .flex_none()
            .px(px(10.))
            .py(BASE_04)
            .flex()
            .gap(BASE_12)
            .when(narrow, |line| line.gap(BASE_06).flex_wrap())
            .when(!narrow, |line| line.items_center())
            .rounded(radius::SM)
            .when(row.chosen(), |line| line.bg(theme.element_hover))
            .child(self.check_box(index, theme, window, cx))
            .when(row.game.followed.is_some(), |line| {
                line.child(
                    div()
                        .flex_none()
                        .self_center()
                        .type_style(text::CAPTION)
                        .text_color(theme.text_muted)
                        .child(strings::ALREADY_LISTED),
                )
            })
            .children(button.map(|button| {
                // Étroite, le bouton passe sous le nom, aligné sur lui.
                div()
                    .when(narrow, |place| place.w_full().pl(CHECK_BOX).ml(BASE_12))
                    .flex()
                    .child(button)
            }))
    }

    fn nothing(&self, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        div()
            .flex_1()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(BASE_08)
            .py(BASE_16)
            .child(route::emblem(theme))
            .child(
                div()
                    .pt(BASE_12)
                    .type_style(text::SECTION)
                    .text_color(theme.text)
                    .child(widgets::readable("no-game", strings::NO_GAME)),
            )
            .child(
                div()
                    .max_w(rem(450.))
                    .type_style(text::SECONDARY)
                    .text_color(theme.text_muted)
                    .text_center()
                    .child(widgets::readable("no-game-text", strings::NO_GAME_TEXT)),
            )
            .child(
                div()
                    .pt(BASE_08)
                    .flex()
                    .flex_wrap()
                    .justify_center()
                    .gap(BASE_08)
                    .child(
                        Button::new("no-game-browse", strings::BROWSE, ButtonStyle::Outlined)
                            .icon("folder-open")
                            .backdrop(theme.surface)
                            .on_click(cx.listener(|_, _, _, cx| cx.emit(GamesEvent::Browse))),
                    )
                    .child(
                        Button::new("show-running", strings::SHOW_RUNNING, ButtonStyle::Outlined)
                            .icon("app-window")
                            .backdrop(theme.surface)
                            .on_click(
                                cx.listener(|_, _, _, cx| cx.emit(GamesEvent::ShowApplications)),
                            ),
                    ),
            )
    }
}

impl Render for GamesTab {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let narrow = is_narrow(window);
        // Sans minimum, le contenu de la liste pousserait le plan hors du dialogue.
        let place = div()
            .flex_1()
            .min_h(rem(172.))
            .flex()
            .flex_col()
            .gap(BASE_12);
        if self.nothing_found(cx) {
            return place.child(self.nothing(&theme, cx));
        }
        let visible = self.visible(cx);
        let focused = visible.iter().position(|index| {
            let row = &self.rows[*index];
            row.check_focus.is_focused(window) || row.file_focus.is_focused(window)
        });
        if focused != self.focused {
            self.focused = focused;
            if let Some(position) = focused {
                self.scroll.scroll_to_item(position);
            }
        }
        let empty = visible.is_empty().then(|| {
            let message = if self.rows.is_empty() {
                strings::GAMES_LOADING
            } else {
                strings::NO_GAME_MATCH
            };
            note("games-note", message, &theme)
        });
        let count = visible.len();
        let rows: Vec<_> = visible
            .into_iter()
            .enumerate()
            .map(|(position, index)| self.row(index, position, narrow, &theme, window, cx))
            .collect();
        place.child(self.filter.clone()).child(
            div()
                .id("games")
                .role(Role::List)
                .aria_label(strings::INSTALLED_GAMES)
                .aria_size_of_set(count)
                .flex_1()
                .min_h(LIST_MINIMUM)
                .rounded(radius::LG)
                .border_1()
                .border_color(theme.border_variant)
                .overflow_y_scroll()
                .track_scroll(&self.scroll)
                .p(BASE_04)
                .flex()
                .flex_col()
                .gap(BASE_02)
                .children(rows)
                .children(empty),
        )
    }
}

impl gpui::Focusable for GamesTab {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.filter.focus_handle(cx)
    }
}
