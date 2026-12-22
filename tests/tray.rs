use power_plan_sync::{
    domain::*,
    interface::tray::{TrayIconState, model},
    presentation::{display, without_control},
};

fn rule(id: u64, label: &str, plan: u128) -> AppRule {
    AppRule {
        id: RuleId(id),
        label: label.into(),
        executable: ExecutablePath(format!(r"C:\Jeux\{label}.exe").encode_utf16().collect()),
        plan: PlanId(plan),
        enabled: true,
        alternatives: vec![],
    }
}

fn applied() -> ViewState {
    ViewState {
        configuration: Configuration {
            rules: vec![rule(1, "Témoin", 2), rule(2, "Blender", 2)],
            return_plan: Some(PlanId(1)),
            automation_enabled: true,
            ..Default::default()
        },
        plans: vec![
            PowerPlan {
                id: PlanId(1),
                name: "Utilisation normale".into(),
            },
            PowerPlan {
                id: PlanId(2),
                name: "Haute performance".into(),
            },
        ],
        observed_plan: Some(PlanId(2)),
        status: Status::Active,
        cycle: Some(Cycle {
            id: 1,
            initial: PlanId(1),
            return_plan: PlanId(1),
            last_confirmed: PlanId(2),
            winner: RuleId(1),
            acquired: true,
        }),
        power_source: PowerSource::Ac,
        open_rules: vec![RuleId(1)],
        poll_processes: true,
        can_exit: false,
    }
}

fn tray(view: &ViewState) -> power_plan_sync::interface::tray::TrayModel {
    model(&display(view, false, false, None))
}

#[test]
fn applied_rule_shows_the_whole_p_and_names_plan_and_reason() {
    let tray = tray(&applied());
    assert_eq!(tray.icon, TrayIconState::Applied);
    assert_eq!(
        tray.tooltip,
        "PowerPlanSync · Haute performance\nAutomatisation active · Témoin est ouvert"
    );
    assert_eq!(tray.status, "Automatisation active · Témoin est ouvert");
    assert!(!tray.paused);
}

#[test]
fn no_applied_rule_shows_the_bar_alone() {
    let mut view = applied();
    view.status = Status::Idle;
    view.cycle = None;
    view.observed_plan = Some(PlanId(1));
    assert_eq!(tray(&view).icon, TrayIconState::Idle);
    view.configuration.paused = true;
    view.status = Status::Paused;
    let paused = tray(&view);
    assert_eq!(paused.icon, TrayIconState::Idle);
    assert!(paused.paused);
    view.status = Status::SessionInactive;
    view.configuration.paused = false;
    assert_eq!(tray(&view).icon, TrayIconState::Idle);
}

#[test]
fn a_choice_made_in_windows_interrupts_the_p() {
    let mut view = applied();
    view.status = Status::ManualOverride;
    let tray = tray(&view);
    assert_eq!(tray.icon, TrayIconState::Suspended);
    assert!(tray.paused);
    assert!(tray.can_pause);
}

#[test]
fn without_control_the_menu_cannot_pause() {
    let mut view = applied();
    view.status = Status::Blocked(Error::InvalidConfiguration("refus".into()));
    let tray = model(&without_control(display(&view, false, false, None)));
    assert!(!tray.can_pause);
}

#[test]
fn only_an_error_that_stops_the_automation_shows_the_cross() {
    let mut view = applied();
    view.status = Status::Blocked(Error::Power("refus".into()));
    view.cycle.as_mut().unwrap().last_confirmed = PlanId(1);
    assert_eq!(tray(&view).icon, TrayIconState::ActionNeeded);
    let warning = Some("Les notifications Windows sont indisponibles.".to_string());
    let failed_action = model(&display(&applied(), false, false, warning.clone()));
    assert_eq!(failed_action.icon, TrayIconState::Applied);
    view.status = Status::ManualOverride;
    let suspended = model(&display(&view, false, false, warning));
    assert_eq!(suspended.icon, TrayIconState::Suspended);
}
