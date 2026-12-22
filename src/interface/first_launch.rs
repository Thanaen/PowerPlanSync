//! « Pour commencer », à la place des actions tant que l'automatisation n'est pas activée :
//! **Ajouter un logiciel**, **Confirmer le plan de retour** puis **Activer l'automatisation**,
//! indisponible avant les deux premières étapes. Trois stations sur la voie du plan actif, une
//! carte chacune ; l'étape en cours est pleine et sa carte cerclée. Rien ne change dans Windows avant l'étape 3
//! (FR-002, FR-025). Un logiciel qui ne compte pas pour l'étape 1 reste dans la liste dessous.

use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, EventEmitter, FocusHandle, Global, Hsla,
    IntoElement, ParentElement, Pixels, Render, Role, SharedString, Styled, Subscription, Window,
    div, prelude::*, px,
};

use crate::game_list::GameSearch;
use crate::interface::motion::{self, Entrance};
use crate::interface::rule_dialog::AddTab;
use crate::interface::strings;
use crate::interface::theme::spacing::*;
use crate::interface::theme::{Theme, TypeStyled as _, radius, rem, text};
use crate::interface::widgets::{self, Button, ButtonStyle, Select, SelectChanged, SelectOption};
use crate::interface::window::is_narrow;
use crate::presentation::{PlanDisplay, RuleDisplay, UiAction, UiDisplayModel};

/// Une station, posée sur la voie.
const STATION: Pixels = px(30.);
const STATION_RING: Pixels = px(3.);
const LINE: Pixels = px(10.);
const CARD_PADDING: Pixels = px(16.);
const CARD_HEIGHT: gpui::Rems = rem(284.);

/// L'entrée qui vient de valider une étape, notée au moment du clic ou de la touche : la pastille
/// ne paraît qu'au retour de l'état, après d'autres entrées possibles.
struct ValidatingInput {
    keyboard: bool,
}

impl Global for ValidatingInput {}

pub fn note_validating_input(keyboard: bool, cx: &mut App) {
    cx.set_global(ValidatingInput { keyboard });
}

/// **Ajouter un logiciel**, relayé à la page qui ouvre le dialogue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddRequested {
    /// Pressé à Entrée ou Espace : le dialogue paraît sans animation.
    pub keyboard: bool,
    pub tab: AddTab,
}

/// L'état des trois étapes, lu dans le modèle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Steps {
    /// Au moins un logiciel suivi dont le plan existe.
    pub software: bool,
    pub return_plan: bool,
}

impl Steps {
    pub fn of(model: &UiDisplayModel) -> Self {
        Self {
            software: !followed(model).is_empty(),
            return_plan: model.return_plan_confirmed,
        }
    }

    /// **Activer l'automatisation** attend les deux premières étapes et le coordinateur.
    pub fn can_activate(self, model: &UiDisplayModel) -> bool {
        self.software && self.return_plan && model.automation_can_enable
    }
}

/// Les logiciels qui compteront à l'activation : suivis, avec un plan installé.
pub fn followed(model: &UiDisplayModel) -> Vec<&RuleDisplay> {
    model
        .rules
        .iter()
        .filter(|rule| rule.enabled && rule.plan_index >= 0)
        .collect()
}

/// Le texte de l'étape 1 : la liste dessous dit quoi corriger quand un logiciel ne compte pas.
pub fn add_hint(model: &UiDisplayModel) -> &'static str {
    if Steps::of(model).software {
        strings::STEP_ADD_DONE
    } else if model.rules.is_empty() {
        strings::STEP_ADD_HINT
    } else if model.rules.iter().any(|rule| !rule.enabled) {
        strings::STEP_ADD_FOLLOW
    } else {
        strings::STEP_ADD_REPLAN
    }
}

/// Le texte de l'étape 2 : un plan choisi qui a disparu n'est pas le plan normal absent.
pub fn return_hint(model: &UiDisplayModel) -> &'static str {
    if model.return_plan_confirmed {
        strings::STEP_RETURN_DONE
    } else if model.return_plan_chosen {
        strings::STEP_RETURN_GONE
    } else if model.return_plan_index < 0 {
        strings::STEP_RETURN_MISSING
    } else {
        strings::STEP_RETURN_HINT
    }
}

/// Sous les étapes, la liste reste à portée tant qu'un logiciel ne compte pas pour l'étape 1 :
/// non suivi, plan disparu, ou automatisation coupée faute de logiciel suivi.
pub fn list_shown(model: &UiDisplayModel) -> bool {
    followed(model).len() < model.rules.len()
}

/// La page affiche « Pour commencer » tant que l'automatisation n'est pas activée : avant la
/// première activation, ou après son arrêt faute de logiciel suivi, qu'elle relance.
pub fn shown(model: &UiDisplayModel) -> bool {
    !model.automation_enabled && !model.read_only
}

/// Les noms montrés dans l'étape 1 ; les autres sont comptés.
const NAMED_GAMES: usize = 3;

struct FoundGames {
    names: Vec<String>,
    others: Option<String>,
}

/// Une étape : sa station, son texte et sa commande.
struct Step {
    title: &'static str,
    hint: String,
    games: Option<FoundGames>,
    /// Ce qui manque avant l'étape.
    locked: Option<&'static str>,
    done: bool,
    current: bool,
    scale: f32,
    control: AnyElement,
}

type OnAction = Rc<dyn Fn(UiAction, &mut App)>;

pub struct FirstLaunch {
    model: UiDisplayModel,
    on_action: OnAction,
    /// La liste de l'étape 2 : le choix de l'utilisateur tient jusqu'à **Confirmer**.
    plan: Entity<Select>,
    /// Les plans et la proposition déjà posés dans la liste : un état reçu sans changement
    /// ne remplace pas le choix en cours.
    proposed: (Vec<PlanDisplay>, i32),
    pills: [Entrance; 2],
    /// **Confirmer** disparaît une fois l'étape validée : le focus passe à l'étape suivante
    /// plutôt que de tomber sur la fenêtre.
    add_focus: FocusHandle,
    activate_focus: FocusHandle,
    games: Option<Entity<GameSearch>>,
    _subscriptions: Vec<Subscription>,
}

impl EventEmitter<AddRequested> for FirstLaunch {}

impl FirstLaunch {
    pub fn new(
        model: UiDisplayModel,
        on_action: OnAction,
        games: Option<Entity<GameSearch>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let plan = cx.new(|cx| Select::new(strings::RETURN_PLAN, window, cx));
        let mut subscriptions =
            vec![cx.subscribe(&plan, |_, _, _: &SelectChanged, cx| cx.notify())];
        if let Some(games) = &games {
            subscriptions.push(cx.observe(games, |_, _, cx| cx.notify()));
            let ask = games.update(cx, |games, _| {
                (games.list.is_none() && !games.searching).then(|| games.ask())
            });
            if let Some(ask) = ask {
                on_action(ask, cx);
            }
        }
        let mut this = Self {
            model: UiDisplayModel::default(),
            on_action,
            plan,
            proposed: (Vec::new(), -1),
            pills: [Entrance::at_rest(), Entrance::at_rest()],
            add_focus: cx.focus_handle(),
            activate_focus: cx.focus_handle(),
            games,
            _subscriptions: subscriptions,
        };
        this.propose(&model, cx);
        this.model = model;
        this
    }

    pub fn set_model(&mut self, model: UiDisplayModel, cx: &mut Context<Self>) {
        if self.model == model {
            return;
        }
        let (before, after) = (Steps::of(&self.model), Steps::of(&model));
        let validated = [
            !before.software && after.software,
            !before.return_plan && after.return_plan,
        ];
        if validated.contains(&true) {
            let keyboard = cx
                .try_global::<ValidatingInput>()
                .is_none_or(|input| input.keyboard);
            cx.remove_global::<ValidatingInput>();
            for (pill, _) in self.pills.iter_mut().zip(validated).filter(|(_, new)| *new) {
                *pill = if keyboard {
                    Entrance::at_rest()
                } else {
                    Entrance::default()
                };
            }
        }
        self.propose(&model, cx);
        self.model = model;
        cx.notify();
    }

    /// Pose les plans et la proposition, sans rien présélectionner si le plan normal manque.
    fn propose(&mut self, model: &UiDisplayModel, cx: &mut Context<Self>) {
        let proposed = (model.plans.clone(), model.return_plan_index);
        if proposed == self.proposed {
            return;
        }
        let options = model.plans.iter().map(SelectOption::plan).collect();
        let selected = usize::try_from(model.return_plan_index).ok();
        self.plan
            .update(cx, |plan, cx| plan.set_options(options, selected, cx));
        self.proposed = proposed;
    }

    fn chosen_plan(&self, cx: &App) -> Option<String> {
        self.plan
            .read(cx)
            .selected()
            .and_then(|index| self.model.plans.get(index))
            .map(|plan| plan.id.clone())
    }

    fn station(number: usize, step: &Step, theme: &Theme) -> impl IntoElement + use<> {
        let disc = div()
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .type_style(text::STRONG);
        let filled = disc
            .size(STATION)
            .bg(theme.control)
            .text_color(theme.on_control);
        // La coche entre dans une place fixe, sur la voie : rien ne bouge pendant le rebond.
        div()
            .relative()
            .size(STATION)
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .map(|place| {
                if step.done {
                    place.child(
                        filled
                            .debug_selector(|| format!("step-done-{number}"))
                            .size(STATION * step.scale.max(0.))
                            .opacity(step.scale.clamp(0., 1.))
                            .child(widgets::icon("check", theme.on_control)),
                    )
                } else if step.current {
                    place.child(filled.child(number.to_string()))
                } else {
                    place.child(
                        div()
                            .size_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .border(STATION_RING)
                            .border_color(theme.border)
                            .bg(theme.surface)
                            .type_style(text::STRONG)
                            .text_color(theme.text_muted)
                            .child(number.to_string()),
                    )
                }
            })
    }

    /// La station et sa carte : dessous, ou à sa droite dans une fenêtre étroite. `line` est la
    /// couleur de la voie qui part de la station, `reach` ce qu'elle parcourt après la carte.
    fn step(
        number: usize,
        step: Step,
        (line, reach): (Hsla, Pixels),
        narrow: bool,
        theme: &Theme,
    ) -> impl IntoElement + use<> {
        let station = Self::station(number, &step, theme);
        let Step {
            title,
            hint,
            games,
            locked,
            done,
            current,
            control,
            ..
        } = step;
        let track = div().absolute().bg(line).map(|track| {
            let inset = (STATION - LINE) / 2.;
            if narrow {
                track.left(inset).w(LINE).top(STATION / 2.).bottom(-reach)
            } else {
                track.top(inset).h(LINE).left(STATION / 2.).right(-reach)
            }
        });
        let mut description = hint.clone();
        if let Some(games) = &games {
            description = format!("{hint} {}", games.names.join(", "));
            if let Some(others) = &games.others {
                description = format!("{description} {others}");
            }
        }
        if let Some(locked) = locked {
            description = format!("{description} {locked}");
        }
        let paragraph = |content: String| {
            div()
                .type_style(text::SECONDARY)
                .text_color(theme.text_muted)
                .child(content)
        };
        let card = div()
            .flex_1()
            .min_w_0()
            .p(CARD_PADDING)
            .flex()
            .flex_col()
            .gap(BASE_08)
            .rounded(radius::LG)
            .border_1()
            .border_color(if current {
                theme.control
            } else {
                theme.border_variant
            })
            .bg(theme.surface)
            .child(
                div()
                    .type_style(text::SECTION)
                    .text_color(theme.text)
                    .child(title),
            )
            .child(paragraph(hint))
            .children(games.map(|games| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(3.))
                    .children(games.names.into_iter().map(|name| {
                        div()
                            .type_style(text::CONTROL)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(theme.text)
                            .truncate()
                            .child(name)
                    }))
                    .children(games.others.map(paragraph))
            }))
            .children(locked.map(|locked| paragraph(locked.into()).mt(BASE_08)))
            .when(!narrow, |card| card.child(div().flex_1()))
            .child(control);
        div()
            .id(("step", number))
            .role(Role::ListItem)
            .aria_label(strings::step_name(number, title, done))
            .aria_description(description)
            .aria_position_in_set(number - 1)
            .relative()
            .flex()
            .gap(BASE_12)
            .when(!narrow, |column| {
                column.flex_1().min_w_0().flex_col().min_h(CARD_HEIGHT)
            })
            .child(track)
            .child(station)
            .child(card)
    }

    fn summary(content: impl Into<SharedString>, theme: &Theme) -> impl IntoElement {
        div()
            .type_style(text::SECONDARY)
            .text_color(theme.text_muted)
            .child(widgets::readable("summary", content))
    }
}

impl Render for FirstLaunch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::of(window, cx);
        let narrow = is_narrow(window);
        let mut scales = [1.; 2];
        for (index, scale) in scales.iter_mut().enumerate() {
            let spring = motion::spring(motion::STEP_DONE, motion::STEP_DONE_BOUNCE);
            *scale = 1. - self.pills[index].spring(spring, Duration::ZERO, window, cx);
        }
        let side = if narrow { BASE_16 } else { BASE_24 };
        let card = if narrow {
            window.viewport_size().width - side * 2. - STATION - BASE_12
        } else {
            (window.viewport_size().width - side * 2. - BASE_16 * 2.) / 3.
        };
        let field = (card - CARD_PADDING * 2. - px(2.)) / window.rem_size();
        self.plan
            .update(cx, |plan, _| plan.set_width(gpui::Rems(field)));
        let model = &self.model;
        let steps = Steps::of(model);
        let followed = followed(model);

        // Un logiciel déjà associé mais non suivi : l'étape dit d'abord quoi en faire.
        let search = self
            .games
            .as_ref()
            .filter(|_| model.rules.is_empty())
            .map(|games| games.read(cx));
        let found: Vec<String> = search
            .and_then(|search| search.list.as_ref())
            .map(|list| list.games.iter().map(|game| game.name.clone()).collect())
            .unwrap_or_default();
        let searching = found.is_empty() && search.is_some_and(|search| search.searching);
        let add = if steps.software {
            let rules: Vec<_> = followed
                .iter()
                .map(|rule| (rule.label.as_str(), rule.plan.as_str()))
                .collect();
            Self::summary(strings::step_add_summary(&rules), &theme).into_any_element()
        } else {
            let add = |id: &'static str, label: &'static str, style, tab| {
                Button::new(id, label, style)
                    .backdrop(theme.surface)
                    .wide()
                    .on_click(cx.listener(move |_, event: &ClickEvent, _, cx| {
                        cx.emit(AddRequested {
                            keyboard: event.is_keyboard(),
                            tab,
                        })
                    }))
            };
            let label = match found.len() {
                0 => strings::ADD_SOFTWARE,
                1 => strings::CHOOSE_ONLY_GAME,
                _ => strings::CHOOSE_GAMES,
            };
            div()
                .flex()
                .flex_col()
                .gap(BASE_08)
                .child(
                    add("first-add", label, ButtonStyle::Primary, AddTab::Games)
                        .icon("plus")
                        .focus(&self.add_focus),
                )
                .when(!found.is_empty(), |actions| {
                    actions.child(add(
                        "first-add-other",
                        strings::ADD_OTHER_SOFTWARE,
                        ButtonStyle::Outlined,
                        AddTab::Applications,
                    ))
                })
                .into_any_element()
        };

        let return_plan = if steps.return_plan {
            let name = usize::try_from(model.return_plan_index)
                .ok()
                .and_then(|index| model.plans.get(index))
                .map(|plan| strings::plan_label(&plan.name))
                .unwrap_or_default();
            Self::summary(name, &theme).into_any_element()
        } else {
            let chosen = self.chosen_plan(cx);
            let confirm_style = if steps.software {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Outlined
            };
            let on_action = Rc::clone(&self.on_action);
            let next = if steps.software {
                self.activate_focus.clone()
            } else {
                self.add_focus.clone()
            };
            div()
                .flex()
                .flex_col()
                .gap(BASE_08)
                .child(self.plan.clone())
                .child(
                    Button::new("confirm-return", strings::CONFIRM, confirm_style)
                        .backdrop(theme.surface)
                        .wide()
                        .disabled(chosen.is_none())
                        .on_click(move |event, window, cx| {
                            if let Some(plan_id) = chosen.clone() {
                                note_validating_input(event.is_keyboard(), cx);
                                on_action(UiAction::SetReturnPlan { plan_id }, cx);
                                window.focus(&next, cx);
                            }
                        }),
                )
                .into_any_element()
        };

        let can_activate = steps.can_activate(model);
        let on_action = Rc::clone(&self.on_action);
        let activate = Button::new(
            "activate",
            strings::ACTIVATE,
            if can_activate {
                ButtonStyle::Primary
            } else {
                ButtonStyle::Outlined
            },
        )
        .backdrop(theme.surface)
        .wide()
        .disabled(!can_activate)
        .focus(&self.activate_focus)
        .on_click(move |_, _, cx| on_action(UiAction::SetAutomation(true), cx))
        .into_any_element();

        let labels: Vec<_> = followed.iter().map(|rule| rule.label.as_str()).collect();
        let current = [steps.software, steps.return_plan, false]
            .iter()
            .position(|done| !done)
            .unwrap_or(2);
        let cards = [
            Step {
                title: strings::ADD_SOFTWARE,
                hint: if !found.is_empty() {
                    strings::games_found(found.len())
                } else if searching {
                    strings::GAMES_LOADING.into()
                } else {
                    add_hint(model).into()
                },
                games: (!found.is_empty()).then(|| FoundGames {
                    names: found.iter().take(NAMED_GAMES).cloned().collect(),
                    others: strings::other_games(found.len().saturating_sub(NAMED_GAMES)),
                }),
                locked: None,
                done: steps.software,
                current: current == 0,
                scale: scales[0],
                control: add,
            },
            Step {
                title: strings::STEP_RETURN,
                hint: return_hint(model).into(),
                games: None,
                locked: None,
                done: steps.return_plan,
                current: current == 1,
                scale: scales[1],
                control: return_plan,
            },
            Step {
                title: strings::ACTIVATE,
                hint: strings::activate_ready(&labels),
                games: None,
                locked: (!steps.software || !steps.return_plan)
                    .then_some(strings::STEP_ACTIVATE_LOCKED),
                done: false,
                current: current == 2,
                scale: 1.,
                control: activate,
            },
        ];
        // La voie porte la couleur du plan actif jusqu'à l'étape en cours.
        let traveled = model
            .observed_mark
            .as_ref()
            .map_or(theme.untaken, |mark| theme.plan(mark.tint));
        let mut list = div()
            .id("getting-started")
            .role(Role::List)
            .aria_label(strings::GETTING_STARTED)
            .aria_size_of_set(3)
            .relative()
            .flex()
            .gap(BASE_16)
            .when(narrow, |list| list.flex_col())
            .when(!narrow, |list| {
                list.child(
                    div()
                        .absolute()
                        .left(-side)
                        .w(side + STATION / 2.)
                        .top((STATION - LINE) / 2.)
                        .h(LINE)
                        .bg(traveled),
                )
            });
        for (index, step) in cards.into_iter().enumerate() {
            let color = if index < current {
                traveled
            } else {
                theme.untaken
            };
            // La voie relie la station suivante ; après la dernière, elle sort de la fenêtre.
            let reach = match index {
                2 if narrow => px(0.),
                2 => side,
                _ if narrow => BASE_16 + STATION / 2.,
                _ => BASE_16,
            };
            list = list.child(Self::step(index + 1, step, (color, reach), narrow, &theme));
        }
        div()
            .flex()
            .flex_col()
            .gap(BASE_12)
            .child(
                div()
                    .id("getting-started-title")
                    .role(Role::Heading)
                    .aria_label(strings::GETTING_STARTED)
                    .type_style(text::TITLE)
                    .text_color(theme.text)
                    .child(strings::GETTING_STARTED),
            )
            .child(list)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(label: &str, enabled: bool, plan_index: i32) -> RuleDisplay {
        RuleDisplay {
            id: 1,
            rank: 1,
            label: label.into(),
            path: String::new(),
            short_path: String::new(),
            plan: "Haute performance".into(),
            plan_index,
            mark: None,
            enabled,
            badge: None,
            state: String::new(),
            accessible_name: String::new(),
        }
    }

    #[test]
    fn activation_waits_for_a_followed_software_and_a_confirmed_return_plan() {
        let mut model = UiDisplayModel::default();
        assert!(shown(&model));
        let steps = Steps::of(&model);
        assert_eq!(
            steps,
            Steps {
                software: false,
                return_plan: false
            }
        );
        assert!(!steps.can_activate(&model));

        // Un logiciel non suivi, ou dont le plan a disparu, ne valide pas l'étape 1.
        model.rules = vec![rule("Blender", false, 0), rule("Krita", true, -1)];
        assert!(!Steps::of(&model).software);
        model.rules.push(rule("Battlefield 6", true, 1));
        assert!(Steps::of(&model).software);
        assert_eq!(followed(&model).len(), 1);
        assert!(!Steps::of(&model).can_activate(&model));

        model.return_plan_confirmed = true;
        model.automation_can_enable = true;
        assert!(Steps::of(&model).can_activate(&model));

        model.automation_enabled = true;
        assert!(!shown(&model));
    }

    #[test]
    fn rules_that_do_not_count_stay_reachable_below_the_steps() {
        let mut model = UiDisplayModel {
            rules: vec![rule("Battlefield 6", true, 1)],
            ..UiDisplayModel::default()
        };
        assert!(!list_shown(&model));
        // Suivre coupé sur le seul logiciel : l'automatisation s'arrête et les étapes
        // reviennent, avec la liste pour le suivre de nouveau.
        model.rules[0].enabled = false;
        assert!(list_shown(&model));
        assert_eq!(add_hint(&model), strings::STEP_ADD_FOLLOW);
        // Suivi, mais son plan a disparu : c'est le plan qu'il faut changer.
        model.rules[0].enabled = true;
        model.rules[0].plan_index = -1;
        assert!(list_shown(&model));
        assert_eq!(add_hint(&model), strings::STEP_ADD_REPLAN);
        model.rules.clear();
        assert_eq!(add_hint(&model), strings::STEP_ADD_HINT);
    }

    #[test]
    fn a_vanished_return_plan_is_not_called_the_missing_normal_plan() {
        let mut model = UiDisplayModel {
            return_plan_index: 0,
            ..UiDisplayModel::default()
        };
        assert_eq!(return_hint(&model), strings::STEP_RETURN_HINT);
        model.return_plan_index = -1;
        assert_eq!(return_hint(&model), strings::STEP_RETURN_MISSING);
        model.return_plan_chosen = true;
        assert_eq!(return_hint(&model), strings::STEP_RETURN_GONE);
        model.return_plan_confirmed = true;
        assert_eq!(return_hint(&model), strings::STEP_RETURN_DONE);
    }

    #[test]
    fn a_read_only_window_never_offers_the_steps() {
        let model = UiDisplayModel {
            read_only: true,
            ..UiDisplayModel::default()
        };
        assert!(!shown(&model));
    }

    #[test]
    fn step_texts_name_the_followed_software() {
        assert_eq!(
            strings::activate_ready(&["Battlefield 6"]),
            "PowerPlanSync changera le plan à l’ouverture de Battlefield\u{a0}6."
        );
        assert_eq!(
            strings::activate_ready(&["Elden Ring"]),
            "PowerPlanSync changera le plan à l’ouverture d’Elden\u{a0}Ring."
        );
        assert_eq!(
            strings::activate_ready(&["Yakuza"]),
            "PowerPlanSync changera le plan à l’ouverture de Yakuza."
        );
        assert_eq!(
            strings::activate_ready(&["Blender", "Krita"]),
            "PowerPlanSync changera le plan à l’ouverture d’un logiciel suivi."
        );
        assert_eq!(
            strings::step_add_summary(&[("Battlefield 6", "Haute performance")]),
            "Battlefield 6 · Haute\u{a0}performance"
        );
        assert_eq!(
            strings::step_add_summary(&[("Blender", "Équilibré"), ("Krita", "Équilibré")]),
            "2 logiciels suivis"
        );
        assert_eq!(
            strings::step_name(2, strings::STEP_RETURN, true),
            "Étape 2 sur 3, Confirmer le plan de retour, terminée"
        );
    }
}
