//! Jetons de l'identité **Aiguillage** (D19 de `research.md`) : couleurs, typographie et tailles de
//! `specs/001-app-power-profiles/design/README.md`. Les couleurs vives sont réservées aux plans,
//! sauf l'ocre de la suspension et le rouge des erreurs ; les contrôles et le focus sont neutres.
//! Le mécanisme (échelle du texte, variantes, ombres) vient de Bientôt (licence MIT).

use std::borrow::Cow;

use gpui::{
    App, BoxShadow, FontWeight, Global, Hsla, Pixels, Rems, Styled, Window, WindowAppearance, hsla,
    point, px, rgba,
};

use crate::presentation::PlanTint;

pub const FONT_FAMILY: &str = "Barlow";
pub const CONDENSED_FONT_FAMILY: &str = "Barlow Semi Condensed";

/// Les graisses que portent les styles de [`text`].
/// DirectWrite range une fonte « Semi Condensed » sous la famille Barlow, en largeur réduite, que
/// GPUI ne sait pas demander : la table OS/2 de la nôtre annonce une largeur normale et une
/// famille complète.
const FONTS: [&[u8]; 5] = [
    include_bytes!("../../assets/fonts/Barlow-Regular.ttf"),
    include_bytes!("../../assets/fonts/Barlow-Medium.ttf"),
    include_bytes!("../../assets/fonts/Barlow-SemiBold.ttf"),
    include_bytes!("../../assets/fonts/Barlow-Bold.ttf"),
    include_bytes!("../../assets/fonts/BarlowSemiCondensed-SemiBold.ttf"),
];

/// Charge les polices embarquées : l'interface ne dépend pas des polices installées.
pub fn load_fonts(cx: &App) -> gpui::Result<()> {
    cx.text_system()
        .add_fonts(FONTS.iter().map(|font| Cow::Borrowed(*font)).collect())
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowLayer {
    pub y: f32,
    pub blur: f32,
    pub alpha: f32,
}

const fn layer(y: f32, blur: f32, alpha: f32) -> ShadowLayer {
    ShadowLayer { y, blur, alpha }
}

/// Couleurs système d'un thème de contraste Windows, en `0xRRGGBB`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemColors {
    pub window: u32,
    pub window_text: u32,
    pub highlight: u32,
    pub highlight_text: u32,
    pub gray_text: u32,
}

/// Les couleurs du thème de contraste Windows actif, posées par l'application à chaque
/// changement des préférences ; `None` hors contraste élevé.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HighContrast(pub Option<SystemColors>);

impl Global for HighContrast {}

/// Le réglage Windows « Taille du texte », de 100 à 225 %. GPUI l'ignore : la fenêtre en tire
/// la taille du rem, dont dépendent les styles de [`text`] et les contrôles qui portent du texte.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextScale(f32);

impl TextScale {
    pub const NONE: Self = Self(1.);

    /// `TextScaleFactor` en pour cent ; hors des valeurs de Windows, il est ramené à ses bornes.
    pub fn from_percent(percent: u32) -> Self {
        Self(percent.clamp(100, 225) as f32 / 100.)
    }

    pub fn rem_size(self) -> Pixels {
        REM * self.0
    }

    pub fn of(cx: &App) -> Self {
        cx.try_global::<Self>().copied().unwrap_or(Self::NONE)
    }
}

impl Global for TextScale {}

/// Le rem de GPUI à 100 % : les jetons en pixels du design system s'y convertissent.
pub const REM: Pixels = px(16.);

/// Un jeton en pixels du design system, qui suit la taille du texte.
pub const fn rem(pixels: f32) -> Rems {
    Rems(pixels / 16.)
}

/// Apparence imposée à toutes les fenêtres au lieu de celle de Windows : sert aux captures
/// hors écran, où le système n'en fournit pas.
pub struct ForcedAppearance(pub WindowAppearance);

impl Global for ForcedAppearance {}

#[cfg(windows)]
impl From<crate::windows::preferences::SystemPalette> for SystemColors {
    fn from(palette: crate::windows::preferences::SystemPalette) -> Self {
        let hex = |rgb: crate::windows::preferences::Rgb| {
            u32::from(rgb.red) << 16 | u32::from(rgb.green) << 8 | u32::from(rgb.blue)
        };
        Self {
            window: hex(palette.window),
            window_text: hex(palette.window_text),
            highlight: hex(palette.highlight),
            highlight_text: hex(palette.highlight_text),
            gray_text: hex(palette.gray_text),
        }
    }
}

/// Une variante du thème.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    pub title_bar: Hsla,
    pub title_bar_text: Hsla,
    /// Onglets au repos, **Commandes** et boutons de fenêtre.
    pub title_bar_muted: Hsla,
    pub title_bar_outline: Hsla,
    pub title_bar_hover: Hsla,
    /// La boucle du « P » de l'application.
    pub logo: Hsla,
    /// Le fond de la page.
    pub background: Hsla,
    /// Cartes, champs, barre d'état et surfaces élevées.
    pub surface: Hsla,
    /// Le contour des contrôles.
    pub border: Hsla,
    /// Le filet qui borde les cartes et sépare les lignes.
    pub border_variant: Hsla,
    pub border_focused: Hsla,
    /// Survol d'un élément au repos : un élément choisi garde `element_active`.
    pub element_hover: Hsla,
    pub element_active: Hsla,
    pub text: Hsla,
    pub text_muted: Hsla,
    /// Texte d'invite ou d'un contrôle indisponible.
    pub text_placeholder: Hsla,
    /// Texte posé sur `element_active` : `text`, sauf en contraste élevé.
    pub text_on_active: Hsla,
    pub text_muted_on_active: Hsla,
    /// Contrôle activé ou coché.
    pub control: Hsla,
    /// Fond du bouton principal.
    pub primary: Hsla,
    pub primary_hover: Hsla,
    /// Posé sur `control` ou `primary`.
    pub on_control: Hsla,
    pub selection: Hsla,
    /// Une voie que le trajet n'emprunte pas, et le glyphe d'un contrôle indisponible.
    pub untaken: Hsla,
    /// Dans l'ordre de [`PlanTint`].
    pub plans: [Hsla; 6],
    /// L'initiale ou le texte posé sur une couleur de plan.
    pub on_plan: Hsla,
    pub warning: Hsla,
    pub warning_background: Hsla,
    pub error: Hsla,
    pub error_background: Hsla,
    pub scrim: Hsla,
    /// Fond du bouton Fermer survolé, rouge de Windows.
    pub close_hover: Hsla,
    pub close_hover_text: Hsla,
    /// Thème de contraste Windows : l'état reste porté par l'icône et le mot.
    pub high_contrast: bool,
    pub elevation_elevated: [ShadowLayer; 2],
    pub elevation_modal: [ShadowLayer; 3],
}

fn color(hex: u32) -> Hsla {
    rgba(hex).into()
}

fn opaque(rgb: u32) -> Hsla {
    color((rgb << 8) | 0xff)
}

impl Theme {
    /// La variante que demande Windows, remplacée par ses couleurs en contraste élevé.
    pub fn current(appearance: WindowAppearance, high_contrast: Option<SystemColors>) -> Self {
        match (high_contrast, appearance) {
            (Some(colors), _) => Self::contrast(colors),
            (None, WindowAppearance::Dark | WindowAppearance::VibrantDark) => Self::dark(),
            (None, WindowAppearance::Light | WindowAppearance::VibrantLight) => Self::light(),
        }
    }

    /// La variante de `window`, avec les couleurs de [`HighContrast`].
    pub fn of(window: &Window, cx: &App) -> Self {
        Self::current(
            cx.try_global::<ForcedAppearance>()
                .map_or(window.appearance(), |forced| forced.0),
            cx.try_global::<HighContrast>()
                .and_then(|contrast| contrast.0),
        )
    }

    /// La variante pour les préférences lues dans Windows.
    #[cfg(windows)]
    pub fn from_preferences(
        appearance: WindowAppearance,
        preferences: &crate::windows::preferences::UiPreferences,
    ) -> Self {
        Self::current(
            appearance,
            preferences
                .high_contrast
                .then(|| preferences.palette.into()),
        )
    }

    pub fn dark() -> Self {
        let text = opaque(0xeef3f9);
        let muted = opaque(0xa9b9cd);
        Self {
            title_bar: opaque(0x081424),
            title_bar_text: opaque(0xffffff),
            title_bar_muted: muted,
            title_bar_outline: opaque(0x7489a5),
            title_bar_hover: opaque(0x14273f),
            logo: opaque(0xff5c92),
            background: opaque(0x0d1c30),
            surface: opaque(0x14273f),
            border: opaque(0x7489a5),
            border_variant: opaque(0x294260),
            border_focused: text,
            element_hover: opaque(0x1c334f),
            element_active: opaque(0x1c334f),
            text,
            text_muted: muted,
            text_placeholder: muted,
            text_on_active: text,
            text_muted_on_active: muted,
            control: text,
            primary: text,
            primary_hover: opaque(0xffffff),
            on_control: opaque(0x0d1c30),
            selection: opaque(0x314863),
            untaken: opaque(0x314863),
            plans: [0x6aa5ff, 0xff6c9b, 0xbb94ff, 0x4cc38a, 0x4fc7d6, 0xb9c65a].map(opaque),
            on_plan: opaque(0x0d1c30),
            warning: opaque(0xffc163),
            warning_background: opaque(0x3a2c14),
            error: opaque(0xff9a8f),
            error_background: opaque(0x3d1f20),
            scrim: color(0x0000008c),
            close_hover: opaque(0xc42b1c),
            close_hover_text: opaque(0xffffff),
            high_contrast: false,
            elevation_elevated: [layer(2., 6., 0.3), layer(8., 24., 0.3)],
            elevation_modal: [
                layer(2., 6., 0.3),
                layer(12., 32., 0.35),
                layer(24., 64., 0.3),
            ],
        }
    }

    pub fn light() -> Self {
        let text = opaque(0x0f2340);
        let muted = opaque(0x4a5c76);
        Self {
            title_bar: opaque(0x0f2a4a),
            title_bar_text: opaque(0xffffff),
            title_bar_muted: opaque(0xb9c7d8),
            title_bar_outline: opaque(0x7489a5),
            title_bar_hover: opaque(0x1f3d61),
            logo: opaque(0xff5c92),
            background: opaque(0xf1f4f7),
            surface: opaque(0xffffff),
            border: opaque(0x7c8ca3),
            border_variant: opaque(0xd3dbe5),
            border_focused: text,
            element_hover: opaque(0xe6ebf1),
            element_active: opaque(0xe6ebf1),
            text,
            text_muted: muted,
            text_placeholder: muted,
            text_on_active: text,
            text_muted_on_active: muted,
            control: text,
            primary: opaque(0x0f2a4a),
            primary_hover: opaque(0x1f3d61),
            on_control: opaque(0xffffff),
            selection: opaque(0xc9d2de),
            untaken: opaque(0xc9d2de),
            plans: [0x1c5fc4, 0xcf1b5b, 0x7439bf, 0x17794b, 0x0b7180, 0x5e6a14].map(opaque),
            on_plan: opaque(0xffffff),
            warning: opaque(0x8a5200),
            warning_background: opaque(0xfef3dd),
            error: opaque(0xb3261e),
            error_background: opaque(0xfde9e7),
            scrim: color(0x0814248c),
            close_hover: opaque(0xc42b1c),
            close_hover_text: opaque(0xffffff),
            high_contrast: false,
            elevation_elevated: [layer(2., 6., 0.1), layer(8., 24., 0.12)],
            elevation_modal: [
                layer(2., 6., 0.1),
                layer(12., 32., 0.16),
                layer(24., 64., 0.16),
            ],
        }
    }

    /// Jetons remplacés par les couleurs système, sans ombre ni voile teinté. Seules les paires
    /// garanties par Windows sont utilisées : WindowText, GrayText et Highlight sur Window,
    /// HighlightText sur Highlight. Le survol reste plat. Le focus porte l'anneau Highlight. Les
    /// plans se lisent à leur initiale et à la coupure entre deux voies.
    pub fn contrast(colors: SystemColors) -> Self {
        let window = opaque(colors.window);
        let text = opaque(colors.window_text);
        let highlight = opaque(colors.highlight);
        let highlight_text = opaque(colors.highlight_text);
        let gray_text = opaque(colors.gray_text);
        Self {
            title_bar: window,
            title_bar_text: text,
            title_bar_muted: text,
            title_bar_outline: text,
            title_bar_hover: window,
            logo: text,
            background: window,
            surface: window,
            border: text,
            border_variant: text,
            border_focused: highlight,
            element_hover: window,
            element_active: highlight,
            text,
            text_muted: text,
            text_placeholder: gray_text,
            text_on_active: highlight_text,
            text_muted_on_active: highlight_text,
            control: highlight,
            primary: highlight,
            primary_hover: highlight,
            on_control: highlight_text,
            selection: window,
            untaken: gray_text,
            plans: [text; 6],
            on_plan: window,
            warning: text,
            warning_background: window,
            error: text,
            error_background: window,
            scrim: hsla(0., 0., 0., 0.),
            close_hover: highlight,
            close_hover_text: highlight_text,
            high_contrast: true,
            elevation_elevated: [layer(0., 0., 0.); 2],
            elevation_modal: [layer(0., 0., 0.); 3],
        }
    }

    pub fn plan(&self, tint: PlanTint) -> Hsla {
        self.plans[tint as usize]
    }

    /// La suite du trajet, à venir : la couleur de la voie, atténuée sur le fond de la page.
    pub fn upcoming(&self, line: Hsla) -> Hsla {
        if self.high_contrast {
            line
        } else {
            self.background.blend(line.opacity(0.5))
        }
    }

    pub fn shadow_elevated(&self) -> Vec<BoxShadow> {
        shadow(&self.elevation_elevated)
    }

    pub fn shadow_modal(&self) -> Vec<BoxShadow> {
        shadow(&self.elevation_modal)
    }
}

fn shadow(layers: &[ShadowLayer]) -> Vec<BoxShadow> {
    layers
        .iter()
        .filter(|layer| layer.alpha > 0.)
        .map(|layer| BoxShadow {
            color: hsla(0., 0., 0., layer.alpha),
            offset: point(px(0.), px(layer.y)),
            blur_radius: px(layer.blur),
            spread_radius: px(0.),
            inset: false,
        })
        .collect()
}

/// Couleurs des icônes de notification et de l'application, identiques dans les deux thèmes
/// (`design/aiguillage/icones/`).
pub mod icon {
    pub const NAVY: u32 = 0x0f2a4a;
    pub const OUTLINE: u32 = 0x8fa9cb;
    pub const PINK: u32 = 0xff5c92;
    pub const WHITE: u32 = 0xffffff;
    /// Aucun plan de logiciel appliqué.
    pub const SLATE: u32 = 0x51647e;
    /// Automatisation suspendue par un choix fait dans Windows.
    pub const AMBER: u32 = 0xffb73d;
    /// Action nécessaire.
    pub const RED: u32 = 0xb3261e;
}

pub mod spacing {
    use gpui::{Pixels, px};

    pub const BASE_02: Pixels = px(2.);
    pub const BASE_04: Pixels = px(4.);
    pub const BASE_06: Pixels = px(6.);
    pub const BASE_08: Pixels = px(8.);
    pub const BASE_12: Pixels = px(12.);
    pub const BASE_16: Pixels = px(16.);
    pub const BASE_20: Pixels = px(20.);
    pub const BASE_24: Pixels = px(24.);
    pub const BASE_32: Pixels = px(32.);
    pub const BASE_48: Pixels = px(48.);
}

pub mod radius {
    use gpui::{Pixels, px};

    pub const SM: Pixels = px(4.);
    pub const MD: Pixels = px(6.);
    pub const LG: Pixels = px(10.);
    pub const XL: Pixels = px(12.);
}

pub mod size {
    use gpui::{Pixels, Rems, px};

    use super::rem;

    pub const BUTTON: Rems = rem(34.);
    /// Un champ ou une liste déroulante.
    pub const FIELD: Rems = rem(36.);
    pub const ICON_BUTTON: Rems = rem(32.);
    pub const ICON_XS: Pixels = px(12.);
    pub const ICON_SM: Pixels = px(14.);
    pub const ICON_MD: Pixels = px(16.);
    pub const TITLEBAR_HEIGHT: Rems = rem(44.);
    /// Les onglets, sous la barre de titre d'une fenêtre étroite.
    pub const TABS_HEIGHT: Rems = rem(40.);
    pub const STATUSBAR_HEIGHT: Rems = rem(37.);
    pub const FOCUS_RING: Pixels = px(2.);
    pub const KEY_CAP: Rems = rem(18.);
    pub const BADGE: Rems = rem(20.);
    pub const WINDOW_CONTROL_WIDTH: Pixels = px(44.);
    pub const PALETTE_WIDTH: Rems = rem(520.);
    pub const PALETTE_QUERY: Rems = rem(48.);
    pub const PALETTE_HEADING: Rems = rem(24.);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontFamily {
    Sans,
    Condensed,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub family: FontFamily,
    pub size: Rems,
    pub line_height: Rems,
    pub weight: FontWeight,
}

const fn style(family: FontFamily, size: f32, line_height: f32, weight: f32) -> TypeStyle {
    TypeStyle {
        family,
        size: rem(size),
        line_height: rem(line_height),
        weight: FontWeight(weight),
    }
}

pub mod text {
    use super::FontFamily::{Condensed, Sans};
    use super::{TypeStyle, style};

    /// Le plan actif, et le titre d'une page.
    pub const DISPLAY: TypeStyle = style(Sans, 38., 44., 700.);
    pub const DISPLAY_NARROW: TypeStyle = style(Sans, 30., 36., 700.);
    /// Un nom de plan qui ne tient pas à côté des actions.
    pub const DISPLAY_LONG: TypeStyle = style(Sans, 28., 44., 700.);
    pub const TITLE: TypeStyle = style(Sans, 21., 28., 700.);
    pub const SECTION: TypeStyle = style(Sans, 18., 24., 700.);
    /// Le nom d'un logiciel ou d'un réglage.
    pub const NAME: TypeStyle = style(Sans, 16., 21., 600.);
    pub const BODY: TypeStyle = style(Sans, 15., 20., 500.);
    pub const STRONG: TypeStyle = style(Sans, 15., 20., 700.);
    pub const SECONDARY: TypeStyle = style(Sans, 14., 19., 400.);
    /// Boutons, onglets, champs et noms de plan ; un bouton est en 600.
    pub const CONTROL: TypeStyle = style(Sans, 14., 19., 500.);
    /// Chemins, repères du schéma et barre d'état.
    pub const CAPTION: TypeStyle = style(Sans, 13., 18., 400.);
    /// Badges et capuchons de raccourci.
    pub const CAP: TypeStyle = style(Condensed, 12., 20., 600.);
}

pub trait TypeStyled: Styled + Sized {
    fn type_style(self, style: TypeStyle) -> Self {
        match style.family {
            FontFamily::Sans => self.font_family(FONT_FAMILY),
            FontFamily::Condensed => self.font_family(CONDENSED_FONT_FAMILY),
        }
        .text_size(style.size)
        .line_height(style.line_height)
        .font_weight(style.weight)
    }
}

impl<T: Styled> TypeStyled for T {}

#[cfg(test)]
mod tests {
    use super::*;

    const CONTRAST: SystemColors = SystemColors {
        window: 0x000000,
        window_text: 0xffffff,
        highlight: 0x1aebff,
        highlight_text: 0x202020,
        gray_text: 0x3ff23f,
    };

    #[test]
    fn directwrite_finds_the_condensed_font_by_its_own_name() {
        let font = FONTS[4];
        let short = |at: usize| u16::from_be_bytes([font[at], font[at + 1]]);
        let os2 = (0..usize::from(short(4)))
            .map(|table| 12 + 16 * table)
            .find(|record| &font[*record..record + 4] == b"OS/2")
            .map(|record| usize::from(short(record + 8)) << 16 | usize::from(short(record + 10)))
            .unwrap();
        let (width, selection) = (short(os2 + 6), short(os2 + 62));
        assert_eq!((width, selection & 0x100), (5, 0x100));
    }

    #[test]
    fn windows_appearance_picks_the_variant() {
        assert_eq!(Theme::current(WindowAppearance::Dark, None), Theme::dark());
        assert_eq!(
            Theme::current(WindowAppearance::VibrantLight, None),
            Theme::light()
        );
    }

    #[test]
    fn contrast_theme_pairs_only_colors_windows_guarantees() {
        let t = Theme::current(WindowAppearance::Light, Some(CONTRAST));
        assert!(t.high_contrast);
        let [window, text, highlight, highlight_text, gray_text] = [
            CONTRAST.window,
            CONTRAST.window_text,
            CONTRAST.highlight,
            CONTRAST.highlight_text,
            CONTRAST.gray_text,
        ]
        .map(opaque);
        let guaranteed = [
            (text, window),
            (gray_text, window),
            (highlight, window),
            (highlight_text, highlight),
        ];
        let surfaces = [
            t.title_bar,
            t.title_bar_hover,
            t.background,
            t.surface,
            t.element_hover,
            t.selection,
            t.warning_background,
            t.error_background,
        ];
        let mut pairs = Vec::new();
        for surface in surfaces {
            for foreground in [
                t.title_bar_text,
                t.title_bar_muted,
                t.title_bar_outline,
                t.border,
                t.border_variant,
                t.border_focused,
                t.text,
                t.text_muted,
                t.text_placeholder,
                t.untaken,
                t.control,
                t.warning,
                t.error,
                t.plan(PlanTint::High),
                t.upcoming(t.plan(PlanTint::CustomTwo)),
            ] {
                pairs.push((foreground, surface));
            }
        }
        for foreground in [t.text_on_active, t.text_muted_on_active] {
            pairs.push((foreground, t.element_active));
        }
        for fill in [t.control, t.primary, t.primary_hover] {
            pairs.push((t.on_control, fill));
        }
        // Un plan écrit sur sa couleur inverse la paire garantie WindowText sur Window.
        assert_eq!((t.on_plan, t.plan(PlanTint::Normal)), (window, text));
        pairs.push((t.close_hover_text, t.close_hover));
        for pair in pairs {
            assert!(guaranteed.contains(&pair), "{pair:?}");
        }
        assert_eq!(t.scrim.a, 0.);
        assert!(t.shadow_modal().is_empty());
        assert!(t.shadow_elevated().is_empty());
    }

    fn contrast_ratio(foreground: Hsla, background: Hsla) -> f32 {
        let luminance = |color: Hsla| {
            let rgb = color.to_rgb();
            let channel = |c: f32| {
                if c <= 0.04045 {
                    c / 12.92
                } else {
                    ((c + 0.055) / 1.055).powf(2.4)
                }
            };
            0.2126 * channel(rgb.r) + 0.7152 * channel(rgb.g) + 0.0722 * channel(rgb.b)
        };
        let (a, b) = (luminance(foreground), luminance(background));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn close_glyph_stays_visible_on_its_hover_background() {
        for theme in [Theme::light(), Theme::dark()] {
            assert!(contrast_ratio(theme.close_hover_text, theme.close_hover) >= 4.5);
        }
    }

    #[test]
    fn every_text_and_control_reaches_its_contrast() {
        for t in [Theme::light(), Theme::dark()] {
            for ground in [t.background, t.surface, t.element_active] {
                for ink in [t.text, t.text_muted, t.warning, t.error] {
                    assert!(contrast_ratio(ink, ground) >= 4.5, "{ink:?} sur {ground:?}");
                }
                for (index, plan) in t.plans.into_iter().enumerate() {
                    assert!(contrast_ratio(plan, ground) >= 3., "plan {index}");
                }
            }
            for ground in [t.background, t.surface] {
                assert!(contrast_ratio(t.border, ground) >= 3.);
            }
            for plan in t.plans {
                assert!(contrast_ratio(t.on_plan, plan) >= 4.5, "{plan:?}");
            }
            for (ink, ground) in [
                (t.title_bar_text, t.title_bar),
                (t.title_bar_muted, t.title_bar),
                (t.title_bar_muted, t.title_bar_hover),
                (t.on_control, t.primary),
                (t.on_control, t.primary_hover),
                (t.on_control, t.control),
                (t.warning, t.warning_background),
                (t.error, t.error_background),
                (t.text, t.error_background),
                (t.text, t.selection),
            ] {
                assert!(contrast_ratio(ink, ground) >= 4.5, "{ink:?} sur {ground:?}");
            }
        }
    }

    #[test]
    fn upcoming_lines_fade_onto_the_page() {
        let light = Theme::light();
        let faded = light.upcoming(light.plan(PlanTint::High)).to_rgb();
        for (channel, value) in [faded.r, faded.g, faded.b]
            .into_iter()
            .zip([0xe0, 0x88, 0xa9])
        {
            assert!((channel * 255. - value as f32).abs() < 1.5, "{faded:?}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn system_palette_converts_to_theme_colors() {
        use crate::windows::preferences::{Rgb, SystemPalette};
        let rgb = |red, green, blue| Rgb { red, green, blue };
        let palette = SystemPalette {
            window: rgb(0, 0, 0),
            window_text: rgb(0xff, 0xff, 0xff),
            highlight: rgb(0x1a, 0xeb, 0xff),
            highlight_text: rgb(0x11, 0x22, 0x33),
            gray_text: rgb(0x3f, 0xf2, 0x3f),
        };
        assert_eq!(
            SystemColors::from(palette),
            SystemColors {
                window: 0x000000,
                window_text: 0xffffff,
                highlight: 0x1aebff,
                highlight_text: 0x112233,
                gray_text: 0x3ff23f,
            }
        );
    }

    #[test]
    fn text_scale_follows_windows_text_size_within_its_bounds() {
        let rem = |percent| TextScale::from_percent(percent).rem_size();
        assert_eq!(TextScale::NONE.rem_size(), px(16.));
        assert_eq!(rem(100), px(16.));
        assert_eq!(rem(150), px(24.));
        assert_eq!(rem(200), px(32.));
        assert_eq!(rem(225), px(36.));
        assert_eq!(rem(0), px(16.));
        assert_eq!(rem(500), px(36.));
    }

    #[test]
    fn text_styles_keep_their_sizes_at_100_percent() {
        let at = |style: TypeStyle, percent| {
            let rem = TextScale::from_percent(percent).rem_size();
            (style.size.to_pixels(rem), style.line_height.to_pixels(rem))
        };
        assert_eq!(at(text::DISPLAY, 100), (px(38.), px(44.)));
        assert_eq!(at(text::BODY, 100), (px(15.), px(20.)));
        assert_eq!(at(text::CAP, 100), (px(12.), px(20.)));
        assert_eq!(at(text::BODY, 200), (px(30.), px(40.)));
        assert_eq!(at(text::SECTION, 150), (px(27.), px(36.)));
    }

    #[test]
    fn controls_that_carry_text_grow_with_it_and_icons_do_not() {
        for percent in [100, 125, 150, 200, 225] {
            let rem = TextScale::from_percent(percent).rem_size();
            let scale = percent as f32 / 100.;
            assert_eq!(size::BUTTON.to_pixels(rem), px(34. * scale));
            assert_eq!(size::TITLEBAR_HEIGHT.to_pixels(rem), px(44. * scale));
            for (control, style) in [
                (size::BUTTON, text::BODY),
                (size::FIELD, text::BODY),
                (size::STATUSBAR_HEIGHT, text::SECONDARY),
                (size::PALETTE_HEADING, text::SECONDARY),
                (size::PALETTE_QUERY, text::BODY),
            ] {
                assert!(control.to_pixels(rem) > style.line_height.to_pixels(rem));
            }
        }
        assert_eq!(size::ICON_MD, px(16.));
    }

    #[test]
    fn opaque_keeps_rgb_and_sets_full_alpha() {
        assert_eq!(opaque(0x1c5fc4), color(0x1c5fc4ff));
    }
}
