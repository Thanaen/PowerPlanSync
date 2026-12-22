//! Les composants que dessinent les pages : boutons, interrupteur, pastille de plan, badge, liste
//! déroulante de plans, message intégré, touches et anneau de focus. Repris de Bientôt
//! (`widgets.rs`, `week_view.rs`, `settings_view.rs`, `flyout.rs`, licence MIT) avec les écarts
//! de `specs/001-app-power-profiles/design/README.md`. Chaque composant porte un rôle, un nom et
//! un état accessibles ; les couleurs sont choisies par des fonctions pures, testées sans GPUI.

use std::time::{Duration, Instant};

use gpui::accesskit::Live;
use gpui::{
    AnyElement, App, BoxShadow, ClickEvent, Context, ElementId, EventEmitter, FocusHandle,
    Focusable, FontWeight, Hsla, KeyBinding, MouseButton, MouseDownEvent, Pixels, Point, Rems,
    Role, ScrollHandle, SharedString, StyleRefinement, Subscription, Svg, Toggled, Window, actions,
    anchored, deferred, div, point, prelude::*, px, svg, transparent_black,
};

use crate::interface::motion;
use crate::interface::reveal::{reveal, scrolling};
use crate::interface::strings;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{
    CONDENSED_FONT_FAMILY, Theme, TypeStyled as _, radius, rem, size as token, text,
};
use crate::interface::window::is_narrow;
use crate::presentation::{Badge, PlanDisplay, PlanMark};

type OnClick = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type OnToggle = Box<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Un élément atteint par Tab.
pub fn tab_stop(cx: &App) -> FocusHandle {
    cx.focus_handle().tab_stop(true)
}

/// Le focus d'un contrôle que rien d'autre ne tient : il faut le connaître pour le garder visible.
pub fn own_focus(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state((id.into(), "focus"), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}

/// Un texte lu par le Narrateur : sans identifiant, GPUI ne le met pas dans l'arbre accessible.
pub fn readable(id: impl Into<ElementId>, text: impl Into<SharedString>) -> gpui::Text {
    gpui::Text::new(id.into(), text.into())
}

/// Une icône de `assets/icons`, de la couleur du texte qu'on lui donne.
pub fn icon(name: &str, color: Hsla) -> Svg {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(token::ICON_MD)
        .flex_none()
        .text_color(color)
}

/// Anneau de focus de 2 px (écart) en `border_focused`, séparé du contrôle par 1 px du fond
/// sur lequel il est posé (`surface` par défaut, sinon `backdrop`). La bordure garde sa couleur :
/// l'anneau reste visible autour d'un champ invalide et en contraste élevé.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FocusRing {
    pub color: Hsla,
    pub gap: Hsla,
}

impl FocusRing {
    pub fn of(theme: &Theme) -> Self {
        Self::on(theme, None)
    }

    /// L'anneau d'un contrôle posé sur `backdrop` : la page, la barre de titre, un message…
    pub fn on(theme: &Theme, backdrop: Option<Hsla>) -> Self {
        Self {
            color: theme.border_focused,
            gap: backdrop.unwrap_or(theme.surface),
        }
    }

    pub fn apply(self, style: StyleRefinement) -> StyleRefinement {
        // GPUI peint les ombres dans l'ordre : l'anneau d'abord, l'espace par-dessus.
        style.shadow(vec![spread(self.color, px(3.)), spread(self.gap, px(1.))])
    }

    pub fn apply_inside(self, style: StyleRefinement) -> StyleRefinement {
        style.shadow(vec![BoxShadow {
            inset: true,
            ..spread(self.color, px(2.))
        }])
    }
}

fn spread(color: Hsla, width: Pixels) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: width,
        inset: false,
    }
}

/// L'infobulle du design system : une ligne courte sur une surface élevée.
pub struct Tooltip(SharedString);

impl Tooltip {
    /// Pour `.tooltip(...)` d'un élément.
    pub fn text(
        text: impl Into<SharedString>,
    ) -> impl Fn(&mut Window, &mut App) -> gpui::AnyView + 'static {
        let text = text.into();
        move |_, cx| cx.new(|_| Tooltip(text.clone())).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        div()
            .whitespace_nowrap()
            .px(BASE_08)
            .py(BASE_04)
            .rounded(radius::MD)
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .shadow(theme.shadow_elevated())
            .type_style(text::SECONDARY)
            .text_color(theme.text)
            .child(self.0.clone())
    }
}

/// Les styles de bouton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonStyle {
    /// L'action principale d'une surface, une seule à la fois : **Ajouter un logiciel**.
    Primary,
    /// **Mettre en pause**, **Ouvrir le dossier**.
    Outlined,
    /// Le choix enfoncé d'un groupe de boutons à bascule.
    Chosen,
    /// Sans fond ni bordure au repos : boutons d'icône, **Quitter**.
    Subtle,
}

/// Couleurs d'un bouton au repos et au survol.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ButtonColors {
    pub background: Hsla,
    pub border: Hsla,
    pub text: Hsla,
    pub icon: Hsla,
    pub hover_background: Hsla,
    pub hover_border: Hsla,
    pub pressed_background: Hsla,
}

pub fn button_colors(style: ButtonStyle, disabled: bool, theme: &Theme) -> ButtonColors {
    let clear = transparent_black();
    if disabled {
        let border = if style == ButtonStyle::Subtle {
            clear
        } else {
            theme.border
        };
        return ButtonColors {
            background: clear,
            border,
            text: theme.text_placeholder,
            icon: theme.text_placeholder,
            hover_background: clear,
            hover_border: border,
            pressed_background: clear,
        };
    }
    // En contraste élevé, Highlight n'est garanti que sous HighlightText : l'appui reste plat.
    let pressed = if theme.high_contrast {
        theme.element_hover
    } else {
        theme.element_active
    };
    match style {
        ButtonStyle::Primary => ButtonColors {
            background: theme.primary,
            border: theme.primary,
            text: theme.on_control,
            icon: theme.on_control,
            hover_background: theme.primary_hover,
            hover_border: theme.primary_hover,
            pressed_background: theme.primary_hover,
        },
        ButtonStyle::Outlined => ButtonColors {
            background: theme.surface,
            border: theme.border,
            text: theme.text,
            icon: theme.text,
            hover_background: theme.element_hover,
            hover_border: theme.border,
            pressed_background: pressed,
        },
        ButtonStyle::Chosen => ButtonColors {
            background: theme.element_active,
            border: theme.control,
            text: theme.text_on_active,
            icon: theme.text_on_active,
            hover_background: theme.element_active,
            hover_border: theme.control,
            pressed_background: theme.element_active,
        },
        ButtonStyle::Subtle => ButtonColors {
            background: clear,
            border: clear,
            text: theme.text,
            // Un bouton d'icône seule passe son icône en `text_muted`.
            icon: theme.text,
            hover_background: theme.element_hover,
            hover_border: clear,
            pressed_background: pressed,
        },
    }
}

/// Un bouton atteint par Tab, activé au clic, à Entrée ou à Espace. Désactivé, il reste visible
/// et nommé, hors de l'ordre de tabulation et sourd aux clics.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    style: ButtonStyle,
    icon: Option<&'static str>,
    icon_only: bool,
    wide: bool,
    keys: Vec<SharedString>,
    quiet_keys: bool,
    toggled: Option<bool>,
    backdrop: Option<Hsla>,
    disabled: bool,
    focus: Option<FocusHandle>,
    on_click: Option<OnClick>,
}

impl Button {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        style: ButtonStyle,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            style,
            icon: None,
            icon_only: false,
            wide: false,
            keys: Vec::new(),
            quiet_keys: false,
            toggled: None,
            backdrop: None,
            disabled: false,
            focus: None,
            on_click: None,
        }
    }

    /// Un bouton carré qui ne montre que `icon` ; `name` reste son nom accessible.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: &'static str,
        name: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: Some(icon),
            icon_only: true,
            ..Self::new(id, name, ButtonStyle::Subtle)
        }
    }

    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Toute la largeur de sa carte, libellé centré.
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Le raccourci affiché après le libellé, une touche par élément.
    pub fn keys<S: Into<SharedString>>(mut self, keys: impl IntoIterator<Item = S>) -> Self {
        self.keys = keys.into_iter().map(Into::into).collect();
        self
    }

    /// Le raccourci est annoncé, mais pas affiché.
    pub fn quiet_keys(mut self) -> Self {
        self.quiet_keys = true;
        self
    }

    /// Un bouton à bascule, annoncé enfoncé ou non : **Application ouverte**.
    pub fn toggled(mut self, on: bool) -> Self {
        self.toggled = Some(on);
        self
    }

    /// Le fond sous le bouton, quand ce n'est pas `surface` : l'anneau de focus s'en écarte.
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Un focus tenu par la page, qui peut le déplacer : sans cela, le bouton garde le sien.
    pub fn focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

const KEY_CAPS_MIN_WIDTH: Rems = rem(400.);

pub fn shows_key_caps(window: &Window) -> bool {
    window.viewport_size().width >= KEY_CAPS_MIN_WIDTH.to_pixels(window.rem_size())
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let mut colors = button_colors(self.style, self.disabled, &theme);
        if self.icon_only {
            colors.icon = match self.disabled {
                false => theme.text_muted,
                true if theme.high_contrast => theme.text_placeholder,
                true => theme.untaken,
            };
        }
        let ring = FocusRing::on(&theme, self.backdrop);
        let shortcut = (!self.keys.is_empty()).then(|| {
            self.keys
                .iter()
                .map(|key| key.as_ref())
                .collect::<Vec<_>>()
                .join("+")
        });
        let shows_caps = !self.keys.is_empty() && !self.quiet_keys && shows_key_caps(window);
        let id = self.id;
        let focus = self
            .focus
            .unwrap_or_else(|| own_focus(id.clone(), window, cx));
        let base = div()
            .debug_selector(|| id.to_string())
            .id(id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when_some(shortcut, |button, keys| button.aria_keyshortcuts(keys))
            .when_some(self.toggled, |button, on| {
                button.aria_toggled(if on { Toggled::True } else { Toggled::False })
            })
            .when(self.icon_only, |button| {
                button.size(token::ICON_BUTTON).justify_center()
            })
            .when(!self.icon_only, |button| {
                button.h(token::BUTTON).px(px(13.))
            })
            .when(self.wide, |button| button.w_full().justify_center())
            .flex()
            .flex_none()
            .items_center()
            .gap(BASE_08)
            .rounded(radius::MD)
            .border_1()
            .when(self.disabled && !self.icon_only, |button| {
                button.border_dashed()
            })
            .border_color(colors.border)
            .bg(colors.background)
            .whitespace_nowrap()
            .type_style(text::CONTROL)
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colors.text)
            .children(self.icon.map(|name| icon(name, colors.icon)))
            .when(!self.icon_only, |button| button.child(self.label))
            .when(shows_caps, |button| {
                button.child(tinted_keys(self.keys, colors.text, &theme))
            });
        // Avec un focus tenu, GPUI ignore l'index posé sur l'élément : il va sur le focus.
        let base = base
            .children(focus.is_focused(window).then(reveal))
            .track_focus(&focus.tab_index(0).tab_stop(!self.disabled));
        if self.disabled {
            return base
                // GPUI n'a pas de setter pour cet état, seulement ce crochet sur le nœud.
                .a11y_synthetic_children(|children| children.parent_node().set_disabled())
                .focus_visible(move |style| ring.apply(style))
                // Sans cela, GPUI donne le focus à un nœud cliqué qui a un index de tabulation.
                .on_any_mouse_down(|_, window, _| window.prevent_default());
        }
        let (hover_background, hover_border) = (colors.hover_background, colors.hover_border);
        let pressed = colors.pressed_background;
        base.cursor_pointer()
            .hover(move |style| style.bg(hover_background).border_color(hover_border))
            .active(move |style| style.bg(pressed))
            .focus_visible(move |style| ring.apply(style))
            .when_some(self.on_click, |button, on_click| button.on_click(on_click))
    }
}

pub const SWITCH_WIDTH: Pixels = px(38.);
pub const SWITCH_HEIGHT: Pixels = px(20.);
const KNOB: Pixels = px(12.);
const SWITCH_BORDER: Pixels = px(2.);
const KNOB_INSET: Pixels = px(2.);

#[derive(Default)]
struct KnobSlide {
    shown: Option<bool>,
    clicked_toward: Option<bool>,
    from: f32,
    slide: Option<(Instant, Duration)>,
}

impl KnobSlide {
    fn position(&mut self, on: bool, window: &mut Window, cx: &App) -> f32 {
        let now = cx.background_executor().now();
        if self.shown != Some(on) {
            let slides = self.shown.is_some() && self.clicked_toward == Some(on);
            self.from = self.at(now);
            self.shown = Some(on);
            self.clicked_toward = None;
            let length = motion::PRESS
                .duration()
                .mul_f32((f32::from(on) - self.from).abs());
            self.slide = (slides && !length.is_zero()).then_some((now, length));
        }
        if cx.reduce_motion()
            || self
                .slide
                .is_some_and(|(start, length)| now.saturating_duration_since(start) >= length)
        {
            self.slide = None;
        }
        if self.slide.is_some() {
            window.request_animation_frame();
        }
        self.at(now)
    }

    fn at(&self, now: Instant) -> f32 {
        let target = f32::from(self.shown.unwrap_or_default());
        self.slide.map_or(target, |(start, length)| {
            let time = now.saturating_duration_since(start).as_secs_f32() / length.as_secs_f32();
            self.from + (target - self.from) * motion::ease_in_out()(time)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SwitchColors {
    pub track: Hsla,
    pub border: Hsla,
    pub knob: Hsla,
}

pub fn switch_colors(on: bool, enabled: bool, theme: &Theme) -> SwitchColors {
    match (enabled, on) {
        (true, true) => SwitchColors {
            track: theme.control,
            border: theme.control,
            knob: theme.on_control,
        },
        (true, false) => SwitchColors {
            track: theme.surface,
            border: theme.border,
            knob: theme.border,
        },
        (false, _) => SwitchColors {
            track: theme.surface,
            border: theme.text_placeholder,
            knob: theme.text_placeholder,
        },
    }
}

/// Interrupteur de 38 × 20 px, annoncé avec son état.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    name: SharedString,
    on: bool,
    backdrop: Option<Hsla>,
    disabled: bool,
    on_toggle: Option<OnToggle>,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            on,
            backdrop: None,
            disabled: false,
            on_toggle: None,
        }
    }

    /// Voir [`Button::backdrop`].
    pub fn backdrop(mut self, backdrop: Hsla) -> Self {
        self.backdrop = Some(backdrop);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Reçoit l'état demandé.
    pub fn on_toggle(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let colors = switch_colors(self.on, !self.disabled, &theme);
        let ring = FocusRing::on(&theme, self.backdrop);
        let on = self.on;
        let slide = window.use_keyed_state(self.id.clone(), cx, |_, _| KnobSlide::default());
        let position = slide.update(cx, |slide, cx| slide.position(on, window, cx));
        let travel = SWITCH_WIDTH - KNOB - (KNOB_INSET + SWITCH_BORDER) * 2.;
        let focus = own_focus(self.id.clone(), window, cx);
        let selector = self.id.to_string();
        let knob = format!("{selector}-knob");
        let control = div()
            .debug_selector(|| selector)
            .id(self.id)
            .role(Role::Switch)
            .aria_label(self.name)
            .aria_toggled(if on { Toggled::True } else { Toggled::False })
            .w(SWITCH_WIDTH)
            .h(SWITCH_HEIGHT)
            .flex_none()
            .px(KNOB_INSET)
            .flex()
            .items_center()
            .rounded_full()
            .border_2()
            .border_color(colors.border)
            .bg(colors.track)
            .child(
                div()
                    .debug_selector(|| knob)
                    .relative()
                    .left(travel * position)
                    .size(KNOB)
                    .rounded_full()
                    .bg(colors.knob),
            );
        if self.disabled {
            return control
                .a11y_synthetic_children(|children| children.parent_node().set_disabled());
        }
        control
            .children(focus.is_focused(window).then(reveal))
            .track_focus(&focus.tab_index(0).tab_stop(true))
            .cursor_pointer()
            .focus_visible(move |style| ring.apply(style))
            .when_some(self.on_toggle, |control, on_toggle| {
                control.on_click(move |event, window, cx| {
                    let clicked_toward = (!event.is_keyboard()).then_some(!on);
                    slide.update(cx, |slide, _| slide.clicked_toward = clicked_toward);
                    on_toggle(!on, window, cx)
                })
            })
    }
}

/// La pastille d'un plan : un carré arrondi à sa couleur, avec son initiale. Son nom est toujours
/// écrit à côté, donc elle n'est pas lue. `mark` manque quand le plan a disparu de Windows ;
/// `active` est faux pour un logiciel non suivi.
pub fn plan_pill(
    mark: Option<&PlanMark>,
    active: bool,
    size: Rems,
    theme: &Theme,
) -> impl IntoElement + use<> {
    let initials = mark.map_or("?", |mark| mark.initials.as_str());
    let scale = if initials.chars().count() > 1 {
        0.5
    } else {
        0.66
    };
    let filled = mark.filter(|_| active).map(|mark| theme.plan(mark.tint));
    let corner = Rems(size.0 * 0.25);
    div()
        .size(size)
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(corner)
        .font_family(CONDENSED_FONT_FAMILY)
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(Rems(size.0 * scale))
        .line_height(size)
        .map(|pill| match filled {
            Some(color) => pill.bg(color).text_color(theme.on_plan),
            None => pill
                .border(px(1.5))
                .border_color(theme.border)
                .text_color(theme.text_muted),
        })
        .child(initials.to_owned())
}

/// Couleurs d'un badge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BadgeColors {
    pub background: Hsla,
    pub text: Hsla,
    pub border: Hsla,
}

/// `mark` : le plan du logiciel, dont le badge **Appliqué** prend la couleur.
pub fn badge_colors(badge: Badge, mark: Option<&PlanMark>, theme: &Theme) -> BadgeColors {
    let (background, text, border) = match (badge, mark) {
        (Badge::Applied, Some(mark)) => {
            let plan = theme.plan(mark.tint);
            (plan, theme.on_plan, plan)
        }
        (Badge::Applied | Badge::Open, _) => (theme.surface, theme.text, theme.border),
        (Badge::Suspended, _) => (theme.warning_background, theme.warning, theme.warning),
        (Badge::Refused, _) => (theme.error_background, theme.error, theme.error),
    };
    BadgeColors {
        background,
        text,
        border,
    }
}

/// L'état d'une ligne de logiciel. Il est lu avec le nom de la ligne : pas de rôle à lui.
pub fn badge(badge: Badge, mark: Option<&PlanMark>, theme: &Theme) -> impl IntoElement {
    let colors = badge_colors(badge, mark, theme);
    let glyph = match badge {
        Badge::Applied => Some("check"),
        Badge::Refused => Some("circle-x"),
        Badge::Open | Badge::Suspended => None,
    };
    cap(colors.border)
        .h(token::BADGE)
        .px(BASE_06)
        .gap(BASE_04)
        .bg(colors.background)
        .text_color(colors.text)
        .children(glyph.map(|name| icon(name, colors.text).size(token::ICON_XS)))
        .child(strings::badge(badge))
}

/// Un cadre de texte étroit : badge ou touche.
pub fn cap(border: Hsla) -> gpui::Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius::SM)
        .border_1()
        .border_color(border)
        .type_style(text::CAP)
}

/// Les touches d'un raccourci, en capuchons.
pub fn keys<S: Into<SharedString>>(
    caps: impl IntoIterator<Item = S>,
    theme: &Theme,
) -> impl IntoElement {
    tinted_keys(
        caps.into_iter().map(Into::into).collect(),
        theme.text_muted,
        theme,
    )
}

/// Les touches d'un bouton, dans la couleur de son texte.
pub fn tinted_keys(caps: Vec<SharedString>, color: Hsla, theme: &Theme) -> impl IntoElement {
    let border = if theme.high_contrast {
        color
    } else {
        color.opacity(0.6)
    };
    div()
        .flex()
        .flex_none()
        .gap(px(3.))
        .children(caps.into_iter().map(|key| {
            cap(border)
                .h(token::KEY_CAP)
                .min_w(token::KEY_CAP)
                .px(px(4.))
                .text_color(color)
                // Barlow n'a pas ces flèches.
                .map(|cap| match key.as_ref() {
                    "↑" => cap.child(icon("chevron-up", color).size(token::ICON_XS)),
                    "↓" => cap.child(icon("chevron-down", color).size(token::ICON_XS)),
                    _ => cap.child(key),
                })
        }))
}

/// Teinte d'un message intégré.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MessageKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MessageColors {
    pub background: Hsla,
    pub border: Hsla,
    pub icon: Hsla,
    pub text: Hsla,
}

pub fn message_colors(kind: MessageKind, theme: &Theme) -> MessageColors {
    let (background, border) = match kind {
        MessageKind::Info | MessageKind::Success => (theme.surface, theme.border),
        MessageKind::Warning => (theme.warning_background, theme.warning),
        MessageKind::Error => (theme.error_background, theme.error),
    };
    MessageColors {
        background,
        border,
        icon: match kind {
            MessageKind::Info | MessageKind::Success => theme.text,
            MessageKind::Warning | MessageKind::Error => border,
        },
        text: theme.text,
    }
}

fn message_icon(kind: MessageKind) -> &'static str {
    match kind {
        MessageKind::Info => "info",
        MessageKind::Success => "circle-check",
        MessageKind::Warning => "triangle-alert",
        MessageKind::Error => "circle-x",
    }
}

/// Un message dans la page, annoncé sans déplacer le focus : `Alert` pour une erreur,
/// `Status` sinon. Un titre en gras peut précéder le texte. Une ou deux actions se rangent à droite,
/// la première au bout ; plus nombreuses ou en fenêtre étroite, elles passent dessous.
#[derive(IntoElement)]
pub struct Message {
    id: ElementId,
    kind: MessageKind,
    title: Option<SharedString>,
    text: SharedString,
    actions: Vec<AnyElement>,
    note: Option<SharedString>,
    close: Option<AnyElement>,
    icon: Option<&'static str>,
    quiet: bool,
}

impl Message {
    pub fn new(id: impl Into<ElementId>, kind: MessageKind, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind,
            title: None,
            text: text.into(),
            actions: Vec::new(),
            note: None,
            close: None,
            icon: None,
            quiet: false,
        }
    }

    /// Un message permanent, comme le bandeau de démonstration : il n'est pas relu à chaque
    /// ouverture de la fenêtre.
    pub fn quiet(mut self) -> Self {
        self.quiet = true;
        self
    }

    /// Une icône propre au message, comme la fiole de la démonstration, à la place de celle
    /// de sa teinte.
    pub fn icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Le bouton × au bout de la première ligne, qui retire le message.
    pub fn close(mut self, close: impl IntoElement) -> Self {
        self.close = Some(close.into_any_element());
        self
    }

    /// La conséquence d'une action, sous les boutons : « Quitter quand même laisse… ».
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// **Windows a refusé le changement de plan**, au-dessus du texte.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl RenderOnce for Message {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let colors = message_colors(self.kind, &theme);
        let note_color = theme.text_muted;
        let name = match &self.title {
            Some(title) => SharedString::from(format!("{title}. {}", self.text)),
            None => self.text.clone(),
        };
        // GPUI n'a pas de setter `aria-live` : sans région active, le Narrateur ne lit pas un
        // message qui paraît hors du focus. La région est un nœud caché qui porte le texte seul :
        // posée sur le message, elle passerait à ses boutons, annoncés à leur tour.
        let live = if self.kind == MessageKind::Error {
            Live::Assertive
        } else {
            Live::Polite
        };
        let (mut below, mut beside) = (self.actions, Vec::new());
        if below.len() <= 2 && !is_narrow(window) {
            std::mem::swap(&mut below, &mut beside);
            beside.reverse();
        }
        // Seul le texte d'une ligne se centre sur ses boutons.
        let one_line = self.title.is_none() && self.note.is_none() && !beside.is_empty();
        div()
            .id(self.id)
            .role(if self.kind == MessageKind::Error {
                Role::Alert
            } else {
                Role::Status
            })
            .aria_label(name.clone())
            .when_some(self.note.clone(), |message, note| {
                message.aria_description(note)
            })
            .when(!self.quiet, |message| {
                message.child(
                    div()
                        .id("live")
                        .role(Role::Status)
                        .aria_label(name)
                        .a11y_synthetic_children(move |children| {
                            children.parent_node().set_live(live)
                        })
                        .absolute()
                        .size_0()
                        .overflow_hidden(),
                )
            })
            .relative()
            .flex()
            .when(one_line, |message| message.items_center())
            .when(!one_line, |message| message.items_start())
            .gap(BASE_12)
            .py(BASE_12)
            .px(BASE_16)
            .rounded(radius::LG)
            .border_1()
            .border_color(colors.border)
            .bg(colors.background)
            .type_style(text::BODY)
            .text_color(colors.text)
            .child(
                div()
                    .h(text::BODY.line_height)
                    .flex()
                    .items_center()
                    .child(icon(
                        self.icon.unwrap_or(message_icon(self.kind)),
                        colors.icon,
                    )),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(BASE_02)
                    .children(
                        self.title
                            .map(|title| div().type_style(text::STRONG).child(title)),
                    )
                    .child(self.text)
                    .when(!below.is_empty(), |content| {
                        content.child(
                            div()
                                .mt(BASE_06)
                                .flex()
                                .flex_wrap()
                                .gap(BASE_08)
                                .children(below),
                        )
                    })
                    .when_some(self.note, |content, note| {
                        content.child(
                            div()
                                .mt(BASE_04)
                                .type_style(text::SECONDARY)
                                .text_color(note_color)
                                .child(note),
                        )
                    }),
            )
            .when(!beside.is_empty(), |message| {
                message.child(
                    div()
                        .flex_none()
                        .self_center()
                        .flex()
                        .gap(BASE_08)
                        .children(beside),
                )
            })
            // Le bouton déborde sur sa marge à droite ; sur plusieurs lignes, il se centre aussi
            // sur la première sans la grandir.
            .when_some(self.close, |message, close| {
                let overhang = Rems((token::ICON_BUTTON.0 - text::BODY.line_height.0) / 2.);
                message.child(
                    div()
                        .flex_none()
                        .mr(px(-8.))
                        .when(!one_line, |close| close.my(-overhang))
                        .child(close),
                )
            })
    }
}

/// L'erreur d'un champ, sous lui : **Ce plan n'existe plus dans Windows…**.
pub fn field_error(
    id: &'static str,
    text: impl Into<SharedString>,
    theme: &Theme,
) -> gpui::Stateful<gpui::Div> {
    let text = text.into();
    div()
        .debug_selector(|| id.into())
        .id(id)
        .role(Role::Alert)
        .aria_label(text.clone())
        .flex()
        .items_center()
        .gap(BASE_06)
        .type_style(text::SECONDARY)
        .text_color(theme.error)
        .child(icon("circle-x", theme.error).size(token::ICON_SM))
        .child(text)
}

actions!(
    select,
    [
        SelectPrevious,
        SelectNext,
        SelectConfirm,
        SelectActivate,
        SelectDismiss
    ]
);

/// La pastille d'une ligne : liste des plans et logiciels associés.
pub const ROW_PILL: Rems = rem(22.);

/// Les touches d'une liste déroulante : flèches, Entrée, Espace et Échap.
pub const SELECT_CONTEXT: &str = "Select";

pub fn bind_keys(cx: &mut App) {
    let context = Some(SELECT_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("enter", SelectConfirm, context),
        KeyBinding::new("space", SelectActivate, context),
        KeyBinding::new("escape", SelectDismiss, context),
    ]);
}

/// Ce que retient une liste déroulante, sans GPUI : choix, option survolée au clavier,
/// ouverture.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Choice {
    len: usize,
    selected: Option<usize>,
    highlighted: usize,
    open: bool,
}

impl Choice {
    pub fn new(len: usize, selected: Option<usize>) -> Self {
        let selected = selected.filter(|index| *index < len);
        Self {
            len,
            selected,
            highlighted: selected.unwrap_or(0),
            open: false,
        }
    }

    pub fn selected(&self) -> Option<usize> {
        self.selected
    }

    pub fn highlighted(&self) -> usize {
        self.highlighted
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Ouvre sur le choix courant, ou ferme sans rien changer.
    pub fn toggle(&mut self) {
        if self.open {
            self.open = false;
        } else if self.len > 0 {
            self.open = true;
            self.highlighted = self.selected.unwrap_or(0);
        }
    }

    pub fn dismiss(&mut self) {
        self.open = false;
    }

    /// Flèche haut ou bas : ouvre la liste fermée, sinon déplace l'option survolée, bornée.
    pub fn step(&mut self, down: bool) {
        if !self.open {
            self.toggle();
            return;
        }
        self.highlighted = if down {
            (self.highlighted + 1).min(self.len.saturating_sub(1))
        } else {
            self.highlighted.saturating_sub(1)
        };
    }

    /// Espace, ou Entrée quand la liste est ouverte : ouvre, ou choisit l'option survolée. Rend l'index s'il a changé.
    pub fn confirm(&mut self) -> Option<usize> {
        if !self.open {
            self.toggle();
            return None;
        }
        self.choose(self.highlighted)
    }

    /// Choisit `index` et ferme. Rend l'index s'il a changé.
    pub fn choose(&mut self, index: usize) -> Option<usize> {
        if index >= self.len {
            return None;
        }
        self.open = false;
        self.highlighted = index;
        (self.selected != Some(index)).then(|| {
            self.selected = Some(index);
            index
        })
    }
}

/// Un plan de la liste : son nom, affiché et lu, et sa pastille. Elle manque pour un plan disparu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectOption {
    pub label: SharedString,
    pub mark: Option<PlanMark>,
}

impl SelectOption {
    pub fn plan(plan: &PlanDisplay) -> Self {
        Self {
            label: strings::plan_label(&plan.name).into(),
            mark: Some(plan.mark.clone()),
        }
    }
}

/// L'index de l'option choisie par l'utilisateur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SelectChanged(pub usize);

/// Liste déroulante de plans : un bouton `ComboBox` et, ouverte, la liste dessous. Le focus
/// reste sur le bouton ; les flèches ou Espace l'ouvrent, Entrée ou Espace choisit, Échap
/// ferme. Fermée, elle laisse Entrée et Échap au dialogue qui la contient. La liste est
/// peinte hors de l'arbre du bouton : la valeur annoncée suit donc l'option survolée tant
/// qu'elle est ouverte.
pub struct Select {
    focus_handle: FocusHandle,
    name: SharedString,
    options: Vec<SelectOption>,
    choice: Choice,
    width: Rems,
    /// Où une pression hors de la liste ouverte l'a fermée : si c'était sur le bouton, le clic
    /// qui suit ne la rouvre pas.
    dismissed_at: Option<Point<Pixels>>,
    menu_scroll: ScrollHandle,
    _focus_out: Subscription,
    /// Bordure d'erreur et description lue au focus ; le même texte se pose dessous avec
    /// [`field_error`].
    pub error: Option<SharedString>,
    /// Voir [`Button::backdrop`].
    pub backdrop: Option<Hsla>,
    pub disabled: bool,
}

impl EventEmitter<SelectChanged> for Select {}

impl Select {
    pub fn new(name: impl Into<SharedString>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = tab_stop(cx);
        let focus_out = cx.on_focus_out(&focus_handle, window, |this, _, _, cx| this.dismiss(cx));
        Self {
            focus_handle,
            name: name.into(),
            options: Vec::new(),
            choice: Choice::default(),
            width: rem(280.),
            dismissed_at: None,
            menu_scroll: ScrollHandle::new(),
            _focus_out: focus_out,
            error: None,
            backdrop: None,
            disabled: false,
        }
    }

    pub fn set_width(&mut self, width: Rems) {
        self.width = width;
    }

    pub fn set_options(
        &mut self,
        options: Vec<SelectOption>,
        selected: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        let choice = Choice::new(options.len(), selected);
        // Les mêmes options, rafraîchies à chaque état reçu, laissent la liste ouverte.
        if options == self.options && choice.selected() == self.choice.selected() {
            return;
        }
        self.choice = choice;
        self.options = options;
        cx.notify();
    }

    fn dismiss(&mut self, cx: &mut Context<Self>) {
        self.update(
            |choice| {
                choice.dismiss();
                None
            },
            cx,
        )
    }

    pub fn selected(&self) -> Option<usize> {
        self.choice.selected()
    }

    pub fn is_open(&self) -> bool {
        self.choice.is_open()
    }

    pub fn options(&self) -> &[SelectOption] {
        &self.options
    }

    fn update(
        &mut self,
        change: impl FnOnce(&mut Choice) -> Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if let Some(index) = change(&mut self.choice) {
            cx.emit(SelectChanged(index));
        }
        cx.notify();
    }
}

impl Focusable for Select {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Select {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        if self.disabled && self.choice.is_open() {
            self.choice.dismiss();
        }
        let hover = theme.element_hover;
        let ring = FocusRing::on(&theme, self.backdrop);
        let label = |index: Option<usize>| {
            index
                .and_then(|index| self.options.get(index))
                .map(|option| option.label.clone())
        };
        let value = label(self.choice.selected());
        let announced = if self.choice.is_open() {
            label(Some(self.choice.highlighted()))
        } else {
            value.clone()
        };
        let border = if self.error.is_some() {
            theme.error
        } else {
            theme.border
        };
        let mark = self
            .choice
            .selected()
            .and_then(|index| self.options.get(index)?.mark.clone());
        let button = div()
            .id("select")
            .role(Role::ComboBox)
            .aria_label(self.name.clone())
            .aria_value(announced.unwrap_or_default())
            .aria_placeholder(strings::SELECT_PLACEHOLDER)
            .when_some(self.error.clone(), |button, error| {
                button.aria_description(error)
            })
            .aria_expanded(self.choice.is_open())
            .w(self.width)
            .max_w_full()
            .h(token::FIELD)
            .pl(px(9.))
            .pr(BASE_12)
            .flex()
            .items_center()
            .justify_between()
            .gap(px(9.))
            .rounded(radius::MD)
            .border_1()
            .border_color(border)
            .type_style(text::CONTROL)
            .children(mark.map(|mark| plan_pill(Some(&mark), !self.disabled, ROW_PILL, &theme)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(match (&value, self.disabled) {
                        (_, true) => theme.text_placeholder,
                        (Some(_), false) => theme.text,
                        (None, false) => theme.text_muted,
                    })
                    .child(value.unwrap_or_else(|| strings::SELECT_PLACEHOLDER.into())),
            )
            .child(icon("chevron-down", theme.text));
        if self.disabled {
            return div().flex_none().child(
                button
                    .bg(theme.surface)
                    .a11y_synthetic_children(|children| children.parent_node().set_disabled()),
            );
        }
        let button = button
            .children(self.focus_handle.is_focused(window).then(reveal))
            .key_context(SELECT_CONTEXT)
            .track_focus(&self.focus_handle)
            .bg(theme.surface)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .focus_visible(move |style| ring.apply(style))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| {
                this.update(
                    |choice| {
                        choice.step(false);
                        None
                    },
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| {
                this.update(
                    |choice| {
                        choice.step(true);
                        None
                    },
                    cx,
                )
            }))
            .on_action(cx.listener(|this, _: &SelectConfirm, _, cx| {
                if this.choice.is_open() {
                    this.update(Choice::confirm, cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_action(
                cx.listener(|this, _: &SelectActivate, _, cx| this.update(Choice::confirm, cx)),
            )
            .on_action(cx.listener(|this, _: &SelectDismiss, _, cx| {
                if this.choice.is_open() {
                    this.dismiss(cx)
                } else {
                    cx.propagate()
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &MouseDownEvent, _, _| {
                    // Une pression qui n'a pas fermé la liste oublie la précédente.
                    if this.dismissed_at != Some(event.position) {
                        this.dismissed_at = None;
                    }
                }),
            )
            .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
                window.focus(&this.focus_handle, cx);
                let dismissed_at = this.dismissed_at.take();
                if let ClickEvent::Mouse(click) = event
                    && dismissed_at == Some(click.down.position)
                {
                    return;
                }
                this.update(
                    |choice| {
                        choice.toggle();
                        None
                    },
                    cx,
                )
            }));
        let menu = self.choice.is_open().then(|| {
            let (selected, highlighted) = (self.choice.selected(), self.choice.highlighted());
            // En contraste élevé, `element_hover` est la fenêtre : l'option survolée prend la
            // paire Highlight et HighlightText.
            let (highlight, highlight_text) = if theme.high_contrast {
                (theme.element_active, theme.text_on_active)
            } else {
                (theme.element_hover, theme.text)
            };
            let options = self.options.iter().enumerate().map(|(index, option)| {
                let chosen = selected == Some(index);
                div()
                    .id(("option", index))
                    .role(Role::ListBoxOption)
                    .aria_label(option.label.clone())
                    .aria_selected(chosen)
                    .aria_position_in_set(index)
                    .flex_none()
                    .h(token::BUTTON)
                    .px(BASE_04)
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .rounded(radius::SM)
                    .cursor_pointer()
                    .when(index == highlighted, |option| {
                        option
                            .bg(highlight)
                            .text_color(highlight_text)
                            .child(reveal())
                    })
                    .when(index != highlighted, |option| {
                        option.hover(move |style| style.bg(hover))
                    })
                    .child(plan_pill(option.mark.as_ref(), true, ROW_PILL, &theme))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(option.label.clone()),
                    )
                    .when(chosen, |option| {
                        let check = if index == highlighted {
                            highlight_text
                        } else {
                            theme.text
                        };
                        option.child(icon("check", check).size(token::ICON_SM).mr(BASE_04))
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.update(|choice| choice.choose(index), cx)
                    }))
            });
            deferred(
                anchored().snap_to_window_with_margin(BASE_08).child(
                    scrolling("options", &self.menu_scroll)
                        .role(Role::ListBox)
                        .aria_label(self.name.clone())
                        .aria_size_of_set(self.options.len())
                        .occlude()
                        .mt(BASE_04)
                        .w(self.width)
                        .max_w(window.viewport_size().width - BASE_08 * 2.)
                        .max_h(window.viewport_size().height - BASE_08 * 2.)
                        .p(BASE_04)
                        .flex()
                        .flex_col()
                        .gap(BASE_02)
                        .rounded(radius::MD)
                        .border_1()
                        .border_color(theme.border)
                        .bg(theme.surface)
                        .shadow(theme.shadow_elevated())
                        .type_style(text::CONTROL)
                        .text_color(theme.text)
                        .on_mouse_down_out(cx.listener(|this, event: &MouseDownEvent, _, cx| {
                            this.dismissed_at =
                                (event.button == MouseButton::Left).then_some(event.position);
                            this.dismiss(cx)
                        }))
                        .children(options),
                ),
            )
            .with_priority(1)
        });
        div().flex_none().child(button).children(menu)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interface::theme::SystemColors;
    use crate::presentation::PlanTint;

    const CONTRAST: SystemColors = SystemColors {
        window: 0x000000,
        window_text: 0xffffff,
        highlight: 0x1aebff,
        highlight_text: 0x202020,
        gray_text: 0x3ff23f,
    };

    fn themes() -> [Theme; 3] {
        [Theme::light(), Theme::dark(), Theme::contrast(CONTRAST)]
    }

    fn mark(tint: PlanTint) -> PlanMark {
        PlanMark {
            tint,
            initials: "H".into(),
        }
    }

    #[test]
    fn disabled_buttons_keep_their_name_in_placeholder_text() {
        for theme in themes() {
            for style in [
                ButtonStyle::Primary,
                ButtonStyle::Outlined,
                ButtonStyle::Chosen,
                ButtonStyle::Subtle,
            ] {
                let colors = button_colors(style, true, &theme);
                assert_eq!(colors.text, theme.text_placeholder, "{style:?}");
                assert_eq!(colors.background, transparent_black(), "{style:?}");
                assert_eq!(colors.hover_background, colors.background, "{style:?}");
            }
            assert_eq!(
                button_colors(ButtonStyle::Primary, true, &theme).border,
                theme.border
            );
        }
    }

    #[test]
    fn high_contrast_controls_pair_only_guaranteed_colors() {
        let t = Theme::contrast(CONTRAST);
        let guaranteed = [
            (t.text, t.surface),
            (t.text, transparent_black()),
            (t.on_control, t.control),
            (t.surface, t.text),
        ];
        for style in [
            ButtonStyle::Primary,
            ButtonStyle::Outlined,
            ButtonStyle::Chosen,
            ButtonStyle::Subtle,
        ] {
            let colors = button_colors(style, false, &t);
            for background in [
                colors.background,
                colors.hover_background,
                colors.pressed_background,
            ] {
                assert!(guaranteed.contains(&(colors.text, background)), "{style:?}");
            }
        }
        for on in [true, false] {
            let colors = switch_colors(on, true, &t);
            assert!(guaranteed.contains(&(colors.knob, colors.track)), "{on}");
        }
        for badge in [
            Badge::Applied,
            Badge::Open,
            Badge::Suspended,
            Badge::Refused,
        ] {
            let colors = badge_colors(badge, Some(&mark(PlanTint::High)), &t);
            assert!(
                guaranteed.contains(&(colors.text, colors.background)),
                "{badge:?}"
            );
            assert_eq!(colors.border, t.border, "{badge:?}");
        }
        for kind in [
            MessageKind::Info,
            MessageKind::Success,
            MessageKind::Warning,
            MessageKind::Error,
        ] {
            let colors = message_colors(kind, &t);
            assert_eq!(
                (colors.text, colors.background),
                (t.text, t.surface),
                "{kind:?}"
            );
        }
    }

    #[test]
    fn the_focus_ring_is_parted_from_the_control_by_its_backdrop() {
        for theme in themes() {
            let ring = FocusRing::of(&theme);
            assert_eq!(ring.gap, theme.surface);
            assert_ne!(ring.color, ring.gap);
            let page = FocusRing::on(&theme, Some(theme.background));
            assert_eq!(page.gap, theme.background);
        }
    }

    #[test]
    fn the_applied_badge_takes_the_color_of_its_plan() {
        for theme in themes() {
            let applied = badge_colors(Badge::Applied, Some(&mark(PlanTint::Ultimate)), &theme);
            assert_eq!(applied.background, theme.plan(PlanTint::Ultimate));
            assert_eq!(applied.text, theme.on_plan);
        }
    }

    #[test]
    fn a_closed_choice_opens_on_the_selection_and_reports_only_changes() {
        let mut choice = Choice::new(3, Some(1));
        assert_eq!(choice.confirm(), None);
        assert!(choice.is_open());
        assert_eq!(choice.highlighted(), 1);
        choice.step(true);
        choice.step(true);
        assert_eq!(choice.highlighted(), 2);
        assert_eq!(choice.confirm(), Some(2));
        assert!(!choice.is_open());
        choice.toggle();
        assert_eq!(choice.confirm(), None, "the same option is no change");
        choice.step(false);
        assert!(choice.is_open());
        choice.step(false);
        choice.step(false);
        choice.step(false);
        assert_eq!(choice.highlighted(), 0);
        choice.dismiss();
        assert_eq!(choice.selected(), Some(2));
    }

    #[test]
    fn an_unknown_or_empty_choice_stays_closed_and_unselected() {
        let mut empty = Choice::new(0, Some(0));
        assert_eq!(empty.selected(), None);
        empty.toggle();
        assert!(!empty.is_open());
        assert_eq!(empty.choose(0), None);
        let mut missing = Choice::new(2, Some(5));
        assert_eq!(missing.selected(), None);
        missing.step(true);
        assert_eq!(missing.highlighted(), 0);
        assert_eq!(missing.choose(1), Some(1));
    }
}
