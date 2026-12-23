//! Icône de la zone de notification : état, infobulle, menu natif de `tray-icon` et `muda`, et
//! notification du premier masquage. Le modèle ne dépend pas de Windows ; [`Tray`] l'affiche.

use crate::interface::{icon, strings};
use crate::presentation::{Automation, Badge, UiDisplayModel};

/// Forme et couleur de l'icône.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayIconState {
    /// Plan d'un logiciel appliqué.
    Applied,
    /// Aucun plan de logiciel appliqué.
    Idle,
    /// Automatisation suspendue par un choix fait dans Windows.
    Suspended,
    /// Action nécessaire.
    ActionNeeded,
}

impl TrayIconState {
    pub fn drawing(self) -> &'static [icon::Layer] {
        match self {
            Self::Applied => icon::APPLIED,
            Self::Idle => icon::IDLE,
            Self::Suspended => icon::SUSPENDED,
            Self::ActionNeeded => icon::ACTION_NEEDED,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrayModel {
    pub icon: TrayIconState,
    pub tooltip: String,
    /// Première ligne du menu, inactive.
    pub status: String,
    /// Le menu propose **Reprendre** au lieu de **Mettre en pause**.
    pub paused: bool,
    /// Sans contrôle, **Mettre en pause** ou **Reprendre** est grisé : il remplacerait le
    /// refus par une autre erreur.
    pub can_pause: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    Open,
    Pause,
    Resume,
    Quit,
}

/// Une infobulle Windows tient en 127 unités UTF-16.
const TOOLTIP_UNITS: usize = 127;

pub fn model(display: &UiDisplayModel) -> TrayModel {
    let icon = if display.has_lasting_error() {
        TrayIconState::ActionNeeded
    } else if display.automation == Automation::Suspended {
        TrayIconState::Suspended
    } else if display
        .rules
        .iter()
        .any(|rule| rule.badge == Some(Badge::Applied))
    {
        TrayIconState::Applied
    } else {
        TrayIconState::Idle
    };
    TrayModel {
        icon,
        tooltip: truncate_utf16(
            &strings::tray_tooltip(&display.observed_plan, &display.status),
            TOOLTIP_UNITS,
        ),
        status: display.status.clone(),
        paused: display.paused,
        can_pause: !display.read_only,
    }
}

/// Coupe `text` à `units` unités UTF-16 au plus, points de suspension compris.
fn truncate_utf16(text: &str, units: usize) -> String {
    if text.encode_utf16().count() <= units {
        return text.into();
    }
    let mut kept = String::new();
    let mut used = 1;
    for character in text.chars() {
        used += character.len_utf16();
        if used > units {
            break;
        }
        kept.push(character);
    }
    kept.truncate(kept.trim_end().len());
    kept.push('…');
    kept
}

#[cfg(windows)]
pub use native::Tray;

#[cfg(windows)]
mod native {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex, Once, PoisonError};

    use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{
        NIF_INFO, NIIF_RESPECT_QUIET_TIME, NIM_MODIFY, NOTIFYICONDATAW, Shell_NotifyIconW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSMICON};

    use super::{TrayCommand, TrayIconState, TrayModel};
    use crate::interface::{icon::rgba, strings};

    /// L'icône et son menu, sur le thread qui pompe les messages Windows. Les commandes
    /// arrivent par `on_command`, appelé depuis ce thread.
    pub struct Tray {
        icon: TrayIcon,
        /// Identifie la route de cette icône.
        open: MenuId,
        status: MenuItem,
        toggle: MenuItem,
        paused: Arc<AtomicBool>,
        shown: TrayModel,
        hidden_explained: bool,
    }

    impl Tray {
        pub fn new(
            model: TrayModel,
            on_command: impl Fn(TrayCommand) + Send + Sync + 'static,
        ) -> Result<Self, String> {
            let status = MenuItem::new(menu_text(&model.status), false, None);
            let open = MenuItem::new(strings::TRAY_OPEN, true, None);
            let toggle = MenuItem::new(toggle_label(model.paused), model.can_pause, None);
            let quit = MenuItem::new(strings::TRAY_QUIT, true, None);
            let menu = Menu::new();
            menu.append_items(&[
                &status,
                &PredefinedMenuItem::separator(),
                &open,
                &toggle,
                &PredefinedMenuItem::separator(),
                &quit,
            ])
            .map_err(|error| error.to_string())?;

            let icon = TrayIconBuilder::new()
                .with_tooltip(&model.tooltip)
                .with_icon(icon(model.icon)?)
                .with_menu(Box::new(menu))
                .with_menu_on_left_click(false)
                .build()
                .map_err(|error| error.to_string())?;

            let paused = Arc::new(AtomicBool::new(model.paused));
            route_events(Route {
                open: open.id().clone(),
                toggle: toggle.id().clone(),
                quit: quit.id().clone(),
                paused: Arc::clone(&paused),
                on_command: Arc::new(on_command),
            });
            Ok(Self {
                icon,
                open: open.id().clone(),
                status,
                toggle,
                paused,
                shown: model,
                hidden_explained: false,
            })
        }

        /// Ne touche que ce qui a changé depuis le dernier modèle affiché.
        pub fn update(&mut self, model: TrayModel) -> Result<(), String> {
            if model.icon != self.shown.icon {
                self.icon
                    .set_icon(Some(icon(model.icon)?))
                    .map_err(|error| error.to_string())?;
            }
            if model.tooltip != self.shown.tooltip {
                self.icon
                    .set_tooltip(Some(&model.tooltip))
                    .map_err(|error| error.to_string())?;
            }
            if model.status != self.shown.status {
                self.status.set_text(menu_text(&model.status));
            }
            if model.paused != self.shown.paused {
                self.toggle.set_text(toggle_label(model.paused));
                self.paused.store(model.paused, Ordering::Relaxed);
            }
            if model.can_pause != self.shown.can_pause {
                self.toggle.set_enabled(model.can_pause);
            }
            self.shown = model;
            Ok(())
        }

        /// Au premier masquage de la fenêtre, explique que PowerPlanSync reste ouvert. Les
        /// masquages suivants ne notifient plus.
        pub fn explain_hidden(&mut self) -> Result<(), String> {
            if self.hidden_explained {
                return Ok(());
            }
            self.balloon(strings::HIDDEN_TITLE, strings::HIDDEN_BODY)?;
            self.hidden_explained = true;
            Ok(())
        }

        /// Le processus de fenêtre a été perdu : le suivi continue, l'icône la rouvre.
        pub fn explain_lost(&mut self) -> Result<(), String> {
            self.balloon(strings::WINDOW_LOST_TITLE, strings::WINDOW_LOST_BODY)
        }

        fn balloon(&self, title: &str, body: &str) -> Result<(), String> {
            let mut balloon = NOTIFYICONDATAW {
                cbSize: size_of::<NOTIFYICONDATAW>() as u32,
                hWnd: HWND(self.icon.window_handle() as _),
                uFlags: NIF_INFO,
                dwInfoFlags: NIIF_RESPECT_QUIET_TIME,
                ..Default::default()
            };
            copy_wide(&mut balloon.szInfoTitle, title);
            copy_wide(&mut balloon.szInfo, body);
            // `tray-icon` ne publie pas l'identifiant de l'icône dans sa fenêtre. Chaque icône a
            // sa propre fenêtre, qui n'en porte qu'un : seul le bon est accepté.
            for id in 1..=64 {
                balloon.uID = id;
                if unsafe { Shell_NotifyIconW(NIM_MODIFY, &balloon) }.as_bool() {
                    return Ok(());
                }
            }
            Err("la notification de la zone de notification a été refusée".into())
        }
    }

    impl Drop for Tray {
        fn drop(&mut self) {
            let mut route = ROUTE.lock().unwrap_or_else(PoisonError::into_inner);
            if route.as_ref().is_some_and(|route| route.open == self.open) {
                *route = None;
            }
        }
    }

    /// Destination des événements de l'icône vivante.
    struct Route {
        open: MenuId,
        toggle: MenuId,
        quit: MenuId,
        /// Suit le libellé affiché : **Reprendre** quand il est vrai.
        paused: Arc<AtomicBool>,
        on_command: Arc<dyn Fn(TrayCommand) + Send + Sync>,
    }

    static ROUTE: Mutex<Option<Route>> = Mutex::new(None);

    /// `tray-icon` n'accepte qu'un gestionnaire par processus : les deux gestionnaires sont
    /// posés une fois pour toutes, relaient à la dernière icône créée, et plus à rien après
    /// son `Drop`.
    fn route_events(route: Route) {
        static INSTALL: Once = Once::new();
        INSTALL.call_once(|| {
            MenuEvent::set_event_handler(Some(Arc::new(|event: MenuEvent| {
                let command = {
                    let route = ROUTE.lock().unwrap_or_else(PoisonError::into_inner);
                    let Some(route) = route.as_ref() else { return };
                    let command = if event.id == route.open {
                        TrayCommand::Open
                    } else if event.id == route.toggle {
                        if route.paused.load(Ordering::Relaxed) {
                            TrayCommand::Resume
                        } else {
                            TrayCommand::Pause
                        }
                    } else if event.id == route.quit {
                        TrayCommand::Quit
                    } else {
                        return;
                    };
                    (Arc::clone(&route.on_command), command)
                };
                // Hors du verrou : la commande peut détruire l'icône.
                (command.0)(command.1);
            })));
            TrayIconEvent::set_event_handler(Some(|event| {
                if !matches!(
                    event,
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    }
                ) {
                    return;
                }
                let on_command = ROUTE
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .as_ref()
                    .map(|route| Arc::clone(&route.on_command));
                if let Some(on_command) = on_command {
                    on_command(TrayCommand::Open);
                }
            }));
        });
        *ROUTE.lock().unwrap_or_else(PoisonError::into_inner) = Some(route);
    }

    /// Win32 lit `&` comme marque de raccourci : « Tom & Jerry » doit rester tel quel.
    fn menu_text(text: &str) -> String {
        text.replace('&', "&&")
    }

    fn toggle_label(paused: bool) -> &'static str {
        if paused {
            strings::TRAY_RESUME
        } else {
            strings::TRAY_PAUSE
        }
    }

    /// À la taille des petites icônes de Windows, selon la mise à l'échelle au démarrage.
    fn icon(state: TrayIconState) -> Result<Icon, String> {
        let side = unsafe { GetSystemMetrics(SM_CXSMICON) }.clamp(16, 64) as u32;
        Icon::from_rgba(rgba(state.drawing(), side), side, side).map_err(|error| error.to_string())
    }

    /// Copie `text` terminé par un zéro, coupé si besoin.
    fn copy_wide(target: &mut [u16], text: &str) {
        let last = target.len() - 1;
        for (slot, unit) in target[..last].iter_mut().zip(text.encode_utf16()) {
            *slot = unit;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tooltip_fits_the_windows_limit() {
        let short = "PowerPlanSync · Haute performance\nAutomatisation active";
        assert_eq!(truncate_utf16(short, TOOLTIP_UNITS), short);
        let long = format!("PowerPlanSync · {}\nAutomatisation active", "é".repeat(200));
        let cut = truncate_utf16(&long, TOOLTIP_UNITS);
        assert_eq!(cut.encode_utf16().count(), TOOLTIP_UNITS);
        assert!(cut.ends_with('…'));
        let exact = "a".repeat(TOOLTIP_UNITS);
        assert_eq!(truncate_utf16(&exact, TOOLTIP_UNITS), exact);
        let over = truncate_utf16(&"a".repeat(TOOLTIP_UNITS + 1), TOOLTIP_UNITS);
        assert_eq!(over.encode_utf16().count(), TOOLTIP_UNITS);
        assert!(over.ends_with('…'));
        let emoji = "🎮".repeat(100);
        assert!(truncate_utf16(&emoji, TOOLTIP_UNITS).encode_utf16().count() <= TOOLTIP_UNITS);
    }
}
