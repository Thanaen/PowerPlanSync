use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    AppContext as _, Entity, KeyUpEvent, Keystroke, ScrollDelta, ScrollWheelEvent, TestAppContext,
    VisualTestContext, point, px, size,
};

use crate::game_list::{GameChoice, GameFile, GameSearch, GamesPart, Listing, demo_catalogue};
use crate::interface::reveal;
use crate::interface::rule_dialog::{self, AddTab, RuleDialog, RuleDialogEvent, RuleDialogMode};
use crate::interface::{text_input, widgets};
use crate::presentation::{PlanDisplay, RuleDisplay, RunningAppDisplay, UiAction, UiDisplayModel};

#[derive(Default)]
struct Seen {
    actions: Vec<UiAction>,
    closed: usize,
}

fn plan(id: &str, name: &str) -> PlanDisplay {
    PlanDisplay {
        mark: crate::presentation::PlanMark {
            tint: crate::presentation::PlanTint::High,
            initials: "H".into(),
        },
        id: id.into(),
        name: name.into(),
    }
}

/// **Modifier** Atom, le focus sur **Nom affiché** ; Tab passe à **Plan pendant l'exécution**.
fn edit_atom(cx: &mut TestAppContext) -> (&mut VisualTestContext, Rc<RefCell<Seen>>) {
    let (cx, seen, _) = edit(false, cx);
    cx.simulate_keystrokes("tab");
    (cx, seen)
}

fn edit(
    missing: bool,
    cx: &mut TestAppContext,
) -> (
    &mut VisualTestContext,
    Rc<RefCell<Seen>>,
    gpui::Entity<RuleDialog>,
) {
    cx.update(|cx| {
        widgets::bind_keys(cx);
        text_input::bind_keys(cx);
        rule_dialog::bind_keys(cx);
    });
    let model = UiDisplayModel {
        plans: vec![
            plan("hp", "Haute performance"),
            plan("eco", "Économies d'énergie"),
        ],
        ..UiDisplayModel::default()
    };
    let rule = RuleDisplay {
        mark: None,
        id: 1,
        rank: 1,
        label: "Atom".into(),
        path: r"C:\Jeux\Atom.exe".into(),
        plan_index: 0,
        ..RuleDisplay::default()
    };
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (sent, closed) = (Rc::clone(&seen), Rc::clone(&seen));
    let (dialog, cx) = cx.add_window_view(move |window, cx| {
        RuleDialog::new(
            RuleDialogMode::Edit {
                rule: Box::new(rule),
                missing,
            },
            &model,
            cx.new(|_| GameSearch::default()),
            false,
            move |action, _| sent.borrow_mut().actions.push(action),
            window,
            cx,
        )
    });
    cx.update(|_, cx| {
        cx.subscribe(&dialog, move |_, RuleDialogEvent::Closed, _| {
            closed.borrow_mut().closed += 1
        })
        .detach()
    });
    (cx, seen, dialog)
}

fn saved_with(plan_id: &str) -> UiAction {
    UiAction::UpdateRule {
        rule_id: 1,
        label: "Atom".into(),
        path: r"C:\Jeux\Atom.exe".into(),
        plan_id: plan_id.into(),
    }
}

#[gpui::test]
fn enter_on_the_closed_plan_list_saves_the_dialog(cx: &mut TestAppContext) {
    let (cx, seen) = edit_atom(cx);
    cx.simulate_keystrokes("enter");
    assert_eq!(seen.borrow().actions, [saved_with("hp")]);
}

#[gpui::test]
fn space_opens_the_plan_list_and_enter_chooses_before_saving(cx: &mut TestAppContext) {
    let (cx, seen) = edit_atom(cx);
    cx.simulate_keystrokes("space down enter");
    assert!(seen.borrow().actions.is_empty(), "Enter chose a plan");
    cx.simulate_keystrokes("enter");
    assert_eq!(seen.borrow().actions, [saved_with("eco")]);
}

#[gpui::test]
fn escape_closes_the_open_plan_list_then_the_dialog(cx: &mut TestAppContext) {
    let (cx, seen) = edit_atom(cx);
    cx.simulate_keystrokes("down escape");
    assert_eq!(seen.borrow().closed, 0);
    cx.simulate_keystrokes("escape");
    assert_eq!(seen.borrow().closed, 1);
    assert!(seen.borrow().actions.is_empty());
}

struct Added {
    dialog: Entity<RuleDialog>,
    search: Entity<GameSearch>,
    seen: Rc<RefCell<Seen>>,
}

/// Les six jeux de la démonstration ; Hollow Bloom (2) est déjà suivi.
fn demo_games() -> Vec<crate::game_list::GameDisplay> {
    let executable =
        |path: &str| crate::domain::ExecutablePath(path.to_uppercase().encode_utf16().collect());
    let rule = crate::domain::AppRule {
        id: crate::domain::RuleId(1),
        label: "Hollow Bloom".into(),
        executable: executable(r"D:\Jeux\Steam\steamapps\common\Hollow Bloom\HollowBloom.exe"),
        plan: crate::domain::PlanId(1),
        enabled: true,
        alternatives: vec![],
    };
    Listing::new(demo_catalogue().games, |path| {
        Some(executable(path.to_str()?))
    })
    .display(&[rule])
}

/// **Ajouter un logiciel** sur ses jeux, le focus sur **Filtrer les jeux**.
fn add_games(cx: &mut TestAppContext) -> (&mut VisualTestContext, Added) {
    cx.update(|cx| {
        widgets::bind_keys(cx);
        text_input::bind_keys(cx);
        rule_dialog::bind_keys(cx);
    });
    let model = UiDisplayModel {
        plans: vec![plan("hp", "Haute performance"), plan("eco", "Économies")],
        ..UiDisplayModel::default()
    };
    let search = cx.new(|_| GameSearch::default());
    let seen = Rc::new(RefCell::new(Seen::default()));
    let (sent, games) = (Rc::clone(&seen), search.clone());
    let (dialog, cx) = cx.add_window_view(move |window, cx| {
        RuleDialog::new(
            RuleDialogMode::Add(AddTab::Games),
            &model,
            games,
            false,
            move |action, _| sent.borrow_mut().actions.push(action),
            window,
            cx,
        )
    });
    let added = Added {
        dialog,
        search,
        seen,
    };
    (cx, added)
}

impl Added {
    fn receive(
        &self,
        list: u32,
        games: Vec<crate::game_list::GameDisplay>,
        cx: &mut VisualTestContext,
    ) {
        self.search.update(cx, |search, cx| {
            search.receive(GamesPart {
                list,
                games,
                last: true,
            });
            cx.notify();
        });
        cx.run_until_parked();
    }

    fn choose_plan(&self, cx: &mut VisualTestContext) {
        self.dialog
            .update(cx, |dialog, cx| dialog.select_plan(0, cx));
    }

    fn count(&self, cx: &mut VisualTestContext) -> usize {
        self.dialog
            .read_with(cx, |dialog, cx| dialog.games().read(cx).count())
    }

    /// Les actions envoyées depuis la dernière lecture.
    fn sent(&self) -> Vec<UiAction> {
        std::mem::take(&mut self.seen.borrow_mut().actions)
    }
}

/// Espace agit au relâchement.
fn space(cx: &mut VisualTestContext) {
    cx.simulate_keystrokes("space");
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse("space").unwrap(),
    });
}

fn candidate(game: u32, file: u32) -> GameChoice {
    GameChoice {
        game,
        file: GameFile::Candidate(file),
    }
}

#[gpui::test]
fn space_checks_games_and_enter_adds_them_all(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    assert_eq!(added.sent(), [UiAction::RequestGames]);
    added.receive(4, demo_games(), cx);
    added.choose_plan(cx);
    cx.simulate_keystrokes("enter");
    assert!(added.sent().is_empty(), "no game is checked");
    // Cendres du Nord, puis la case et le fichier d'Échos de Verre.
    cx.simulate_keystrokes("tab");
    space(cx);
    cx.simulate_keystrokes("tab");
    space(cx);
    assert_eq!(added.count(cx), 2);
    cx.simulate_keystrokes("enter");
    assert!(added.sent().is_empty(), "one file is still missing");
    // Le focus est venu sur **Choisir le fichier** : le deuxième candidat.
    cx.simulate_keystrokes("down down enter");
    assert!(added.sent().is_empty(), "Enter chose a file");
    cx.simulate_keystrokes("enter");
    assert_eq!(
        added.sent(),
        [UiAction::AddGames {
            list: 4,
            games: vec![candidate(0, 0), candidate(1, 1)],
            plan_id: "hp".into(),
        }]
    );
}

#[gpui::test]
fn opening_the_file_list_leaves_the_box_alone_and_escape_closes_it_first(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    let closed = Rc::clone(&added.seen);
    cx.update(|_, cx| {
        cx.subscribe(&added.dialog, move |_, RuleDialogEvent::Closed, _| {
            closed.borrow_mut().closed += 1
        })
        .detach()
    });
    added.receive(1, demo_games(), cx);
    cx.simulate_keystrokes("tab tab tab space");
    assert!(
        added
            .dialog
            .read_with(cx, |dialog, cx| dialog.games().read(cx).menu_is_open())
    );
    assert_eq!(added.count(cx), 0);
    cx.simulate_keystrokes("escape");
    assert_eq!(added.seen.borrow().closed, 0);
    cx.simulate_keystrokes("escape");
    assert_eq!(added.seen.borrow().closed, 1);
}

#[gpui::test]
fn another_file_answers_only_the_game_that_asked_for_it(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    added.choose_plan(cx);
    let games = added
        .dialog
        .read_with(cx, |dialog, _| dialog.games().clone());
    // Rallye Boréal (4) n'a aucun candidat : seulement **Autre fichier…**.
    games.update(cx, |games, cx| {
        games.toggle(4, cx);
        games.choose_file(4, 0, cx);
    });
    let sent = added.sent();
    let Some(UiAction::BrowseForExecutable { request }) = sent.last() else {
        panic!("{sent:?}")
    };
    // Une nouvelle liste arrive pendant que le sélecteur est ouvert.
    added.receive(2, demo_games().split_off(3), cx);
    added.dialog.update(cx, |dialog, cx| {
        dialog.set_executable(request + 1, r"D:\autre.exe".into(), "autre".into(), cx);
        dialog.set_executable(*request, r"D:\rallye.exe".into(), "rallye".into(), cx);
    });
    cx.simulate_keystrokes("enter");
    assert_eq!(
        added.sent(),
        [UiAction::AddGames {
            list: 2,
            games: vec![GameChoice {
                game: 4,
                file: GameFile::Other(r"D:\rallye.exe".into()),
            }],
            plan_id: "hp".into(),
        }]
    );
}

#[gpui::test]
fn a_followed_game_cannot_be_checked_and_a_filter_keeps_the_choice(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    let games = added
        .dialog
        .read_with(cx, |dialog, _| dialog.games().clone());
    games.update(cx, |games, cx| {
        games.toggle(2, cx);
        games.toggle(0, cx);
    });
    assert_eq!(added.count(cx), 1);
    cx.simulate_input("ECHOS");
    assert!(cx.debug_bounds("game-1").is_some());
    assert!(cx.debug_bounds("game-0").is_none());
    assert_eq!(added.count(cx), 1);
    // Tab passe du filtre à la seule ligne affichée.
    cx.simulate_keystrokes("tab");
    space(cx);
    assert_eq!(added.count(cx), 2);
}

#[gpui::test]
fn a_browsed_file_from_the_games_tab_shows_in_the_applications_tab(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    added.choose_plan(cx);
    added.dialog.update(cx, |dialog, cx| {
        dialog
            .games()
            .clone()
            .update(cx, |games, cx| games.toggle(0, cx))
    });
    added.sent();
    let browse = cx.debug_bounds("browse").expect("browse").center();
    cx.simulate_click(browse, gpui::Modifiers::none());
    let sent = added.sent();
    let [UiAction::BrowseForExecutable { request }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    added.dialog.update(cx, |dialog, cx| {
        dialog.set_executable(*request, r"C:\Krita\krita.exe".into(), "krita".into(), cx)
    });
    cx.run_until_parked();
    assert_eq!(
        added.sent(),
        [UiAction::ChooseRunningApplication {
            editing_rule_id: None
        }]
    );
    // Le focus est sur **Nom affiché**, et le jeu coché n'est pas ajouté.
    cx.simulate_keystrokes("enter");
    assert_eq!(
        added.sent(),
        [UiAction::AddRule {
            label: "krita".into(),
            path: r"C:\Krita\krita.exe".into(),
            plan_id: "hp".into(),
        }]
    );
    assert_eq!(added.count(cx), 1);
}

#[gpui::test]
fn no_game_offers_the_open_applications(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    assert!(cx.debug_bounds("show-running").is_none(), "still searching");
    added.receive(1, vec![], cx);
    added.sent();
    // Le filtre a disparu : Échap et Tab doivent encore agir.
    cx.simulate_keystrokes("tab");
    let show = cx
        .debug_bounds("show-running")
        .expect("show-running")
        .center();
    cx.simulate_click(show, gpui::Modifiers::none());
    assert_eq!(
        added.sent(),
        [UiAction::ChooseRunningApplication {
            editing_rule_id: None
        }]
    );
}

#[gpui::test]
fn asking_twice_for_another_file_keeps_the_answer_and_clears_the_error(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    let games = added
        .dialog
        .read_with(cx, |dialog, _| dialog.games().clone());
    games.update(cx, |games, cx| {
        games.toggle(4, cx);
        games.choose_file(4, 0, cx);
        games.choose_file(4, 0, cx);
    });
    let sent = added.sent();
    let [
        UiAction::RequestGames,
        UiAction::BrowseForExecutable { request },
        UiAction::BrowseForExecutable { .. },
    ] = sent.as_slice()
    else {
        panic!("{sent:?}")
    };
    // Le suivi refuse la seconde demande ; le premier sélecteur est encore ouvert.
    let refuse = |cx: &mut VisualTestContext| {
        added
            .dialog
            .update(cx, |dialog, cx| dialog.set_error("refusé".into(), cx));
        cx.run_until_parked();
        assert!(
            added
                .dialog
                .read_with(cx, |dialog, _| dialog.error().is_some())
        );
    };
    let cleared = |cx: &mut VisualTestContext| {
        cx.run_until_parked();
        added
            .dialog
            .read_with(cx, |dialog, _| dialog.error().is_none())
    };
    refuse(cx);
    added.dialog.update(cx, |dialog, cx| {
        dialog.set_executable(*request, r"D:\rallye.exe".into(), "rallye".into(), cx);
    });
    assert!(cleared(cx));
    assert!(games.read_with(cx, |games, _| games.missing_file().is_none()));
    // Un autre candidat répond aussi à l'erreur.
    refuse(cx);
    games.update(cx, |games, cx| games.choose_file(1, 1, cx));
    assert!(cleared(cx));
}

#[gpui::test]
fn a_refused_games_choice_marks_nothing_in_the_other_tab(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    // Un jeu coché, sans plan.
    cx.simulate_keystrokes("tab");
    space(cx);
    cx.simulate_keystrokes("enter");
    assert!(cx.debug_bounds("plan-error").is_some());
    let tab = cx.debug_bounds("tab-running").unwrap().center();
    cx.simulate_click(tab, gpui::Modifiers::none());
    for error in ["file-error", "name-error", "plan-error"] {
        assert!(cx.debug_bounds(error).is_none(), "{error}");
    }
}

#[gpui::test]
fn a_moved_software_takes_its_new_file_and_keeps_its_name_and_plan(cx: &mut TestAppContext) {
    let (cx, seen, dialog) = edit(true, cx);
    let choose = cx
        .debug_bounds("choose-file")
        .expect("choose-file")
        .center();
    cx.simulate_click(choose, gpui::Modifiers::none());
    let sent = seen.borrow_mut().actions.split_off(0);
    let [UiAction::BrowseForExecutable { request }] = sent.as_slice() else {
        panic!("{sent:?}")
    };
    let moved = r"D:\Jeux\Atom 2.exe";
    dialog.update(cx, |dialog, cx| {
        dialog.set_executable(*request, moved.into(), "Atom 2".into(), cx)
    });
    let save = cx.debug_bounds("confirm").expect("confirm").center();
    cx.simulate_click(save, gpui::Modifiers::none());
    assert_eq!(
        seen.borrow().actions,
        [UiAction::UpdateRule {
            rule_id: 1,
            label: "Atom".into(),
            path: moved.into(),
            plan_id: "hp".into(),
        }]
    );
}

#[gpui::test]
fn tab_scrolls_a_short_dialog_to_each_field(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    cx.simulate_resize(size(px(480.), px(420.)));
    // Dix contrôles entre **Filtrer les jeux** et **Plan pendant l'exécution**, le dernier du corps.
    for _ in 0..10 {
        assert!(reveal::press_and_see("tab", "scrolling-dialog-body", cx));
    }
    assert!(reveal::press_and_see(
        "shift-tab",
        "scrolling-dialog-body",
        cx
    ));
}

#[gpui::test]
fn tab_shows_a_file_button_scrolled_away(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    added.receive(1, demo_games(), cx);
    cx.simulate_resize(size(px(480.), px(420.)));
    // La case d'Échos de Verre, puis son bouton de fichier.
    for _ in 0..2 {
        assert!(reveal::press_and_see("tab", "scrolling-games", cx));
    }
    let list = cx.debug_bounds("scrolling-games").unwrap();
    cx.simulate_event(ScrollWheelEvent {
        position: list.center(),
        delta: ScrollDelta::Pixels(point(px(0.), px(-400.))),
        ..ScrollWheelEvent::default()
    });
    cx.run_until_parked();
    let button = cx.debug_bounds("game-file-1").unwrap();
    assert!(button.bottom() < list.top(), "{button:?} in {list:?}");
    assert!(reveal::press_and_see("tab", "scrolling-games", cx));
}

#[gpui::test]
fn the_arrows_scroll_a_long_plan_list(cx: &mut TestAppContext) {
    let (cx, _, dialog) = edit(false, cx);
    let plans = (0..20)
        .map(|index| plan(&format!("plan-{index}"), &format!("Plan {index}")))
        .collect();
    dialog.update(cx, |dialog, cx| dialog.set_plans(plans, Some(0), cx));
    cx.simulate_resize(size(px(480.), px(300.)));
    cx.simulate_keystrokes("tab space");
    for _ in 0..15 {
        assert!(reveal::press_and_see("down", "scrolling-options", cx));
    }
}

#[gpui::test]
fn tab_then_the_arrows_scroll_to_the_running_apps(cx: &mut TestAppContext) {
    let (cx, added) = add_games(cx);
    let apps = (0..40)
        .map(|index| RunningAppDisplay {
            label: format!("Application {index}"),
            path: format!(r"C:\Outils\{index}.exe"),
            accessible: true,
        })
        .collect();
    let filter = added.dialog.update(cx, |dialog, cx| {
        dialog.show_tab(AddTab::Applications, cx);
        dialog.set_running_apps(apps, cx);
        dialog.running_filter(cx)
    });
    cx.simulate_resize(size(px(480.), px(320.)));
    cx.update(|window, cx| window.focus(&filter, cx));
    // La liste, sans application choisie, puis ses lignes.
    assert!(reveal::press_and_see("tab", "scrolling-dialog-body", cx));
    let list = cx.debug_bounds("scrolling-running-apps").unwrap();
    assert_eq!(
        cx.debug_bounds("reveal").unwrap().size.height,
        list.size.height
    );
    for key in ["down"; 30].into_iter().chain(["up"; 25]) {
        assert!(reveal::press_and_see(key, "scrolling-running-apps", cx));
    }
}
