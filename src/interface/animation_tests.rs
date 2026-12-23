use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    AppContext as _, Bounds, Entity, KeyUpEvent, Keystroke, Modifiers, MouseButton, Pixels,
    TestAppContext, VisualTestContext, point, px, size,
};

use crate::game_list::{GameDisplay, GameSearch, GamesPart};
use crate::interface::reveal::press_and_see;
use crate::interface::rule_dialog::{AddTab, RuleDialog, RuleDialogMode};
use crate::interface::software_page::{OtherFileBar, SoftwareEvent, SoftwarePage};
use crate::launchers::Launcher;
use crate::other_file::{OtherFileAnswer, OtherFileDisplay};
use crate::presentation::{
    PlanDisplay, PlanMark, PlanTint, Route, RoutePlan, RouteStep, RuleDisplay, UiAction,
    UiDisplayModel,
};

type Actions = Rc<RefCell<Vec<UiAction>>>;

fn rules(labels: &[&str]) -> Vec<RuleDisplay> {
    labels
        .iter()
        .enumerate()
        .map(|(index, label)| RuleDisplay {
            mark: None,
            id: *label.as_bytes().first().unwrap() as i32,
            rank: index + 1,
            label: (*label).into(),
            path: format!(r"C:\Jeux\{label}.exe"),
            short_path: format!(r"C:\…\{label}.exe"),
            plan: "Haute performance".into(),
            plan_index: 0,
            enabled: true,
            badge: None,
            state: String::new(),
            accessible_name: (*label).into(),
        })
        .collect()
}

fn model(labels: &[&str]) -> UiDisplayModel {
    UiDisplayModel {
        observed_plan: "Utilisation normale".into(),
        automation_enabled: true,
        automation_can_enable: true,
        return_plan_index: 0,
        return_plan_confirmed: true,
        return_plan_chosen: true,
        plans: vec![PlanDisplay {
            mark: PlanMark {
                tint: PlanTint::High,
                initials: "H".into(),
            },
            id: "hp".into(),
            name: "Haute performance".into(),
        }],
        rules: rules(labels),
        ..UiDisplayModel::default()
    }
}

const BLENDER: i32 = 'B' as i32;

fn open_page(
    cx: &mut TestAppContext,
    model: UiDisplayModel,
) -> (Entity<SoftwarePage>, &mut VisualTestContext, Actions) {
    let actions = Actions::default();
    let sent = Rc::clone(&actions);
    let (page, cx) = cx.add_window_view(move |_, _| {
        SoftwarePage::new(model, move |action, _| sent.borrow_mut().push(action))
    });
    (page, cx, actions)
}

fn set_model(page: &Entity<SoftwarePage>, model: UiDisplayModel, cx: &mut VisualTestContext) {
    page.update(cx, |page, cx| page.set_model(model, cx));
    cx.run_until_parked();
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} is not drawn"))
}

fn top(cx: &mut VisualTestContext, selector: &'static str) -> f32 {
    f32::from(bounds(cx, selector).origin.y)
}

fn next_frame_requested(cx: &mut VisualTestContext, after: Duration) -> bool {
    cx.executor().advance_clock(after);
    let requested = cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    requested > 0
}

fn assert_at_rest(cx: &mut VisualTestContext) {
    assert!(
        !next_frame_requested(cx, Duration::from_millis(16)),
        "still animating"
    );
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let center = bounds(cx, selector).center();
    cx.simulate_click(center, Modifiers::none());
}

fn focus_then_press_enter(cx: &mut VisualTestContext, selector: &'static str) {
    let center = bounds(cx, selector).center();
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(point(px(1.), px(1.)), MouseButton::Left, Modifiers::none());
    assert!(cx.update(|window, cx| window.focused(cx)).is_some());
    cx.simulate_keystrokes("enter");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("enter").unwrap(),
    });
}

fn assert_close(actual: f32, expected: f32) {
    assert!(
        (actual - expected).abs() < 0.5,
        "{actual} is not {expected}"
    );
}

fn reduce_motion(cx: &mut TestAppContext) {
    cx.update(|cx| cx.set_reduce_motion(true));
}

fn remove_blender(page: &Entity<SoftwarePage>, cx: &mut VisualTestContext, actions: &Actions) {
    assert_eq!(
        actions.borrow().as_slice(),
        [UiAction::DeleteRule { rule_id: BLENDER }]
    );
    let mut removed = model(&["Atom", "Cubase"]);
    removed.removed = Some("Blender".into());
    set_model(page, removed, cx);
}

#[gpui::test]
fn the_removal_message_slides_in_after_a_click(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    click(cx, "delete-66");
    remove_blender(&page, cx, &actions);
    let entering = top(cx, "removal");
    let focused = cx.update(|window, cx| window.focused(cx));
    assert!(next_frame_requested(cx, Duration::from_millis(50)));
    let midway = top(cx, "removal");
    next_frame_requested(cx, Duration::from_millis(200));
    assert_at_rest(cx);
    let rest = top(cx, "removal");
    assert_close(entering - rest, 4.);
    assert!(
        rest < midway && midway < entering,
        "{entering} {midway} {rest}"
    );
    assert_eq!(cx.update(|window, cx| window.focused(cx)), focused);
}

#[gpui::test]
fn the_removal_message_appears_at_rest_after_a_key(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    focus_then_press_enter(cx, "delete-66");
    remove_blender(&page, cx, &actions);
    let shown = top(cx, "removal");
    assert_at_rest(cx);
    assert_eq!(top(cx, "removal"), shown);
}

#[gpui::test]
fn the_removal_message_appears_at_rest_with_reduced_motion(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    click(cx, "delete-66");
    remove_blender(&page, cx, &actions);
    let shown = top(cx, "removal");
    assert_at_rest(cx);
    assert_eq!(top(cx, "removal"), shown);
}

#[gpui::test]
fn a_second_removal_keeps_the_message_in_place(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    click(cx, "delete-66");
    remove_blender(&page, cx, &actions);
    while next_frame_requested(cx, Duration::from_millis(50)) {}
    let rest = top(cx, "removal");
    click(cx, "delete-65");
    let mut second = model(&["Cubase"]);
    second.removed = Some("Atom".into());
    set_model(&page, second, cx);
    assert_at_rest(cx);
    assert!(top(cx, "removal") < rest, "the list above lost a row");
}

struct Rows {
    atom: f32,
    blender: f32,
}

fn move_blender_up(page: &Entity<SoftwarePage>, cx: &mut VisualTestContext, actions: &Actions) {
    assert_eq!(
        actions.borrow().as_slice(),
        [UiAction::MoveRuleUp { rule_id: BLENDER }]
    );
    set_model(page, model(&["Blender", "Atom", "Cubase"]), cx);
}

fn rows(cx: &mut VisualTestContext) -> Rows {
    Rows {
        atom: top(cx, "rule-65"),
        blender: top(cx, "rule-66"),
    }
}

fn assert_swapped(cx: &mut VisualTestContext, before: &Rows) {
    let after = rows(cx);
    assert_close(after.blender, before.atom);
    assert_close(after.atom, before.atom + (before.blender - before.atom));
}

#[gpui::test]
fn rows_swap_by_sliding_after_a_click(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    let before = rows(cx);
    click(cx, "up-66");
    move_blender_up(&page, cx, &actions);
    let start = rows(cx);
    assert_close(start.blender, before.blender);
    assert_close(start.atom, before.atom);

    assert!(next_frame_requested(cx, Duration::from_millis(30)));
    let early = rows(cx);
    assert!(
        early.blender < before.blender,
        "the rising row leaves first"
    );
    assert_close(early.atom, before.atom);

    assert!(next_frame_requested(cx, Duration::from_millis(60)));
    let midway = rows(cx);
    assert!(midway.blender > before.atom && midway.atom > before.atom);

    while next_frame_requested(cx, Duration::from_millis(50)) {}
    assert_swapped(cx, &before);
}

#[gpui::test]
fn rows_swap_at_once_after_a_key(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    let before = rows(cx);
    focus_then_press_enter(cx, "up-66");
    move_blender_up(&page, cx, &actions);
    assert_swapped(cx, &before);
    assert_at_rest(cx);
}

#[gpui::test]
fn rows_swap_at_once_with_reduced_motion(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (page, cx, actions) = open_page(cx, model(&["Atom", "Blender", "Cubase"]));
    let before = rows(cx);
    click(cx, "up-66");
    move_blender_up(&page, cx, &actions);
    assert_swapped(cx, &before);
    assert_at_rest(cx);
}

#[gpui::test]
fn add_software_says_whether_a_key_pressed_it(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, model(&["Atom"]));
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = Rc::clone(&events);
    cx.update(|_, cx| {
        cx.subscribe(&page, move |_, event: &SoftwareEvent, _| {
            seen.borrow_mut().push(*event)
        })
        .detach()
    });
    click(cx, "add");
    focus_then_press_enter(cx, "add");
    assert_eq!(
        events.borrow().as_slice(),
        [
            SoftwareEvent::Add {
                keyboard: false,
                tab: AddTab::Games
            },
            SoftwareEvent::Add {
                keyboard: true,
                tab: AddTab::Games
            }
        ]
    );
}

fn open_dialog(cx: &mut TestAppContext, animate: bool) -> &mut VisualTestContext {
    let model = model(&["Atom"]);
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let games = cx.new(|_| GameSearch::default());
        let mode = RuleDialogMode::Add(AddTab::Games);
        RuleDialog::new(mode, &model, games, animate, |_, _| {}, window, cx)
    });
    cx
}

#[gpui::test]
fn the_add_dialog_slides_over_when_opened_by_a_click(cx: &mut TestAppContext) {
    let cx = open_dialog(cx, true);
    let entering = top(cx, "rule-dialog");
    assert!(next_frame_requested(cx, Duration::from_millis(100)));
    let midway = top(cx, "rule-dialog");
    while next_frame_requested(cx, Duration::from_millis(100)) {}
    let rest = top(cx, "rule-dialog");
    assert_close(entering - rest, 6.);
    assert!(
        rest < midway && midway < entering,
        "{entering} {midway} {rest}"
    );
}

#[gpui::test]
fn the_add_dialog_appears_at_rest_when_opened_by_a_key(cx: &mut TestAppContext) {
    let cx = open_dialog(cx, false);
    let shown = top(cx, "rule-dialog");
    assert_at_rest(cx);
    assert_eq!(top(cx, "rule-dialog"), shown);
}

#[gpui::test]
fn the_add_dialog_appears_at_rest_with_reduced_motion(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let cx = open_dialog(cx, true);
    let shown = top(cx, "rule-dialog");
    assert_at_rest(cx);
    assert_eq!(top(cx, "rule-dialog"), shown);
}

fn getting_started() -> UiDisplayModel {
    UiDisplayModel {
        automation_enabled: false,
        return_plan_confirmed: false,
        ..model(&["Atom"])
    }
}

fn confirm_return_plan(page: &Entity<SoftwarePage>, cx: &mut VisualTestContext, actions: &Actions) {
    assert_eq!(
        actions.borrow().as_slice(),
        [UiAction::SetReturnPlan {
            plan_id: "hp".into()
        }]
    );
    set_model(
        page,
        UiDisplayModel {
            return_plan_confirmed: true,
            ..getting_started()
        },
        cx,
    );
}

fn pill(cx: &mut VisualTestContext) -> f32 {
    f32::from(bounds(cx, "step-done-2").size.width)
}

#[gpui::test]
fn a_validated_step_pill_springs_in_after_a_click(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, getting_started());
    click(cx, "confirm-return");
    confirm_return_plan(&page, cx, &actions);
    assert!(
        pill(cx) < 3.,
        "the pill starts from nothing, its border aside"
    );
    let mut sizes = Vec::new();
    while next_frame_requested(cx, Duration::from_millis(16)) {
        sizes.push(pill(cx));
    }
    assert!(
        sizes.iter().any(|size| (7. ..23.).contains(size)),
        "the pill grows: {sizes:?}"
    );
    assert_close(pill(cx), 30.);
}

#[gpui::test]
fn a_validated_step_pill_appears_at_rest_after_a_key(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, getting_started());
    focus_then_press_enter(cx, "confirm-return");
    confirm_return_plan(&page, cx, &actions);
    assert_close(pill(cx), 30.);
    assert_at_rest(cx);
}

#[gpui::test]
fn a_pill_validated_by_a_key_stays_at_rest_after_a_later_mouse_move(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, getting_started());
    focus_then_press_enter(cx, "confirm-return");
    cx.simulate_mouse_move(point(px(10.), px(10.)), None, Modifiers::default());
    confirm_return_plan(&page, cx, &actions);
    assert_close(pill(cx), 30.);
    assert_at_rest(cx);
}

#[gpui::test]
fn a_validated_step_pill_appears_at_rest_with_reduced_motion(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (page, cx, actions) = open_page(cx, getting_started());
    click(cx, "confirm-return");
    confirm_return_plan(&page, cx, &actions);
    assert_close(pill(cx), 30.);
    assert_at_rest(cx);
}

fn blender_followed(followed: bool) -> UiDisplayModel {
    let mut model = model(&["Atom", "Blender", "Cubase"]);
    model.rules[1].enabled = followed;
    model
}

fn follow_blender(
    followed: bool,
    page: &Entity<SoftwarePage>,
    cx: &mut VisualTestContext,
    actions: &Actions,
) {
    assert_eq!(
        actions.borrow().last(),
        Some(&UiAction::SetRuleEnabled {
            rule_id: BLENDER,
            enabled: followed,
        })
    );
    set_model(page, blender_followed(followed), cx);
}

fn knob(cx: &mut VisualTestContext) -> f32 {
    f32::from(bounds(cx, "follow-66-knob").origin.x)
}

#[gpui::test]
fn the_switch_knob_slides_after_a_click(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, blender_followed(true));
    let on = knob(cx);
    click(cx, "follow-66");
    let focused = cx.update(|window, cx| window.focused(cx));
    follow_blender(false, &page, cx, &actions);
    assert_close(knob(cx), on);
    assert!(next_frame_requested(cx, Duration::from_millis(70)));
    let midway = knob(cx);
    while next_frame_requested(cx, Duration::from_millis(16)) {}
    let off = knob(cx);
    assert_close(on - off, 18.);
    assert!(off < midway && midway < on, "{on} {midway} {off}");
    assert_eq!(cx.update(|window, cx| window.focused(cx)), focused);
}

#[gpui::test]
fn the_switch_knob_moves_at_once_after_a_key(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, blender_followed(true));
    let on = knob(cx);
    focus_then_press_enter(cx, "follow-66");
    follow_blender(false, &page, cx, &actions);
    assert_close(on - knob(cx), 18.);
    assert_at_rest(cx);
}

#[gpui::test]
fn the_switch_knob_moves_at_once_with_reduced_motion(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (page, cx, actions) = open_page(cx, blender_followed(true));
    let on = knob(cx);
    click(cx, "follow-66");
    follow_blender(false, &page, cx, &actions);
    assert_close(on - knob(cx), 18.);
    assert_at_rest(cx);
}

#[gpui::test]
fn the_switch_knob_moves_at_once_when_the_change_comes_from_elsewhere(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, blender_followed(true));
    let on = knob(cx);
    set_model(&page, blender_followed(false), cx);
    assert_close(on - knob(cx), 18.);
    assert_at_rest(cx);
}

#[gpui::test]
fn a_second_click_sends_the_knob_back_from_where_it_is(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_page(cx, blender_followed(true));
    let on = knob(cx);
    click(cx, "follow-66");
    follow_blender(false, &page, cx, &actions);
    assert!(next_frame_requested(cx, Duration::from_millis(70)));
    let midway = knob(cx);
    click(cx, "follow-66");
    follow_blender(true, &page, cx, &actions);
    assert_close(knob(cx), midway);
    assert!(next_frame_requested(cx, Duration::from_millis(40)));
    let returning = knob(cx);
    assert!(
        midway < returning && returning < on,
        "{midway} {returning} {on}"
    );
    next_frame_requested(cx, Duration::from_millis(50));
    assert_at_rest(cx);
    assert_close(knob(cx), on);
}

fn route_step(when: &str, what: &str) -> RouteStep {
    RouteStep {
        when: when.into(),
        what: what.into(),
        plan: Some(route_plan()),
        shows_plan: false,
    }
}

fn route_plan() -> RoutePlan {
    RoutePlan {
        name: "Haute performance".into(),
        mark: None,
    }
}

fn waiting() -> UiDisplayModel {
    UiDisplayModel {
        route: Some(Route::Waiting {
            now: route_step("Maintenant", "Plan de retour"),
            aside: false,
            next: Some(route_step(
                "À la prochaine ouverture",
                "Plan du logiciel suivi",
            )),
            main: route_plan(),
        }),
        ..model(&["Atom", "Blender"])
    }
}

fn opened(label: &str) -> UiDisplayModel {
    UiDisplayModel {
        route: Some(Route::Cycle {
            now: route_step("Maintenant", label),
            next: None,
            back: route_step("Quand il sera fermé", ""),
        }),
        ..waiting()
    }
}

/// Ce qui n'attend pas l'image suivante est déjà à sa place.
fn assert_route_at_once(cx: &mut VisualTestContext) {
    bounds(cx, "route");
    assert_at_rest(cx);
}

#[gpui::test]
fn the_route_opens_when_a_followed_software_starts(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, waiting());
    assert_route_at_once(cx);
    // Le changement passe par « en cours » : le schéma précédent reste jusqu'à la décision.
    set_model(
        &page,
        UiDisplayModel {
            route: None,
            route_settling: true,
            ..waiting()
        },
        cx,
    );
    assert_route_at_once(cx);
    set_model(&page, opened("Atom"), cx);
    assert!(next_frame_requested(cx, Duration::from_millis(125)));
    assert!(next_frame_requested(cx, Duration::from_millis(100)));
    next_frame_requested(cx, Duration::from_millis(50));
    assert_at_rest(cx);
}

#[gpui::test]
fn the_route_is_in_place_at_launch_and_back_on_the_page(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, opened("Atom"));
    assert_route_at_once(cx);
    set_model(&page, waiting(), cx);
    // L'ouverture arrive pendant qu'une autre page est affichée.
    page.update(cx, |page, cx| {
        page.set_model(opened("Atom"), cx);
        page.settle();
    });
    cx.run_until_parked();
    assert_route_at_once(cx);
}

#[gpui::test]
fn the_route_does_not_open_after_a_pause_or_a_list_change(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, waiting());
    let paused = UiDisplayModel {
        paused: true,
        ..waiting()
    };
    set_model(&page, paused, cx);
    set_model(&page, waiting(), cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    set_model(&page, opened("Atom"), cx);
    assert_route_at_once(cx);

    let mut unfollowed = waiting();
    unfollowed.rules[0].enabled = false;
    set_model(&page, unfollowed, cx);
    set_model(&page, waiting(), cx);
    set_model(&page, opened("Atom"), cx);
    assert_route_at_once(cx);

    // Le geste est passé : l'ouverture suivante s'anime.
    set_model(&page, waiting(), cx);
    cx.executor().advance_clock(Duration::from_secs(3));
    set_model(&page, opened("Atom"), cx);
    assert!(next_frame_requested(cx, Duration::from_millis(125)));
}

#[gpui::test]
fn the_simulated_software_opens_the_route_by_click_not_by_key(cx: &mut TestAppContext) {
    let demo = |model: UiDisplayModel| UiDisplayModel {
        demo_mode: true,
        ..model
    };
    let (page, cx, _) = open_page(cx, demo(waiting()));
    focus_then_press_enter(cx, "demo-run");
    set_model(&page, demo(opened("Atom")), cx);
    assert_route_at_once(cx);
    set_model(&page, demo(waiting()), cx);
    cx.executor().advance_clock(Duration::from_secs(3));
    click(cx, "demo-run");
    set_model(&page, demo(opened("Atom")), cx);
    assert!(next_frame_requested(cx, Duration::from_millis(125)));
}

#[gpui::test]
fn the_route_changes_at_once_with_reduced_motion_or_in_a_narrow_window(cx: &mut TestAppContext) {
    reduce_motion(cx);
    let (page, cx, _) = open_page(cx, waiting());
    set_model(&page, opened("Atom"), cx);
    assert_route_at_once(cx);
    cx.update(|_, cx| cx.set_reduce_motion(false));
    set_model(&page, waiting(), cx);
    cx.simulate_resize(gpui::size(px(500.), px(700.)));
    set_model(&page, opened("Atom"), cx);
    assert_route_at_once(cx);
}

#[gpui::test]
fn a_change_during_the_opening_shows_the_new_state_at_once(cx: &mut TestAppContext) {
    let (page, cx, _) = open_page(cx, waiting());
    set_model(&page, opened("Atom"), cx);
    assert!(next_frame_requested(cx, Duration::from_millis(100)));
    set_model(&page, opened("Blender"), cx);
    // L'image demandée avant le changement ne relance rien.
    next_frame_requested(cx, Duration::from_millis(16));
    assert_route_at_once(cx);
    // La fin d'un cycle ne s'anime pas non plus.
    set_model(&page, waiting(), cx);
    assert_route_at_once(cx);
}

fn other_file(id: u32) -> OtherFileDisplay {
    OtherFileDisplay {
        id,
        label: "Atom".into(),
        followed: "atom.exe".into(),
        opened: "atom_dx11.exe".into(),
        plan_unchanged: true,
    }
}

fn open_bar(cx: &mut TestAppContext) -> (Entity<SoftwarePage>, &mut VisualTestContext, Actions) {
    let actions = Actions::default();
    let sent = Rc::clone(&actions);
    let page = cx.new(|_| {
        SoftwarePage::new(model(&["Atom"]), move |action, _| {
            sent.borrow_mut().push(action)
        })
    });
    let shown = page.clone();
    let (_, cx) = cx.add_window_view(move |_, cx| OtherFileBar::new(shown, cx));
    (page, cx, actions)
}

#[gpui::test]
fn another_file_slides_in_once_and_its_buttons_answer_it(cx: &mut TestAppContext) {
    let (page, cx, actions) = open_bar(cx);
    assert!(cx.debug_bounds("other-file").is_none());
    let mut reported = model(&["Atom"]);
    reported.other_file = Some(other_file(3));
    set_model(&page, reported.clone(), cx);
    let entering = top(cx, "other-file");
    assert!(next_frame_requested(cx, Duration::from_millis(250)));
    let rest = top(cx, "other-file");
    assert!(entering > rest);
    // Le plan change ensuite : le même message ne rejoue pas son entrée.
    reported.other_file.as_mut().unwrap().plan_unchanged = false;
    set_model(&page, reported, cx);
    assert_eq!(top(cx, "other-file"), rest);
    click(cx, "keep-file");
    click(cx, "replace-file");
    let answer = |answer| UiAction::AnswerOtherFile { id: 3, answer };
    assert_eq!(
        actions.borrow().as_slice(),
        [
            answer(OtherFileAnswer::Keep),
            answer(OtherFileAnswer::Replace)
        ]
    );
}

#[gpui::test]
fn another_file_leaves_room_for_the_page_and_scrolls_to_its_focused_button(
    cx: &mut TestAppContext,
) {
    let (page, cx, _) = open_bar(cx);
    cx.simulate_resize(size(px(360.), px(420.)));
    let mut reported = model(&["Atom"]);
    reported.other_file = Some(other_file(1));
    set_model(&page, reported, cx);
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    let bar = cx.debug_bounds("scrolling-other-file-bar").unwrap();
    assert!(bar.size.height <= px(190.), "{bar:?}");
    assert!(cx.debug_bounds("keep-file").unwrap().bottom() > bar.bottom());
    cx.simulate_keystrokes("f13");
    for _ in 0..2 {
        cx.update(|window, cx| window.focus_next(cx));
        assert!(press_and_see("f13", "scrolling-other-file-bar", cx));
    }
    assert!(cx.debug_bounds("keep-file").unwrap().bottom() <= bar.bottom());
}

#[gpui::test]
fn an_undoable_removal_hides_the_other_file_until_it_ends(cx: &mut TestAppContext) {
    let (page, cx, _) = open_bar(cx);
    let mut reported = model(&["Atom"]);
    reported.other_file = Some(other_file(1));
    reported.removed = Some("Blender".into());
    set_model(&page, reported.clone(), cx);
    assert!(cx.debug_bounds("other-file").is_none());
    reported.removed = None;
    set_model(&page, reported, cx);
    let shown = top(cx, "other-file");
    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    assert_eq!(top(cx, "other-file"), shown, "an old message does not move");
}

fn first_steps(cx: &mut TestAppContext, count: usize) -> (&mut VisualTestContext, Events) {
    let search = cx.new(|_| GameSearch::default());
    let mut model = model(&[]);
    model.automation_enabled = false;
    let actions = Actions::default();
    let (sent, games) = (Rc::clone(&actions), search.clone());
    let (page, cx) = cx.add_window_view(move |_, _| {
        SoftwarePage::new(model, move |action, _| sent.borrow_mut().push(action)).with_games(games)
    });
    assert_eq!(actions.borrow().as_slice(), [UiAction::RequestGames]);
    let events = Events::default();
    let seen = Rc::clone(&events);
    cx.update(|_, cx| {
        cx.subscribe(&page, move |_, event: &SoftwareEvent, _| {
            seen.borrow_mut().push(*event)
        })
        .detach()
    });
    let games = (0..count)
        .map(|id| GameDisplay {
            id: id as u32,
            name: format!("Jeu {id}"),
            launcher: Launcher::Steam,
            files: vec![],
            proposed: None,
            followed: None,
        })
        .collect();
    search.update(cx, |search, cx| {
        search.receive(GamesPart {
            list: 1,
            games,
            last: true,
        });
        cx.notify();
    });
    cx.run_until_parked();
    (cx, events)
}

type Events = Rc<RefCell<Vec<SoftwareEvent>>>;

#[gpui::test]
fn the_first_step_opens_the_tab_its_button_names(cx: &mut TestAppContext) {
    let (cx, events) = first_steps(cx, 4);
    click(cx, "first-add");
    click(cx, "first-add-other");
    let add = |tab| SoftwareEvent::Add {
        keyboard: false,
        tab,
    };
    assert_eq!(
        events.borrow().as_slice(),
        [add(AddTab::Games), add(AddTab::Applications)]
    );
}

#[gpui::test]
fn without_a_game_the_first_step_keeps_one_button(cx: &mut TestAppContext) {
    let (cx, _) = first_steps(cx, 0);
    assert!(cx.debug_bounds("first-add").is_some());
    assert!(cx.debug_bounds("first-add-other").is_none());
}
