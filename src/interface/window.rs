//! La fenêtre principale : barre de titre dessinée avec les onglets **Logiciels**, **Réglages**,
//! **Aide et limites** et **Commandes**, page qui défile et barre d'état terminée par **Quitter**.
//! Créée à la demande, détruite à sa fermeture : l'application reste dans la zone de notification.
//! Sous [`NARROW_WIDTH`], les onglets passent sous la barre de titre.

use gpui::{
    AnyView, App, AppContext as _, Bounds, Context, Entity, EventEmitter, FocusHandle, Focusable,
    FontWeight, Global, Hsla, KeyBinding, Pixels, Rems, Role, ScrollHandle, SharedString, Size,
    Subscription, Window, WindowBounds, WindowControlArea, WindowHandle, WindowOptions, actions,
    div, prelude::*, px, size,
};

use crate::domain::PowerSource;
use crate::interface::palette::{self, Command, PaletteEvent, PaletteView, Situation};
use crate::interface::reveal::scrolling;
use crate::interface::strings;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{
    TextScale, Theme, TypeStyled as _, radius, rem, size as token, text,
};
use crate::interface::widgets::{self, Button, ButtonStyle, FocusRing, readable};
use crate::presentation::{Automation, Notice, UiDisplayModel};

actions!(
    main_window,
    [
        OpenCommands,
        AddSoftware,
        TogglePause,
        UndoDelete,
        ShowSettings,
        ShowHelp,
        Quit,
        FocusNext,
        FocusPrevious
    ]
);

const KEY_CONTEXT: &str = "MainWindow";

pub const OPENING_SIZE: Size<Pixels> = size(px(960.), px(660.));
pub const MINIMUM_SIZE: Size<Pixels> = size(px(360.), px(420.));
/// En dessous, la fenêtre est étroite : les onglets ont leur ligne, **Commandes** n'a plus que son
/// icône et les pages s'empilent.
pub const NARROW_WIDTH: Rems = rem(840.);
/// Les glyphes des boutons de fenêtre, plus fins que les icônes, comme ceux de Windows.
const CONTROL_GLYPH: Pixels = px(10.);

pub fn bind_keys(cx: &mut App) {
    let context = Some(KEY_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("ctrl-shift-p", OpenCommands, context),
        KeyBinding::new("ctrl-n", AddSoftware, context),
        KeyBinding::new("ctrl-alt-p", TogglePause, context),
        KeyBinding::new("ctrl-z", UndoDelete, context),
        KeyBinding::new("ctrl-,", ShowSettings, context),
        KeyBinding::new("f1", ShowHelp, context),
        KeyBinding::new("ctrl-q", Quit, context),
        KeyBinding::new("tab", FocusNext, context),
        KeyBinding::new("shift-tab", FocusPrevious, context),
    ]);
}

/// Les pages, dans l'ordre des onglets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Page {
    #[default]
    Software,
    Settings,
    Help,
}

impl Page {
    pub const ALL: [Page; 3] = [Page::Software, Page::Settings, Page::Help];

    pub fn label(self) -> &'static str {
        match self {
            Page::Software => strings::PAGE_SOFTWARE,
            Page::Settings => strings::PAGE_SETTINGS,
            Page::Help => strings::PAGE_HELP,
        }
    }

    pub fn keys(self) -> &'static [&'static str] {
        match self {
            Page::Software => &[],
            Page::Settings => &strings::SETTINGS_KEYS,
            Page::Help => &strings::HELP_KEYS,
        }
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Ce que la fenêtre demande à l'application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellEvent {
    /// **Quitter**, qui tente la restauration protégée avant l'arrêt.
    Quit,
    /// Ctrl+N : le dialogue **Ajouter un logiciel**, sans animation.
    AddSoftware,
    /// Ctrl+Alt+P : **Mettre en pause** ou **Reprendre**, comme le bouton de la page.
    TogglePause,
    /// Ctrl+Z : **Annuler** le dernier retrait, comme le bouton du message.
    UndoDelete,
}

pub fn is_narrow(window: &Window) -> bool {
    narrow_at(window.viewport_size().width, window.rem_size())
}

fn narrow_at(width: Pixels, rem_size: Pixels) -> bool {
    width < NARROW_WIDTH.to_pixels(rem_size)
}

/// L'automatisation attend l'utilisateur. Sans contrôle, le refus d'une autre session a son message
/// rouge mais l'automatisation, elle, attend ; des réglages illisibles ou un coordinateur qui
/// n'a pas démarré l'arrêtent. Une action qui a échoué sans la suspendre a seulement son message.
pub fn needs_action(model: &UiDisplayModel) -> bool {
    if model.read_only {
        matches!(
            model.notice,
            Some(Notice::SettingsUnreadable | Notice::Stopped(_))
        )
    } else {
        model.has_lasting_error() || model.blocked
    }
}

/// La couleur du mot qui dit l'état : ocre quand l'automatisation est suspendue, rouge quand une
/// action est nécessaire. Le mot et son icône portent l'état ; la couleur ne fait que le répéter.
pub fn status_color(model: &UiDisplayModel, theme: &Theme) -> Hsla {
    if needs_action(model) {
        theme.error
    } else if model.automation == Automation::Suspended {
        theme.warning
    } else {
        theme.text
    }
}

pub fn power_icon(power: PowerSource) -> &'static str {
    match power {
        PowerSource::Ac => "plug",
        PowerSource::Battery => "battery",
        PowerSource::Unknown => "circle-help",
    }
}

#[cfg(not(windows))]
fn act(area: WindowControlArea, window: &mut Window) {
    match area {
        WindowControlArea::Min => window.minimize_window(),
        WindowControlArea::Max => window.zoom_window(),
        WindowControlArea::Close => window.remove_window(),
        WindowControlArea::Drag => {}
    }
}

/// Envoie la commande que la souris déclencherait : Restaurer quand la fenêtre est agrandie,
/// et WM_CLOSE pour Fermer, comme un clic.
#[cfg(windows)]
fn act(area: WindowControlArea, window: &mut Window) {
    use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        PostMessageW, SC_CLOSE, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, WM_SYSCOMMAND,
    };

    let command = match area {
        WindowControlArea::Min => SC_MINIMIZE,
        WindowControlArea::Max if window.is_maximized() => SC_RESTORE,
        WindowControlArea::Max => SC_MAXIMIZE,
        WindowControlArea::Close => SC_CLOSE,
        WindowControlArea::Drag => return,
    };
    let Ok(handle) = window.window_handle() else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let window = HWND(handle.hwnd.get() as _);
    let _ = unsafe {
        PostMessageW(
            Some(window),
            WM_SYSCOMMAND,
            WPARAM(command as usize),
            LPARAM(0),
        )
    };
}

struct OpenPalette {
    view: Entity<PaletteView>,
    opener: Option<FocusHandle>,
    _events: Subscription,
}

pub struct MainWindow {
    focus_handle: FocusHandle,
    model: UiDisplayModel,
    page: Page,
    /// Le défilement de la page montrée ; la suivante part du haut.
    scroll: ScrollHandle,
    pages: [Option<AnyView>; 3],
    /// Le message épinglé sous la page **Logiciels**.
    software_bar: Option<AnyView>,
    /// Le dialogue ouvert, sous son voile, au-dessus de la fenêtre, et son focus.
    dialog: Option<(AnyView, FocusHandle)>,
    palette: Option<OpenPalette>,
    /// Quand l'élément focalisé disparaît, plus rien n'a le focus : sans contexte de touches,
    /// Tab et les raccourcis de la fenêtre ne répondraient plus. Le dialogue ouvert le reprend,
    /// sinon la fenêtre.
    _focus_lost: Subscription,
}

impl EventEmitter<ShellEvent> for MainWindow {}

impl MainWindow {
    pub fn new(model: UiDisplayModel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle, cx);
        let focus_lost = cx.on_focus_lost(window, |this: &mut Self, window, cx| {
            let focus = match &this.dialog {
                Some((_, dialog)) => dialog,
                None => &this.focus_handle,
            };
            window.focus(focus, cx);
        });
        // GPUI 0.3.9 sous Windows : une fenêtre détruite par `WM_CLOSE` (× de la barre de titre,
        // Alt+F4) garde son rendu DirectX, environ 25 Mio de mémoire privée par fermeture.
        // `remove_window` le libère : la demande native est refusée et remplacée par ce chemin.
        window.on_window_should_close(cx, |window, _| {
            window.remove_window();
            false
        });
        Self {
            focus_handle,
            _focus_lost: focus_lost,
            model,
            page: Page::default(),
            scroll: ScrollHandle::new(),
            pages: [None, None, None],
            software_bar: None,
            dialog: None,
            palette: None,
        }
    }

    pub fn page(&self) -> Page {
        self.page
    }

    pub fn show_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            self.scroll = ScrollHandle::new();
            cx.notify();
        }
    }

    /// Le contenu d'une page, fourni par les tâches des pages.
    pub fn set_page_view(&mut self, page: Page, view: AnyView, cx: &mut Context<Self>) {
        self.pages[page.index()] = Some(view);
        cx.notify();
    }

    pub fn set_software_bar(&mut self, bar: AnyView, cx: &mut Context<Self>) {
        self.software_bar = Some(bar);
        cx.notify();
    }

    pub fn set_dialog<D: Render + Focusable>(&mut self, dialog: Entity<D>, cx: &mut Context<Self>) {
        let focus = dialog.focus_handle(cx);
        self.dialog = Some((dialog.into(), focus));
        cx.notify();
    }

    pub fn close_dialog(&mut self, cx: &mut Context<Self>) {
        self.dialog = None;
        cx.notify();
    }

    pub fn has_dialog(&self) -> bool {
        self.dialog.is_some()
    }

    pub fn set_model(&mut self, model: UiDisplayModel, cx: &mut Context<Self>) {
        if self.model != model {
            self.model = model;
            if let Some(palette) = &self.palette {
                let situation = Situation::of(&self.model, self.page);
                palette
                    .view
                    .update(cx, |view, cx| view.set_situation(situation, cx));
            }
            cx.notify();
        }
    }

    pub fn open_commands(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialog.is_some() || self.palette.is_some() {
            return;
        }
        let opener = window.focused(cx);
        let situation = Situation::of(&self.model, self.page);
        let view = cx.new(|cx| PaletteView::new(situation, window, cx));
        let events = cx.subscribe_in(&view, window, |this, _, event, window, cx| {
            this.close_commands(window, cx);
            if let PaletteEvent::Run(command) = *event {
                this.run(command, cx);
            }
        });
        self.palette = Some(OpenPalette {
            view,
            opener,
            _events: events,
        });
        cx.notify();
    }

    pub fn palette(&self) -> Option<&Entity<PaletteView>> {
        self.palette.as_ref().map(|palette| &palette.view)
    }

    fn close_commands(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(palette) = self.palette.take() else {
            return;
        };
        let focus = palette.opener.unwrap_or_else(|| self.focus_handle.clone());
        window.focus(&focus, cx);
        cx.notify();
    }

    fn run(&mut self, command: Command, cx: &mut Context<Self>) {
        match command {
            Command::AddSoftware => cx.emit(ShellEvent::AddSoftware),
            Command::UndoDelete => cx.emit(ShellEvent::UndoDelete),
            Command::TogglePause => cx.emit(ShellEvent::TogglePause),
            Command::Quit => cx.emit(ShellEvent::Quit),
            Command::ShowSoftware => self.show_page(Page::Software, cx),
            Command::ShowSettings => self.show_page(Page::Settings, cx),
            Command::ShowHelp => self.show_page(Page::Help, cx),
        }
    }

    fn run_shortcut(&mut self, command: Command, cx: &mut Context<Self>) {
        if self.palette.is_none() && self.dialog.is_none() {
            self.run(command, cx);
        }
    }

    fn title_bar(
        &self,
        narrow: bool,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let maximized = window.is_maximized();
        let control = |id: &'static str, icon: &'static str, name, area: WindowControlArea| {
            let (hover, close_hover, close_text) = (
                theme.title_bar_hover,
                theme.close_hover,
                theme.close_hover_text,
            );
            let glyph = widgets::icon(icon, theme.title_bar_text).size(CONTROL_GLYPH);
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(name)
                .window_control_area(area)
                .w(token::WINDOW_CONTROL_WIDTH)
                .h_full()
                .flex()
                .items_center()
                .justify_center()
                .group(id)
                .hover(move |style| {
                    style.bg(if area == WindowControlArea::Close {
                        close_hover
                    } else {
                        hover
                    })
                })
                .child(glyph.when(area == WindowControlArea::Close, |glyph| {
                    // Sur le rouge de Fermer, le glyphe passe en blanc, comme dans Windows.
                    glyph.group_hover(id, move |style| style.text_color(close_text))
                }))
                // Sous Windows, le système agit déjà sur un clic dans ces zones (WM_NCHITTEST) :
                // seuls les lecteurs d'écran passent par l'action d'accessibilité.
                .when(cfg!(windows), |control| {
                    control.on_a11y_action(gpui::accesskit::Action::Click, move |_, window, _| {
                        act(area, window)
                    })
                })
                .when(!cfg!(windows), |control| {
                    control.on_click(move |_, window, _| act(area, window))
                })
        };
        let bar = div()
            .h(token::TITLEBAR_HEIGHT)
            .flex_none()
            .flex()
            .items_center()
            .child(
                div()
                    .id("title")
                    .window_control_area(WindowControlArea::Drag)
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .pl(if narrow { px(19.) } else { px(21.) })
                    .pr(BASE_12)
                    .flex()
                    .items_center()
                    .child(logo(theme))
                    .child(
                        div()
                            .ml(px(13.))
                            .flex()
                            .items_center()
                            .gap(BASE_08)
                            .type_style(text::CONTROL)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.title_bar_text)
                            .whitespace_nowrap()
                            .child(strings::APP_NAME)
                            .when(self.model.demo_mode, |title| title.child(demo_badge(theme))),
                    )
                    .when(!narrow, |bar| {
                        bar.child(self.tabs(narrow, theme, cx).h_full().ml(px(18.)))
                    })
                    .child(div().flex_1())
                    .child(self.commands(narrow, theme, window, cx)),
            )
            .child(control(
                "minimize",
                "minus",
                strings::MINIMIZE,
                WindowControlArea::Min,
            ))
            .child(control(
                "maximize",
                if maximized { "copy" } else { "square" },
                if maximized {
                    strings::RESTORE
                } else {
                    strings::MAXIMIZE
                },
                WindowControlArea::Max,
            ))
            .child(control(
                "close",
                "x",
                strings::CLOSE,
                WindowControlArea::Close,
            ));
        div()
            .flex_none()
            .flex()
            .flex_col()
            .bg(theme.title_bar)
            .when(theme.high_contrast, |bar| {
                bar.border_b_1().border_color(theme.border)
            })
            .child(bar)
            .when(narrow, |bar| {
                bar.child(self.tabs(narrow, theme, cx).flex_wrap().px(BASE_02))
            })
    }

    /// L'anneau des contrôles de la barre de titre, tracé à l'intérieur : elle n'a pas de marge.
    fn title_ring(theme: &Theme) -> FocusRing {
        FocusRing {
            color: if theme.high_contrast {
                theme.border_focused
            } else {
                theme.title_bar_text
            },
            gap: theme.title_bar,
        }
    }

    /// Étroite, la rangée passe à la ligne si le texte agrandi ne tient pas.
    fn tabs(
        &self,
        narrow: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        let ring = Self::title_ring(theme);
        let hover = theme.title_bar_text;
        let tabs = Page::ALL.map(|page| {
            let selected = page == self.page;
            div()
                .debug_selector(|| format!("page-{}", page.index()))
                .id(("page-tab", page.index()))
                .role(Role::Tab)
                .aria_label(page.label())
                .aria_selected(selected)
                .aria_position_in_set(page.index())
                .when(!page.keys().is_empty(), |tab| {
                    tab.aria_keyshortcuts(page.keys().join("+"))
                })
                .tab_index(0)
                .relative()
                .map(|tab| {
                    if narrow {
                        tab.h(token::TABS_HEIGHT)
                    } else {
                        tab.h_full()
                    }
                })
                .px(px(14.))
                .flex()
                .items_center()
                .rounded(radius::MD)
                .whitespace_nowrap()
                .type_style(text::CONTROL)
                .focus_visible(move |style| ring.apply_inside(style))
                .cursor_pointer()
                .map(|tab| {
                    if selected {
                        tab.font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.title_bar_text)
                            .child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .left_0()
                                    .right_0()
                                    .h(px(4.))
                                    .bg(theme.title_bar_text),
                            )
                    } else {
                        tab.text_color(theme.title_bar_muted)
                            .hover(move |style| style.text_color(hover))
                    }
                })
                .child(page.label())
                .on_click(cx.listener(move |this, _, window, cx| {
                    // Le voile du dialogue s'arrête sous la barre de titre, pas sa retenue.
                    if this.dialog.is_none() {
                        this.close_commands(window, cx);
                        this.show_page(page, cx);
                    }
                }))
        });
        div()
            // Dans la zone de déplacement, l'appui doit s'arrêter ici, sinon Windows le prend
            // pour le début d'un déplacement de la fenêtre et le clic n'arrive jamais.
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .id("pages")
            .role(Role::TabList)
            .aria_label(strings::NAVIGATION)
            .aria_size_of_set(Page::ALL.len())
            .flex_none()
            .flex()
            .children(tabs)
    }

    fn commands(
        &self,
        narrow: bool,
        theme: &Theme,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let ring = Self::title_ring(theme);
        let hover = theme.title_bar_hover;
        let color = theme.title_bar_muted;
        div()
            // Voir `tabs`.
            .on_any_mouse_down(|_, _, cx| cx.stop_propagation())
            .debug_selector(|| "commands".into())
            .id("commands")
            .role(Role::Button)
            .aria_label(strings::COMMANDS)
            .aria_keyshortcuts(strings::COMMANDS_KEYS.join("+"))
            .tab_index(0)
            .flex_none()
            .h(token::ICON_BUTTON)
            .when(narrow, |button| {
                button
                    .w(token::ICON_BUTTON)
                    .justify_center()
                    .tooltip(widgets::Tooltip::text(strings::COMMANDS))
            })
            .when(!narrow, |button| button.px(BASE_08))
            .flex()
            .items_center()
            .gap(BASE_08)
            .rounded(radius::MD)
            .whitespace_nowrap()
            .type_style(text::CONTROL)
            .text_color(color)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| ring.apply_inside(style))
            .child(widgets::icon("search", color))
            .when(!narrow, |button| {
                button
                    .child(strings::COMMANDS)
                    .when(widgets::shows_key_caps(window), |button| {
                        let caps = strings::COMMANDS_KEYS.map(SharedString::from).to_vec();
                        button.child(widgets::tinted_keys(caps, color, theme))
                    })
            })
            .on_click(cx.listener(|this, _, window, cx| this.open_commands(window, cx)))
    }

    fn status_bar(&self, narrow: bool, theme: &Theme, cx: &mut Context<Self>) -> impl IntoElement {
        let model = &self.model;
        let line = |id: &'static str, content: SharedString| {
            div()
                .min_w_0()
                .truncate()
                .text_color(theme.text_muted)
                .child(readable(id, content))
        };
        div()
            .h(token::STATUSBAR_HEIGHT)
            .flex_none()
            .pl(if narrow { BASE_16 } else { BASE_24 })
            // **Quitter** porte sa propre marge.
            .pr(if narrow { px(3.) } else { px(11.) })
            .flex()
            .items_center()
            .gap(px(18.))
            .bg(theme.surface)
            .border_t_1()
            .border_color(theme.border_variant)
            .type_style(text::CAPTION)
            .child(
                line(
                    "status-automation",
                    strings::automation(model.automation).into(),
                )
                .font_weight(FontWeight::MEDIUM)
                .text_color(status_color(model, theme)),
            )
            // Sans contrôle, la configuration n'est pas lue : le compte serait faux.
            .when(!narrow && !model.read_only, |bar| {
                bar.child(line("status-followed", model.followed.clone().into()))
            })
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .min_w_0()
                    .items_center()
                    .gap(BASE_06)
                    .child(widgets::icon(power_icon(model.power), theme.text_muted))
                    .child(line("status-power", model.power_source.clone().into())),
            )
            .child(
                Button::new("quit", strings::QUIT, ButtonStyle::Subtle)
                    .icon("log-out")
                    .keys(strings::QUIT_KEYS)
                    .quiet_keys()
                    .on_click(cx.listener(|this, _, window, cx| {
                        if this.dialog.is_none() {
                            this.close_commands(window, cx);
                            this.run(Command::Quit, cx);
                        }
                    })),
            )
    }
}

/// Le « P » de l'application, sans son fond : la barre de titre a déjà sa couleur.
fn logo(theme: &Theme) -> impl IntoElement {
    let part = |name, color| {
        widgets::icon(name, color)
            .w(px(12.))
            .h(px(18.5))
            .absolute()
            .inset_0()
    };
    div()
        .relative()
        .flex_none()
        .w(px(12.))
        .h(px(18.5))
        .child(part("logo-loop", theme.logo))
        .child(part("logo-bar", theme.title_bar_text))
}

fn demo_badge(theme: &Theme) -> impl IntoElement {
    widgets::cap(theme.title_bar_outline)
        .id("demo-badge")
        .role(Role::Label)
        .aria_label(strings::DEMO_TITLE)
        .h(token::BADGE)
        .px(BASE_06)
        .text_color(theme.title_bar_text)
        .child(strings::DEMO_BADGE)
}

impl Focusable for MainWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        window.set_rem_size(TextScale::of(cx).rem_size());
        let theme = Theme::of(window, cx);
        let narrow = is_narrow(window);
        let page = self.pages[self.page.index()].clone();
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(
                cx.listener(|this, _: &OpenCommands, window, cx| this.open_commands(window, cx)),
            )
            .on_action(cx.listener(|this, _: &AddSoftware, _, cx| {
                this.run_shortcut(Command::AddSoftware, cx)
            }))
            .on_action(cx.listener(|this, _: &TogglePause, _, cx| {
                this.run_shortcut(Command::TogglePause, cx)
            }))
            .on_action(
                cx.listener(|this, _: &UndoDelete, _, cx| {
                    this.run_shortcut(Command::UndoDelete, cx)
                }),
            )
            .on_action(cx.listener(|this, _: &ShowSettings, _, cx| {
                this.run_shortcut(Command::ShowSettings, cx)
            }))
            .on_action(
                cx.listener(|this, _: &ShowHelp, _, cx| this.run_shortcut(Command::ShowHelp, cx)),
            )
            .on_action(cx.listener(|this, _: &Quit, _, cx| this.run_shortcut(Command::Quit, cx)))
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme.background)
            .font_family(crate::interface::theme::FONT_FAMILY)
            .text_color(theme.text)
            .child(self.title_bar(narrow, &theme, window, cx))
            .child(
                scrolling(("page", self.page.index()), &self.scroll)
                    .role(Role::TabPanel)
                    .aria_label(self.page.label())
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .children(page),
            )
            .children(
                self.software_bar
                    .clone()
                    .filter(|_| self.page == Page::Software),
            )
            .child(self.status_bar(narrow, &theme, cx))
            .children(self.dialog.as_ref().map(|(dialog, _)| dialog.clone()))
            .children(
                self.palette
                    .as_ref()
                    .map(|palette| palette::overlay(&palette.view)),
            )
    }
}

/// La fenêtre ouverte, s'il y en a une.
#[derive(Default)]
struct Opened(Option<WindowHandle<MainWindow>>);

impl Global for Opened {}

/// Ouvre la fenêtre, ou ramène au premier plan celle qui est ouverte.
pub fn open(model: UiDisplayModel, cx: &mut App) -> gpui::Result<WindowHandle<MainWindow>> {
    if let Some(handle) = cx.default_global::<Opened>().0
        && handle
            .update(cx, |main, window, cx| {
                main.set_model(model.clone(), cx);
                window.activate_window();
            })
            .is_ok()
    {
        return Ok(handle);
    }
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
            None,
            OPENING_SIZE,
            cx,
        ))),
        window_min_size: Some(MINIMUM_SIZE),
        titlebar: Some(gpui::TitlebarOptions {
            title: Some(strings::APP_NAME.into()),
            appears_transparent: true,
            traffic_light_position: None,
        }),
        focus: true,
        show: true,
        ..Default::default()
    };
    let handle = cx.open_window(options, |window, cx| {
        cx.new(|cx| MainWindow::new(model, window, cx))
    })?;
    cx.default_global::<Opened>().0 = Some(handle);
    Ok(handle)
}

/// La fenêtre ouverte, s'il y en a une.
pub fn handle(cx: &mut App) -> Option<WindowHandle<MainWindow>> {
    cx.default_global::<Opened>().0
}

/// La fenêtre est ouverte sur `page`.
pub fn shows(page: Page, cx: &mut App) -> bool {
    handle(cx).is_some_and(|handle| {
        handle
            .read_with(cx, |main, _| main.page == page)
            .unwrap_or(false)
    })
}

/// Montre `model` dans la fenêtre ouverte. Rend faux quand elle est fermée.
pub fn update(model: UiDisplayModel, cx: &mut App) -> bool {
    let Some(handle) = cx.default_global::<Opened>().0 else {
        return false;
    };
    let updated = handle
        .update(cx, |view, _, cx| view.set_model(model, cx))
        .is_ok();
    if !updated {
        cx.default_global::<Opened>().0 = None;
    }
    updated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::theme::SystemColors;

    fn model(automation: Automation) -> UiDisplayModel {
        UiDisplayModel {
            automation,
            ..UiDisplayModel::default()
        }
    }

    #[test]
    fn the_tabs_leave_the_title_bar_below_the_narrow_width() {
        let rem = TextScale::NONE.rem_size();
        assert!(narrow_at(MINIMUM_SIZE.width, rem));
        assert!(narrow_at(px(839.), rem));
        assert!(!narrow_at(px(840.), rem));
        assert!(!narrow_at(OPENING_SIZE.width, rem));
    }

    #[test]
    fn enlarged_text_makes_the_window_narrow_sooner() {
        let at = |percent| TextScale::from_percent(percent).rem_size();
        assert!(narrow_at(OPENING_SIZE.width, at(125)));
        assert!(!narrow_at(px(1050.), at(125)));
        assert!(narrow_at(px(1679.), at(200)));
        assert!(!narrow_at(px(1680.), at(200)));
    }

    #[test]
    fn pages_keep_their_order_and_names() {
        let labels = Page::ALL.map(Page::label);
        assert_eq!(labels, ["Logiciels", "Réglages", "Aide et limites"]);
        for (index, page) in Page::ALL.into_iter().enumerate() {
            assert_eq!(page.index(), index);
        }
    }

    #[test]
    fn the_status_color_repeats_only_a_suspension_or_an_error() {
        let contrast = Theme::contrast(SystemColors {
            window: 0x000000,
            window_text: 0xffffff,
            highlight: 0x1aebff,
            highlight_text: 0x202020,
            gray_text: 0x3ff23f,
        });
        for theme in [Theme::dark(), Theme::light(), contrast] {
            assert_eq!(
                status_color(&model(Automation::Suspended), &theme),
                theme.warning
            );
            for quiet in [
                Automation::Active,
                Automation::Waiting,
                Automation::Paused,
                Automation::Disabled,
                Automation::Stopped,
            ] {
                assert_eq!(status_color(&model(quiet), &theme), theme.text);
            }
            let blocked = UiDisplayModel {
                blocked: true,
                ..model(Automation::Active)
            };
            assert_eq!(status_color(&blocked, &theme), theme.error);
            let refused = UiDisplayModel {
                error_message: Some("refus".into()),
                ..model(Automation::Active)
            };
            assert_eq!(status_color(&refused, &theme), theme.error);
            let failed_action = UiDisplayModel {
                notice: Some(Notice::Problem("échec".into())),
                ..refused
            };
            assert_eq!(status_color(&failed_action, &theme), theme.text);
        }
    }

    #[test]
    fn the_power_source_has_its_own_icon() {
        assert_eq!(power_icon(PowerSource::Ac), "plug");
        assert_eq!(power_icon(PowerSource::Battery), "battery");
        assert_eq!(power_icon(PowerSource::Unknown), "circle-help");
    }
}
