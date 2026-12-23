//! La page **Logiciels** : **Plan actif dans Windows**, l'état, les actions et le schéma du trajet,
//! puis le message intégré et la liste **Logiciels associés** (FR-001, FR-006, FR-018,
//! FR-024). Sans contrôle, actions et liste laissent place au seul message (FR-016).

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Font, FontWeight, HighlightStyle,
    Hsla, IntoElement, KeyBinding, ParentElement, Pixels, Rems, Render, Role, ScrollHandle,
    SharedString, Styled, StyledText, Subscription, TextRun, Window, actions, div, prelude::*, px,
};

use crate::game_list::GameSearch;
use crate::interface::first_launch::{self, AddRequested, FirstLaunch};
use crate::interface::messages;
use crate::interface::motion::{self, Entrance};
use crate::interface::reveal::{reveal, scrolling};
use crate::interface::route;
use crate::interface::rule_dialog::AddTab;
use crate::interface::strings;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{
    CONDENSED_FONT_FAMILY, FONT_FAMILY, Theme, TypeStyle, TypeStyled as _, radius, rem, text,
};
use crate::interface::widgets::{
    self, Button, ButtonStyle, FocusRing, Message, MessageKind, ROW_PILL, Switch, Tooltip,
    plan_pill, readable,
};
use crate::interface::window::{is_narrow, needs_action, status_color};
use crate::other_file::OtherFileDisplay;
use crate::presentation::{
    Automation, Badge, Notice, Route, RuleDisplay, UiAction, UiDisplayModel,
};

const PLAN_WIDTH: gpui::Rems = rem(234.);
/// Le coordinateur relève les logiciels ouverts chaque seconde : un changement de plan peut suivre
/// un geste d'autant.
const QUIET: Duration = Duration::from_secs(2);
/// Les stations de la liste : leur colonne, puis leur cercle.
const STATION_COLUMN: gpui::Rems = rem(58.);
const STATION: gpui::Rems = rem(30.);
const STATION_RING: Pixels = px(3.);
const STATION_LINE: Pixels = px(4.);
/// Du haut de la ligne au haut de sa station, au centre des lignes d'un seul niveau.
const STATION_TOP: gpui::Rems = rem(14.);
const ROW_HEIGHT: gpui::Rems = rem(58.);
/// La place des actions à côté du plan actif : deux boutons de front, ou une colonne.
const ACTIONS_WIDTH: gpui::Rems = rem(458.);
const ACTIONS_COLUMN_WIDTH: gpui::Rems = rem(232.);

actions!(software_page, [PreviousRow, NextRow, FirstRow, LastRow]);

const ROW_CONTEXT: &str = "SoftwareRow";

pub fn bind_keys(cx: &mut App) {
    let context = Some(ROW_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("up", PreviousRow, context),
        KeyBinding::new("down", NextRow, context),
        KeyBinding::new("home", FirstRow, context),
        KeyBinding::new("end", LastRow, context),
    ]);
}

/// Les demandes qui ouvrent un dialogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SoftwareEvent {
    /// `keyboard` : pressé à Entrée ou Espace, le dialogue paraît sans animation.
    Add {
        keyboard: bool,
        tab: AddTab,
    },
    Edit(i32),
}

type OnAction = Rc<dyn Fn(UiAction, &mut App)>;

pub struct SoftwarePage {
    model: UiDisplayModel,
    on_action: OnAction,
    /// Le schéma affiché : il reste pendant le délai de grâce et un changement en cours.
    route: Option<Route>,
    /// La station qui prend la déviation quand un logiciel suivi vient de s'ouvrir.
    opening: Entrance,
    /// Le dernier geste ou réglage changé : ce qui le suit ne s'anime pas.
    touched: Rc<Cell<Option<Instant>>>,
    /// « Pour commencer », créé au premier affichage qui en a besoin.
    first_launch: Option<(Entity<FirstLaunch>, Subscription)>,
    focus: HashMap<i32, RowFocus>,
    /// Le logiciel que **Monter** ou **Descendre** vient de déplacer, jusqu'à la liste suivante.
    moving: Option<Move>,
    swap: Option<Swap>,
    heights: Rc<RefCell<HashMap<i32, Pixels>>>,
    pointer_removal: Option<String>,
    removal_entrance: Entrance,
    /// La dernière phrase pour les lecteurs d'écran : déplacement ou retrait.
    announcement: Option<String>,
    /// **Annuler** du message de retrait : la ligne supprimée emporte son bouton, le focus
    /// passe à ce qui permet de la remettre, dès que le message paraît.
    undo_focus: Option<FocusHandle>,
    /// Le logiciel que **Supprimer** vient de retirer : le focus attend son propre message,
    /// pas celui d'un retrait précédent encore affiché.
    focus_undo: Option<String>,
    games: Option<Entity<GameSearch>>,
    other_file_entrance: Entrance,
}

impl EventEmitter<SoftwareEvent> for SoftwarePage {}

impl SoftwarePage {
    pub fn new(model: UiDisplayModel, on_action: impl Fn(UiAction, &mut App) + 'static) -> Self {
        let touched = Rc::new(Cell::new(None));
        let touch = Rc::clone(&touched);
        Self {
            route: model.route.clone(),
            opening: Entrance::at_rest(),
            touched,
            model,
            on_action: Rc::new(move |action, cx: &mut App| {
                // Les logiciels simulés s'ouvrent comme de vrais logiciels.
                if action != UiAction::DemoStart {
                    touch.set(Some(cx.background_executor().now()));
                }
                on_action(action, cx)
            }),
            first_launch: None,
            focus: HashMap::new(),
            moving: None,
            swap: None,
            heights: Rc::default(),
            pointer_removal: None,
            removal_entrance: Entrance::at_rest(),
            announcement: None,
            undo_focus: None,
            focus_undo: None,
            games: None,
            other_file_entrance: Entrance::at_rest(),
        }
    }

    /// Les jeux installés que « Pour commencer » annonce.
    pub fn with_games(mut self, games: Entity<GameSearch>) -> Self {
        self.games = Some(games);
        self
    }

    /// Le message « autre fichier », sauf si celui d'un retrait annulable est affiché.
    fn other_file(&self) -> Option<&OtherFileDisplay> {
        let model = &self.model;
        model
            .other_file
            .as_ref()
            .filter(|_| !model.can_undo() && !model.read_only && !first_launch::shown(model))
    }

    /// Une action de la page passe devant **Remplacer** : **Reprendre** ou celle d'un message.
    fn has_primary_action(&self) -> bool {
        let model = &self.model;
        model.pause_toggle() == Some(UiAction::Resume)
            || chosen_in_windows(model).is_some()
            || model
                .notice
                .as_ref()
                .and_then(messages::content)
                .is_some_and(|content| !content.actions.is_empty())
    }

    pub fn set_model(&mut self, model: UiDisplayModel, cx: &mut Context<Self>) {
        if self.model != model {
            let arrived = model.other_file.as_ref().map(|other| other.id)
                != self.model.other_file.as_ref().map(|other| other.id);
            let now = cx.background_executor().now();
            if configured_differently(&self.model, &model) {
                self.touched.set(Some(now));
            }
            if (self.route.is_none() || !model.route_settling) && self.route != model.route {
                let opened = matches!(self.route, Some(Route::Waiting { next: Some(_), .. }))
                    && matches!(model.route, Some(Route::Cycle { .. }));
                let quiet = self
                    .touched
                    .get()
                    .is_some_and(|touched| now.saturating_duration_since(touched) < QUIET);
                self.opening = if opened && !quiet {
                    Entrance::default()
                } else {
                    Entrance::at_rest()
                };
                self.route = model.route.clone();
            }
            match (&self.model.removed, &model.removed) {
                (_, Some(label)) if model.removed != self.model.removed => {
                    self.announcement = Some(strings::removed(label));
                }
                (Some(label), None) if model.rules.len() > self.model.rules.len() => {
                    self.announcement = Some(strings::restored(label));
                }
                _ => {}
            }
            if model.removed != self.model.removed {
                let pointer = self.pointer_removal.take();
                let message_appears = !self.model.can_undo() && model.can_undo();
                if message_appears {
                    self.removal_entrance = if pointer.is_some() && pointer == model.removed {
                        Entrance::default()
                    } else {
                        Entrance::at_rest()
                    };
                }
            }
            if let Some(Move {
                rule_id,
                by_pointer,
            }) = self.moving
                && order(&model) != order(&self.model)
            {
                self.moving = None;
                self.swap = by_pointer
                    .then(|| Swap::between(&self.model, &model, rule_id, &self.heights.borrow()))
                    .flatten();
                if let Some(line) = move_announcement(&self.model, &model, rule_id) {
                    self.announcement = Some(line);
                }
            }
            if let Some((steps, _)) = &self.first_launch {
                let model = model.clone();
                steps.update(cx, |steps, cx| steps.set_model(model, cx));
            }
            let reported = self.other_file().map(|other| other.id);
            self.model = model;
            let now = self.other_file().map(|other| other.id);
            if now.is_some() && now != reported {
                // Le retrait terminé découvre un message plus ancien, qui ne s'anime pas.
                self.other_file_entrance = if arrived {
                    Entrance::default()
                } else {
                    Entrance::at_rest()
                };
            }
            cx.notify();
        }
    }

    /// La page n'est pas à l'écran : à son retour, le schéma est déjà en place.
    pub fn settle(&mut self) {
        self.opening = Entrance::at_rest();
        self.other_file_entrance = Entrance::at_rest();
    }

    fn first_launch(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<FirstLaunch> {
        if let Some((steps, _)) = &self.first_launch {
            return steps.clone();
        }
        let (model, on_action) = (self.model.clone(), Rc::clone(&self.on_action));
        let games = self.games.clone();
        let steps = cx.new(|cx| FirstLaunch::new(model, on_action, games, window, cx));
        let relay = cx.subscribe(&steps, |_, _, event: &AddRequested, cx| {
            cx.emit(SoftwareEvent::Add {
                keyboard: event.keyboard,
                tab: event.tab,
            })
        });
        self.first_launch = Some((steps.clone(), relay));
        steps
    }

    /// Les actions de la page, la principale en premier. Un message porte les siennes : **Ajouter un
    /// logiciel** lui cède alors ce rôle.
    fn actions(&self, theme: &Theme, cx: &mut Context<Self>) -> Vec<Button> {
        let suspended = chosen_in_windows(&self.model).is_some();
        let resume = self.model.pause_toggle() == Some(UiAction::Resume);
        let button = |id: &'static str, label: &'static str, primary: bool| {
            let style = if primary {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Outlined
            };
            Button::new(id, label, style).backdrop(theme.background)
        };
        let send = |action: UiAction| {
            let on_action = Rc::clone(&self.on_action);
            move |_: &ClickEvent, _: &mut Window, cx: &mut App| on_action(action.clone(), cx)
        };
        let add = button(
            "add",
            strings::ADD_SOFTWARE,
            !resume && main_action_is_free(&self.model) && self.other_file().is_none(),
        )
        .icon("plus")
        .keys(strings::ADD_KEYS)
        .on_click(cx.listener(|_, event: &ClickEvent, _, cx| {
            cx.emit(SoftwareEvent::Add {
                keyboard: event.is_keyboard(),
                tab: AddTab::Games,
            })
        }));
        if resume {
            let resume = button(
                "pause",
                strings::TRAY_RESUME,
                main_action_is_free(&self.model),
            )
            .icon("play")
            .keys(strings::PAUSE_KEYS)
            .on_click(send(UiAction::Resume));
            return vec![resume, add];
        }
        let pause = button("pause", strings::TRAY_PAUSE, false)
            .icon("pause")
            .keys(strings::PAUSE_KEYS)
            .on_click(send(UiAction::Pause));
        let mut actions = vec![add, pause];
        if suspended {
            let resume = button("resume", strings::RESUME_AUTOMATION, true)
                .icon("play")
                .on_click(send(UiAction::Resume));
            actions.insert(0, resume);
        }
        actions
    }

    /// Le plan actif et l'état, avec les actions à leur droite.
    fn header(
        &self,
        actions: Vec<Button>,
        narrow: bool,
        theme: &Theme,
        window: &Window,
    ) -> impl IntoElement + use<> {
        let model = &self.model;
        let color = status_color(model, theme);
        let side = if narrow { BASE_16 } else { BASE_24 };
        let (pill, gap) = if narrow {
            (rem(38.), px(12.))
        } else {
            (rem(46.), px(15.))
        };
        // Suspendue, l'explication tient à côté des trois actions en colonne.
        let column = actions.len() > 2;
        let beside = match actions.len() {
            0 => px(0.),
            _ if column => ACTIONS_COLUMN_WIDTH.to_pixels(window.rem_size()) + BASE_24,
            _ => ACTIONS_WIDTH.to_pixels(window.rem_size()) + BASE_24,
        };
        let room = window.viewport_size().width
            - side * 2.
            - if narrow { px(0.) } else { beside }
            - pill.to_pixels(window.rem_size())
            - gap;
        let style = if narrow {
            // Le nom passe à la ligne entre les mots, jamais dans un mot.
            let fits = |word| text_width(word, text::DISPLAY_NARROW, window) <= room;
            if model.observed_plan.split_whitespace().all(fits) {
                text::DISPLAY_NARROW
            } else {
                text::TITLE
            }
        } else {
            let width = text_width(&model.observed_plan, text::DISPLAY, window);
            if width <= room {
                text::DISPLAY
            } else {
                text::DISPLAY_LONG
            }
        };
        let status = div()
            .id("status")
            .role(Role::Status)
            // Le Narrateur annonce le changement d'état sans déplacer le focus.
            .a11y_synthetic_children(|children| {
                children
                    .parent_node()
                    .set_live(gpui::accesskit::Live::Polite)
            })
            .aria_label(if model.status_detail.is_empty() {
                strings::automation(model.automation).to_string()
            } else {
                format!(
                    "{}, {}",
                    strings::automation(model.automation),
                    model.status_detail
                )
            })
            .mt(px(10.))
            .flex()
            .items_start()
            .gap(BASE_08)
            .type_style(text::BODY)
            .text_color(theme.text)
            .child(
                div()
                    .h(text::BODY.line_height)
                    .flex()
                    .items_center()
                    .child(widgets::icon(status_icon(model), color)),
            )
            // Une seule ligne de texte : étroite, elle se coupe entre les mots et le point reste
            // avec l'état.
            .child(div().flex_1().min_w_0().child(status_text(model, color)));
        let explanation = chosen_in_windows(model).map(|explanation| {
            div()
                .mt(BASE_08)
                .max_w(rem(640.))
                .type_style(text::SECONDARY)
                .text_color(theme.text)
                .child(readable("note", explanation))
        });
        let title = div()
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .id("active-plan")
                    .role(Role::Label)
                    .aria_label(strings::ACTIVE_PLAN)
                    .type_style(text::SECONDARY)
                    .text_color(theme.text_muted)
                    .child(strings::ACTIVE_PLAN),
            )
            .child(
                div()
                    .mt(px(5.))
                    .flex()
                    .items_center()
                    .gap(gap)
                    .when_some(model.observed_mark.as_ref(), |plan, mark| {
                        plan.child(plan_pill(Some(mark), true, pill, theme))
                    })
                    .child(
                        div()
                            .min_w_0()
                            .type_style(style)
                            .text_color(theme.text)
                            .when(!narrow, |name| name.truncate())
                            .child(readable("observed-plan", model.observed_plan.clone())),
                    ),
            );
        // De front, les actions s'arrêtent au-dessus de l'état, qui garde toute la largeur.
        let (title, below) = if column {
            (title.child(status).children(explanation), None)
        } else {
            (title, Some(div().child(status).children(explanation)))
        };
        div()
            .px(side)
            .pt(BASE_20)
            .child(div().flex().items_start().gap(BASE_24).child(title).when(
                !narrow && !actions.is_empty(),
                |header| {
                    header.child(
                        div()
                            .flex_none()
                            .flex()
                            .gap(BASE_08)
                            .when(column, |row| row.flex_col())
                            .children(actions),
                    )
                },
            ))
            .children(below)
    }

    fn list(
        &mut self,
        stacked: bool,
        theme: &Theme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let count = self.model.rules.len();
        let mut rules: Vec<&RuleDisplay> = self.model.rules.iter().collect();
        let lifts = self
            .swap
            .as_mut()
            .and_then(|swap| swap.draw_rising_row_last(&mut rules, window, cx));
        if lifts.is_none() {
            self.swap = None;
        }
        let lifts = lifts.unwrap_or_default();
        let ids: Vec<i32> = rules.iter().map(|rule| rule.id).collect();
        let mut rows = Vec::with_capacity(count);
        for (index, rule) in rules.into_iter().enumerate() {
            let focus = &self.focus[&rule.id];
            // Pendant un échange, l'ordre dessiné diffère un instant de celui de la liste.
            let followed = |rank: usize| {
                let neighbor = self.model.rules.get(rank.checked_sub(1)?)?;
                Some(neighbor.enabled && rule.enabled)
            };
            let place = Place {
                first: index == 0,
                last: index + 1 == count,
                line_above: followed(rule.rank - 1),
                line_below: followed(rule.rank + 1),
            };
            let row = self.row(rule, focus, place, stacked, theme, cx);
            let focused = focus.row.is_focused(window);
            let (offset, rising) = lifts.get(&rule.id).copied().unwrap_or_default();
            rows.push(
                div()
                    .debug_selector(|| format!("rule-{}", rule.id))
                    .children(focused.then(reveal))
                    .relative()
                    .top(offset)
                    .when(rising, |row| {
                        row.rounded(radius::MD).bg(theme.surface).child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(radius::MD)
                                .border_1()
                                .border_color(theme.border),
                        )
                    })
                    .child(row),
            );
        }
        let heights = Rc::clone(&self.heights);
        div()
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(
                div()
                    .flex()
                    .when(stacked, |title| title.flex_col().gap(BASE_02))
                    .when(!stacked, |title| title.items_baseline().gap(BASE_12))
                    .child(
                        div()
                            .id("associated-software")
                            .role(Role::Heading)
                            .aria_label(strings::ASSOCIATED_SOFTWARE)
                            .type_style(text::SECTION)
                            .text_color(theme.text)
                            .child(strings::ASSOCIATED_SOFTWARE),
                    )
                    .child(
                        div()
                            .type_style(text::SECONDARY)
                            .text_color(theme.text_muted)
                            .child(readable("priority", strings::PRIORITY)),
                    ),
            )
            .when(count > 0, |list| {
                list.child(
                    div()
                        .on_children_prepainted(move |bounds, _, _| {
                            *heights.borrow_mut() = ids
                                .iter()
                                .zip(bounds)
                                .map(|(id, bounds)| (*id, bounds.size.height))
                                .collect();
                        })
                        .id("rules")
                        .role(Role::List)
                        .aria_label(strings::ASSOCIATED_SOFTWARE)
                        .aria_size_of_set(count)
                        .on_action(cx.listener(|page, _: &PreviousRow, window, cx| {
                            page.focus_row(RowStep::Previous, window, cx)
                        }))
                        .on_action(cx.listener(|page, _: &NextRow, window, cx| {
                            page.focus_row(RowStep::Next, window, cx)
                        }))
                        .on_action(cx.listener(|page, _: &FirstRow, window, cx| {
                            page.focus_row(RowStep::First, window, cx)
                        }))
                        .on_action(cx.listener(|page, _: &LastRow, window, cx| {
                            page.focus_row(RowStep::Last, window, cx)
                        }))
                        .flex()
                        .flex_col()
                        .rounded(radius::LG)
                        .border_1()
                        .border_color(theme.border_variant)
                        .bg(theme.surface)
                        .overflow_hidden()
                        .children(rows),
                )
            })
    }

    /// En démonstration, rien n'est réel : les logiciels simulés, les deux premiers suivis de la
    /// liste, se lancent et s'arrêtent d'ici.
    /// Avant l'activation, rien ne peut être simulé : le bandeau ne garde que son texte.
    fn demo(&self, simulate: bool) -> Message {
        let running = self.model.demo_process_running;
        let touched = Rc::clone(&self.touched);
        let on_action = Rc::clone(&self.on_action);
        let banner = Message::new("demo", MessageKind::Info, strings::DEMO_TEXT)
            .title(strings::DEMO_TITLE)
            .quiet()
            .icon("flask-conical");
        if !simulate {
            return banner;
        }
        banner.action(
            Button::new(
                "demo-run",
                if running {
                    strings::DEMO_STOP
                } else {
                    strings::DEMO_START
                },
                ButtonStyle::Outlined,
            )
            .icon(if running { "square" } else { "play" })
            .on_click(move |event, _, cx| {
                if event.is_keyboard() {
                    touched.set(Some(cx.background_executor().now()));
                }
                on_action(
                    if running {
                        UiAction::DemoStop
                    } else {
                        UiAction::DemoStart
                    },
                    cx,
                )
            }),
        )
    }

    /// Le message sous la liste après **Supprimer** : **Annuler** ou Ctrl+Z remet le logiciel.
    fn removal(&self, label: &str, undo_focus: &FocusHandle) -> Message {
        let (undo, dismiss) = (Rc::clone(&self.on_action), Rc::clone(&self.on_action));
        // La région d'annonce de la page dit déjà le retrait : le message ne le répète pas.
        Message::new("removed", MessageKind::Success, strings::removed(label))
            .quiet()
            .action(
                Button::new("undo", strings::CANCEL, ButtonStyle::Outlined)
                    .icon("undo-2")
                    .keys(strings::UNDO_KEYS)
                    .focus(undo_focus)
                    .on_click(move |_, _, cx| undo(UiAction::UndoDelete, cx)),
            )
            .close(
                Button::icon_only("dismiss", "x", strings::CLOSE)
                    .on_click(move |_, _, cx| dismiss(UiAction::DismissRemoval, cx)),
            )
    }

    /// Le bouton utilisé devient indisponible en haut ou en bas de la liste : le focus passe à
    /// l'autre flèche plutôt que de rester sur un bouton qui ne fait plus rien.
    fn keep_arrow_focus(&self, window: &mut Window, cx: &mut App) {
        let count = self.model.rules.len();
        if count < 2 {
            return;
        }
        for rule in &self.model.rules {
            let Some(RowFocus { up, down, .. }) = self.focus.get(&rule.id) else {
                continue;
            };
            if rule.rank == 1 && up.is_focused(window) {
                down.focus(window, cx);
            } else if rule.rank == count && down.is_focused(window) {
                up.focus(window, cx);
            }
        }
    }

    fn focus_row(&mut self, step: RowStep, window: &mut Window, cx: &mut App) {
        let rows: Vec<&FocusHandle> = order(&self.model)
            .iter()
            .filter_map(|id| self.focus.get(id).map(|focus| &focus.row))
            .collect();
        let Some(at) = rows.iter().position(|row| row.contains_focused(window, cx)) else {
            return;
        };
        let last = rows.len() - 1;
        let to = match step {
            RowStep::Previous => at.saturating_sub(1),
            RowStep::Next => (at + 1).min(last),
            RowStep::First => 0,
            RowStep::Last => last,
        };
        rows[to].focus(window, cx);
    }

    fn row(
        &self,
        rule: &RuleDisplay,
        RowFocus {
            row: focus,
            up,
            down,
        }: &RowFocus,
        place: Place,
        stacked: bool,
        theme: &Theme,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let id = rule.id;
        let label = SharedString::from(rule.label.clone());
        let name_color = if rule.enabled {
            theme.text
        } else {
            theme.text_muted
        };
        let on_action = Rc::clone(&self.on_action);
        let deleted = rule.label.clone();
        let delete = cx.listener(move |page: &mut Self, event: &ClickEvent, _, cx| {
            page.focus_undo = Some(deleted.clone());
            page.pointer_removal = (!event.is_keyboard()).then(|| deleted.clone());
            (page.on_action)(UiAction::DeleteRule { rule_id: id }, cx);
        });
        let named = |action: &str| strings::row_action(action, &label);
        let arrow = |action: UiAction| {
            cx.listener(move |page: &mut Self, event: &ClickEvent, _, cx| {
                page.moving = Some(Move {
                    rule_id: id,
                    by_pointer: !event.is_keyboard(),
                });
                (page.on_action)(action.clone(), cx);
            })
        };
        let applied = rule.badge == Some(Badge::Applied);
        let station = {
            // Appliqué, la station prend la couleur du plan ; suivi, elle est sur la voie.
            let plan = rule
                .mark
                .as_ref()
                .filter(|_| applied)
                .map(|mark| theme.plan(mark.tint));
            let ring = if rule.enabled {
                theme.text
            } else {
                theme.border
            };
            let number = match plan {
                Some(_) => theme.on_plan,
                None => name_color,
            };
            div()
                .absolute()
                .left(rem(14.))
                .top(STATION_TOP)
                .size(STATION)
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border(STATION_RING)
                .border_color(plan.unwrap_or(ring))
                .bg(plan.unwrap_or(theme.surface))
                .type_style(text::STRONG)
                .font_family(CONDENSED_FONT_FAMILY)
                .text_color(number)
                .child(rule.rank.to_string())
        };
        let line = |followed: bool| {
            div()
                .absolute()
                .left(rem(29.))
                .ml(-STATION_LINE / 2.)
                .w(STATION_LINE)
                .bg(if followed { theme.text } else { theme.untaken })
        };
        let name = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(BASE_08)
                    .min_w_0()
                    .child(
                        div()
                            .type_style(text::NAME)
                            .text_color(name_color)
                            .truncate()
                            .child(label.clone()),
                    )
                    .children(
                        rule.badge
                            .map(|badge| widgets::badge(badge, rule.mark.as_ref(), theme)),
                    ),
            )
            .child(
                div()
                    .id(("path", id as u64))
                    .type_style(text::CAPTION)
                    .text_color(theme.text_muted)
                    .truncate()
                    .tooltip(Tooltip::text(rule.path.clone()))
                    .child(rule.short_path.clone()),
            );
        let plan = div()
            .flex()
            .items_center()
            .gap(px(9.))
            .min_w_0()
            .type_style(text::CONTROL)
            .text_color(name_color)
            .child(plan_pill(rule.mark.as_ref(), rule.enabled, ROW_PILL, theme))
            .child(div().truncate().child(rule.plan.clone()));
        let follow = Switch::new(("follow", id as u64), named(strings::FOLLOW), rule.enabled)
            .backdrop(theme.surface)
            .on_toggle(move |enabled, _, cx| {
                on_action(
                    UiAction::SetRuleEnabled {
                        rule_id: id,
                        enabled,
                    },
                    cx,
                )
            });
        let actions = div()
            .flex()
            .flex_none()
            .items_center()
            .child(
                Button::icon_only(("up", id as u64), "chevron-up", named(strings::MOVE_UP))
                    .backdrop(theme.surface)
                    .focus(up)
                    .disabled(rule.rank == 1)
                    .on_click(arrow(UiAction::MoveRuleUp { rule_id: id })),
            )
            .child(
                Button::icon_only(
                    ("down", id as u64),
                    "chevron-down",
                    named(strings::MOVE_DOWN),
                )
                .backdrop(theme.surface)
                .focus(down)
                .disabled(rule.rank == self.model.rules.len())
                .on_click(arrow(UiAction::MoveRuleDown { rule_id: id })),
            )
            .child(
                Button::icon_only(("edit", id as u64), "pencil", named(strings::EDIT))
                    .backdrop(theme.surface)
                    .on_click(cx.listener(move |_, _, _, cx| cx.emit(SoftwareEvent::Edit(id)))),
            )
            .child(
                Button::icon_only(("delete", id as u64), "trash-2", named(strings::DELETE))
                    .backdrop(theme.surface)
                    .on_click(delete),
            );
        let ring = FocusRing::of(theme);
        let inside_list_border = radius::LG - px(1.);
        let row = div()
            .id(("rule", id as u64))
            .role(Role::ListItem)
            .aria_label(rule.accessible_name.clone())
            .aria_description(rule.path.clone())
            // AccessKit compte la position à partir de 0 et lit la taille sur la liste (D17).
            .aria_position_in_set(rule.rank.saturating_sub(1))
            .key_context(ROW_CONTEXT)
            .track_focus(&focus.clone().tab_index(0).tab_stop(true))
            .focus_visible(move |style| ring.apply_inside(style))
            .relative()
            .pl(STATION_COLUMN)
            // Les boutons d'icône portent leur propre marge.
            .pr(px(10.))
            .when(place.first, |row| row.rounded_t(inside_list_border))
            .when(place.last, |row| row.rounded_b(inside_list_border))
            .children(
                place
                    .line_above
                    .map(|followed| line(followed).top_0().h(STATION_TOP)),
            )
            .children(place.line_below.map(|followed| {
                line(followed)
                    .top(Rems(STATION_TOP.0 + STATION.0))
                    .bottom_0()
            }))
            .child(station);
        let separated = |content: gpui::Div| {
            content.when(!place.first, |content| {
                content.border_t_1().border_color(theme.border_variant)
            })
        };
        if stacked {
            // Étroite, la ligne passe sur trois niveaux plutôt que de serrer ses contrôles.
            return row.child(separated(
                div()
                    .pt(BASE_12)
                    .pb(BASE_08)
                    .flex()
                    .flex_col()
                    .gap(BASE_06)
                    .child(
                        div()
                            .flex()
                            .items_start()
                            .gap(BASE_12)
                            .child(name)
                            .child(follow),
                    )
                    .child(plan)
                    // L'icône du premier bouton s'aligne sur le texte.
                    .child(actions.ml(-BASE_08)),
            ));
        }
        row.child(separated(
            div()
                .h(ROW_HEIGHT)
                .flex()
                .items_center()
                .gap(BASE_16)
                .child(name)
                .child(div().w(PLAN_WIDTH).flex_none().child(plan))
                .child(follow)
                .child(actions),
        ))
    }
}

#[derive(Clone, Copy)]
struct Place {
    first: bool,
    last: bool,
    /// La voie vers la ligne voisine, s'il y en a une ; vrai quand les deux logiciels sont suivis.
    line_above: Option<bool>,
    line_below: Option<bool>,
}

struct RowFocus {
    row: FocusHandle,
    up: FocusHandle,
    down: FocusHandle,
}

#[derive(Clone, Copy)]
enum RowStep {
    Previous,
    Next,
    First,
    Last,
}

#[derive(Clone, Copy)]
struct Move {
    rule_id: i32,
    by_pointer: bool,
}

struct Swap {
    rising: i32,
    falling: i32,
    rise: Pixels,
    fall: Pixels,
    rising_entrance: Entrance,
    falling_entrance: Entrance,
}

impl Swap {
    fn between(
        before: &UiDisplayModel,
        after: &UiDisplayModel,
        rule_id: i32,
        heights: &HashMap<i32, Pixels>,
    ) -> Option<Self> {
        let (old, new) = (order(before), order(after));
        let from = old.iter().position(|id| *id == rule_id)?;
        let to = new.iter().position(|id| *id == rule_id)?;
        let other = *new.get(from)?;
        if from.abs_diff(to) != 1 || old.get(to) != Some(&other) {
            return None;
        }
        let (rising, falling) = if to < from {
            (rule_id, other)
        } else {
            (other, rule_id)
        };
        Some(Self {
            rising,
            falling,
            rise: *heights.get(&falling)?,
            fall: *heights.get(&rising)?,
            rising_entrance: Entrance::default(),
            falling_entrance: Entrance::default(),
        })
    }

    fn offsets(&mut self, window: &mut Window, cx: &App) -> (Pixels, Pixels) {
        let spring = motion::spring(motion::SWAP, motion::SWAP_BOUNCE);
        let rising = self
            .rising_entrance
            .spring(spring, Duration::ZERO, window, cx);
        let falling =
            self.falling_entrance
                .spring(spring, motion::SWAP_FALL_DELAY.duration(), window, cx);
        (-self.rise * (1. - rising), self.fall * (1. - falling))
    }

    /// Tant que l'échange bouge, remet les deux lignes dans leur ancien ordre, la ligne qui
    /// monte après l'autre pour passer au-dessus, et rend le décalage de chacune et si elle
    /// monte. `None` au repos.
    fn draw_rising_row_last(
        &mut self,
        rules: &mut [&RuleDisplay],
        window: &mut Window,
        cx: &App,
    ) -> Option<HashMap<i32, (Pixels, bool)>> {
        let (rising, falling) = self.offsets(window, cx);
        if !self.rising_entrance.is_moving() && !self.falling_entrance.is_moving() {
            return None;
        }
        let at = |id| rules.iter().position(|rule| rule.id == id);
        let (Some(up), Some(down)) = (at(self.rising), at(self.falling)) else {
            return Some(HashMap::new());
        };
        rules.swap(up, down);
        Some(HashMap::from([
            (self.rising, (rising, true)),
            (self.falling, (falling, false)),
        ]))
    }
}

/// Un choix de l'utilisateur, ou l'alimentation, sépare ces deux états : s'il fait changer de plan,
/// ce n'est pas l'ouverture d'un logiciel.
fn configured_differently(before: &UiDisplayModel, after: &UiDisplayModel) -> bool {
    let settings = |model: &UiDisplayModel| {
        (
            model.automation_enabled,
            model.paused,
            model.read_only,
            model.allow_on_battery,
            model.power,
            model.return_plan_index,
        )
    };
    let rule = |rule: &RuleDisplay| (rule.id, rule.enabled, rule.plan_index, rule.path.clone());
    settings(before) != settings(after)
        || !before
            .rules
            .iter()
            .map(rule)
            .eq(after.rules.iter().map(rule))
}

/// L'ordre de la liste, par identifiant.
fn order(model: &UiDisplayModel) -> Vec<i32> {
    model.rules.iter().map(|rule| rule.id).collect()
}

/// « Blender déplacé en position 1 sur 3. », suivi du plan actif s'il a changé ; rien si le
/// logiciel n'a pas bougé ou n'est plus là.
pub fn move_announcement(
    before: &UiDisplayModel,
    after: &UiDisplayModel,
    rule_id: i32,
) -> Option<String> {
    fn find(model: &UiDisplayModel, rule_id: i32) -> Option<&RuleDisplay> {
        model.rules.iter().find(|rule| rule.id == rule_id)
    }
    let (was, rule) = (find(before, rule_id)?, find(after, rule_id)?);
    if was.rank == rule.rank {
        return None;
    }
    let plan =
        (after.observed_plan != before.observed_plan).then_some(after.observed_plan.as_str());
    Some(strings::moved(
        &rule.label,
        rule.rank,
        after.rules.len(),
        plan,
    ))
}

/// L'état en gras et en couleur, puis « · » et le détail.
fn status_text(model: &UiDisplayModel, color: Hsla) -> StyledText {
    let keyword = strings::automation(model.automation);
    let line = if model.status_detail.is_empty() {
        keyword.to_string()
    } else {
        format!("{keyword} · {}", model.status_detail)
    };
    StyledText::new(line).with_highlights([(
        0..keyword.len(),
        HighlightStyle {
            color: Some(color),
            font_weight: Some(FontWeight::BOLD),
            ..HighlightStyle::default()
        },
    )])
}

/// L'explication de la suspension, sous l'état : ce qui se passera et ce que ferait la reprise.
fn chosen_in_windows(model: &UiDisplayModel) -> Option<String> {
    let Some(Notice::ChosenInWindows { chosen, resume }) = &model.notice else {
        return None;
    };
    let mut text = strings::chosen_text(chosen);
    if let Some((plan, label)) = resume {
        text.push(' ');
        text.push_str(&strings::chosen_hint(plan, label));
    }
    Some(text)
}

/// La largeur de `content` sur une ligne.
fn text_width(content: &str, style: TypeStyle, window: &Window) -> Pixels {
    let run = TextRun {
        len: content.len(),
        font: Font {
            weight: style.weight,
            ..gpui::font(FONT_FAMILY)
        },
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let size = style.size.to_pixels(window.rem_size());
    window
        .text_system()
        .shape_line(content.to_owned().into(), size, &[run], None)
        .width
}

/// L'icône porte l'état avec le mot : la couleur seule ne le dit jamais.
pub fn status_icon(model: &UiDisplayModel) -> &'static str {
    if needs_action(model) {
        return "circle-x";
    }
    match model.automation {
        Automation::Active => "zap",
        Automation::Suspended => "triangle-alert",
        Automation::Paused => "circle-pause",
        Automation::Stopped => "square",
        Automation::Waiting if model.status_detail == strings::ON_BATTERY => "battery",
        Automation::Waiting => "clock",
        Automation::Disabled => "circle-pause",
    }
}

impl Render for SoftwarePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let narrow = is_narrow(window);
        let ids = order(&self.model);
        self.focus.retain(|id, _| ids.contains(id));
        for id in ids {
            self.focus.entry(id).or_insert_with(|| RowFocus {
                row: cx.focus_handle(),
                up: cx.focus_handle(),
                down: cx.focus_handle(),
            });
        }
        self.keep_arrow_focus(window, cx);
        let undo_focus = self
            .undo_focus
            .get_or_insert_with(|| cx.focus_handle())
            .clone();
        let body = div()
            .px(if narrow { BASE_16 } else { BASE_24 })
            .pt(BASE_24)
            .pb(BASE_24)
            .flex()
            .flex_col()
            .gap(BASE_20);
        let message = self
            .model
            .notice
            .as_ref()
            .and_then(|notice| messages::message(notice, &self.on_action, &theme));
        let removal = self
            .model
            .removed
            .as_deref()
            .filter(|_| self.model.can_undo())
            .map(|label| self.removal(label, &undo_focus))
            .map(|removal| {
                let time = self.removal_entrance.time(motion::MENU, window, cx);
                motion::slide_in(time, px(4.))
                    .apply(div().debug_selector(|| "removal".into()))
                    .child(removal)
            });
        if removal.is_some() && self.focus_undo.is_some() && self.focus_undo == self.model.removed {
            self.focus_undo = None;
            undo_focus.focus(window, cx);
        }
        let steps_shown = first_launch::shown(&self.model);
        let mut actions = if self.model.read_only || steps_shown {
            Vec::new()
        } else {
            self.actions(&theme, cx)
        };
        let below = if narrow {
            std::mem::take(&mut actions)
        } else {
            Vec::new()
        };
        let body = if self.model.read_only {
            body.children(message)
        } else if steps_shown {
            // Retirer le dernier logiciel suivi ramène « Pour commencer » : **Annuler** reste.
            let steps = self.first_launch(window, cx);
            let list = first_launch::list_shown(&self.model)
                .then(|| self.list(narrow, &theme, window, cx));
            let demo = self.model.demo_mode.then(|| self.demo(false));
            body.children(demo)
                .children(message)
                .child(steps)
                .children(list)
                .children(removal)
        } else {
            let demo = self.model.demo_mode.then(|| self.demo(true));
            body.when(!below.is_empty(), |body| {
                body.child(div().flex().flex_wrap().gap(BASE_08).children(below))
            })
            .children(demo)
            .children(message)
            .child(self.list(narrow, &theme, window, cx))
            .children(removal)
        };
        if narrow {
            self.opening = Entrance::at_rest();
        }
        let opening = self.opening.time(motion::DIALOG, window, cx);
        let diagram = self.route.as_ref().map(|route| {
            div()
                .pt(if narrow { BASE_16 } else { px(26.) })
                .child(route::view(route, narrow, opening, &theme, window))
        });
        // Hors de l'écran, la région vivante dit ce que la liste ne montre qu'en bougeant.
        let live = self.announcement.clone().unwrap_or_default();
        div()
            .flex()
            .flex_col()
            .child(self.header(actions, narrow, &theme, window))
            .children(diagram)
            .child(body)
            .child(
                div()
                    .id("announcement")
                    .role(Role::Status)
                    .aria_label(live)
                    .a11y_synthetic_children(|children| {
                        children
                            .parent_node()
                            .set_live(gpui::accesskit::Live::Polite)
                    })
                    .absolute()
                    .size_0()
                    .overflow_hidden(),
            )
    }
}

/// Le message « autre fichier », épinglé sous la page : il ne déplace aucune ligne et reste
/// visible quand la liste défile.
pub struct OtherFileBar {
    page: Entity<SoftwarePage>,
    scroll: ScrollHandle,
    _subscription: Subscription,
}

impl OtherFileBar {
    pub fn new(page: Entity<SoftwarePage>, cx: &mut Context<Self>) -> Self {
        let subscription = cx.observe(&page, |_, _, cx| cx.notify());
        Self {
            page,
            scroll: ScrollHandle::new(),
            _subscription: subscription,
        }
    }
}

impl Render for OtherFileBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let page = self.page.read(cx);
        let Some(message) = page.other_file().map(|other| {
            messages::other_file(other, !page.has_primary_action(), &page.on_action, &theme)
        }) else {
            return div().into_any_element();
        };
        let time = self.page.update(cx, |page, cx| {
            page.other_file_entrance.time(motion::MENU, window, cx)
        });
        scrolling("other-file-bar", &self.scroll)
            .flex_none()
            // Dans une petite fenêtre, la page garde au moins sa part.
            .max_h(window.viewport_size().height * 0.45)
            .px(if is_narrow(window) { BASE_16 } else { BASE_24 })
            .py(BASE_12)
            .border_t_1()
            .border_color(theme.border_variant)
            .child(
                motion::slide_in(time, px(4.))
                    .apply(div().debug_selector(|| "other-file".into()))
                    .child(message),
            )
            .into_any_element()
    }
}

/// Un message qui porte des actions prend le rôle principal ; un simple avertissement n'en a pas.
fn main_action_is_free(model: &UiDisplayModel) -> bool {
    matches!(model.notice, None | Some(Notice::Problem(_)))
}

#[cfg(test)]
mod keyboard_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_message_with_actions_takes_the_main_role() {
        let with = |notice| UiDisplayModel {
            notice,
            ..UiDisplayModel::default()
        };
        assert!(main_action_is_free(&with(None)));
        assert!(main_action_is_free(&with(Some(Notice::Problem(
            "Un avertissement.".into()
        )))));
        assert!(!main_action_is_free(&with(Some(Notice::Blocked(
            "Une erreur.".into()
        )))));
    }

    fn rules(labels: &[&str]) -> Vec<RuleDisplay> {
        labels
            .iter()
            .enumerate()
            .map(|(index, label)| RuleDisplay {
                id: *label.as_bytes().first().unwrap() as i32,
                rank: index + 1,
                label: (*label).into(),
                ..RuleDisplay::default()
            })
            .collect()
    }

    #[test]
    fn a_move_says_where_the_software_went_and_the_plan_only_when_it_changed() {
        let before = UiDisplayModel {
            observed_plan: "Équilibré".into(),
            rules: rules(&["Atom", "Blender", "Cubase"]),
            ..UiDisplayModel::default()
        };
        let mut after = UiDisplayModel {
            rules: rules(&["Blender", "Atom", "Cubase"]),
            ..before.clone()
        };
        let blender = 'B' as i32;
        assert_eq!(
            move_announcement(&before, &after, blender).as_deref(),
            Some("Blender déplacé en position 1 sur 3.")
        );
        after.observed_plan = "Haute performance".into();
        assert_eq!(
            move_announcement(&before, &after, blender).as_deref(),
            Some(
                "Blender déplacé en position 1 sur 3. Plan actif dans Windows\u{a0}: Haute\u{a0}performance."
            )
        );
        assert_eq!(move_announcement(&before, &before, blender), None);
        assert_eq!(move_announcement(&before, &after, 'Z' as i32), None);
    }

    #[test]
    fn every_state_has_an_icon_besides_its_color() {
        let mut model = UiDisplayModel {
            automation: Automation::Active,
            ..UiDisplayModel::default()
        };
        assert_eq!(status_icon(&model), "zap");
        model.automation = Automation::Waiting;
        assert_eq!(status_icon(&model), "clock");
        model.automation = Automation::Paused;
        assert_eq!(status_icon(&model), "circle-pause");
        model.blocked = true;
        assert_eq!(status_icon(&model), "circle-x");
    }
}
