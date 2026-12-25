//! Captures hors écran de l'interface GPUI sous Linux (T057), comparées aux maquettes de
//! `specs/001-app-power-profiles/design/ecrans/`. Il faut un pilote Vulkan, par exemple
//! lavapipe (`mesa-vulkan-drivers`).
//!
//! `cargo run --features screenshots --bin screenshots -- <dossier> [nom...]`
//!
//! Sans nom, toutes les captures sont rendues. Un nom est celui du fichier sans `.png`.

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("Les captures hors écran se font sous Linux.");
    std::process::exit(1);
}

#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    shots::run()
}

#[cfg(target_os = "linux")]
mod shots {

    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::Arc;

    use std::time::Duration;

    use gpui::{
        AnyWindowHandle, App, AppContext as _, Context, DevicePixels, Entity, HeadlessAppContext,
        IntoElement, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent,
        ParentElement, PlatformAtlas, PlatformHeadlessRenderer, PlatformInput, Render, Scene, Size,
        Styled, Window, WindowAppearance, div, point, px, size,
    };
    use power_plan_sync::domain::PowerSource;
    use power_plan_sync::domain::{
        AppRule, Configuration, Cycle, Error, ExecutablePath, PlanId, PowerPlan, RuleId, Status,
        ViewState,
    };
    use power_plan_sync::game_list::{GameDisplay, GameSearch, GamesPart, Listing, demo_catalogue};
    use power_plan_sync::interface::assets::Assets;
    use power_plan_sync::interface::first_launch::note_validating_input;
    use power_plan_sync::interface::help_page::HelpPage;
    use power_plan_sync::interface::rule_dialog::{AddTab, RuleDialog, RuleDialogMode};
    use power_plan_sync::interface::settings_page::SettingsPage;
    use power_plan_sync::interface::software_page::{OtherFileBar, SoftwarePage};
    use power_plan_sync::interface::strings;
    use power_plan_sync::interface::text_input::TextInput;
    use power_plan_sync::interface::theme::{
        self, ForcedAppearance, HighContrast, SystemColors, TextScale, Theme,
    };
    use power_plan_sync::interface::widgets::{
        self, Button, ButtonStyle, Message, MessageKind, Select, SelectOption, Switch,
    };
    use power_plan_sync::interface::window::{MainWindow, Page};
    use power_plan_sync::other_file::OtherFileDisplay;
    use power_plan_sync::presentation::{
        BALANCED, Badge, HIGH_PERFORMANCE, Notice, POWER_SAVER, PlanMark, PlanTint,
        RunningAppDisplay, ULTIMATE_PERFORMANCE, UiDisplayModel, UpdateState, after_failed_quit,
        display, settings_unreadable, without_control,
    };

    fn executable(path: &str) -> ExecutablePath {
        ExecutablePath(path.encode_utf16().collect())
    }

    fn rule(id: u64, label: &str, path: &str, plan: PlanId, enabled: bool) -> AppRule {
        AppRule {
            id: RuleId(id),
            label: label.into(),
            executable: executable(path),
            plan,
            enabled,
            alternatives: vec![],
        }
    }

    /// L'état des maquettes : trois logiciels, Battlefield 6 ouvert sur secteur.
    fn active() -> ViewState {
        ViewState {
            configuration: Configuration {
                rules: vec![
                    rule(
                        1,
                        "Battlefield 6",
                        r"C:\Jeux\EA\Battlefield 6\bf6.exe",
                        HIGH_PERFORMANCE,
                        true,
                    ),
                    rule(
                        2,
                        "Blender",
                        r"C:\Program Files\Blender Foundation\Blender 4.5\blender.exe",
                        ULTIMATE_PERFORMANCE,
                        true,
                    ),
                    rule(
                        3,
                        "Hollow Bloom",
                        r"D:\Jeux\Steam\Hollow Bloom\HollowBloom.exe",
                        HIGH_PERFORMANCE,
                        false,
                    ),
                ],
                return_plan: Some(BALANCED),
                automation_enabled: true,
                ..Default::default()
            },
            plans: [
                (BALANCED, "Utilisation normale"),
                (HIGH_PERFORMANCE, "Haute performance"),
                (ULTIMATE_PERFORMANCE, "Performances optimales"),
            ]
            .map(|(id, name)| PowerPlan {
                id,
                name: name.into(),
            })
            .to_vec(),
            observed_plan: Some(HIGH_PERFORMANCE),
            status: Status::Active,
            cycle: Some(Cycle {
                id: 1,
                initial: BALANCED,
                return_plan: BALANCED,
                last_confirmed: HIGH_PERFORMANCE,
                winner: RuleId(1),
                acquired: true,
            }),
            power_source: PowerSource::Ac,
            open_rules: vec![RuleId(1), RuleId(2)],
            poll_processes: true,
            can_exit: false,
        }
    }

    /// Le plan de retour passe à Économies d'énergie pendant un cycle commencé avec
    /// Utilisation normale.
    fn reserved_return() -> ViewState {
        let mut view = active();
        view.plans.push(PowerPlan {
            id: POWER_SAVER,
            name: "Économies d'énergie".into(),
        });
        view.configuration.return_plan = Some(POWER_SAVER);
        view
    }

    fn demo() -> ViewState {
        let mut view = waiting();
        view.configuration.rules = vec![rule(
            1,
            "Logiciel simulé",
            r"C:\Outils\PowerPlanSync\temoin.exe",
            HIGH_PERFORMANCE,
            true,
        )];
        view
    }

    fn waiting() -> ViewState {
        let mut view = active();
        view.observed_plan = Some(BALANCED);
        view.status = Status::Idle;
        view.cycle = None;
        view.open_rules = Vec::new();
        view
    }

    /// En attente, avec un autre plan que le plan de retour.
    fn waiting_aside() -> ViewState {
        ViewState {
            observed_plan: Some(ULTIMATE_PERFORMANCE),
            ..waiting()
        }
    }

    /// Un seul logiciel ouvert, des noms qui ne tiennent pas.
    fn long_names() -> ViewState {
        let mut view = active();
        view.configuration.rules[0].label =
            "Microsoft Flight Simulator 2024 : édition anniversaire".into();
        view.plans[1].name = "Haute performance pour les simulateurs de vol".into();
        view.plans[0].name = "Utilisation normale des jours de semaine".into();
        view
    }

    fn paused() -> ViewState {
        let mut view = active();
        view.configuration.paused = true;
        view.status = Status::Paused;
        view.cycle = None;
        view.observed_plan = Some(BALANCED);
        view
    }

    fn battery() -> ViewState {
        let mut view = active();
        view.status = Status::Idle;
        view.cycle = None;
        view.observed_plan = Some(BALANCED);
        view.power_source = PowerSource::Battery;
        view.open_rules = vec![RuleId(1)];
        view
    }

    /// **Plan modifié dans Windows** : Économies d'énergie choisi pendant le cycle de
    /// Battlefield 6.
    fn external() -> ViewState {
        let mut view = active();
        view.plans.push(PowerPlan {
            id: POWER_SAVER,
            name: "Économies d’énergie".into(),
        });
        view.observed_plan = Some(POWER_SAVER);
        view.status = Status::ManualOverride;
        view
    }

    /// Windows garde Utilisation normale au lieu de Haute performance pour Battlefield 6.
    fn refused() -> ViewState {
        let mut view = active();
        view.observed_plan = Some(BALANCED);
        view.status = Status::Blocked(Error::Power("refus".into()));
        if let Some(cycle) = &mut view.cycle {
            cycle.last_confirmed = BALANCED;
        }
        view
    }

    /// Le retour à Utilisation normale a échoué en quittant : Haute performance reste actif.
    fn quit_failed() -> UiDisplayModel {
        let mut view = active();
        view.status = Status::Blocked(Error::Power("refus".into()));
        after_failed_quit(display(&view, false, false, None), &view)
    }

    /// Blender vient d'être retiré : **Annuler** peut le remettre.
    fn removed() -> UiDisplayModel {
        let mut view = active();
        view.configuration.rules.remove(1);
        let mut model = display(&view, false, false, None);
        model.removed = Some("Blender".into());
        model
    }

    /// Le seul logiciel suivi vient d'être retiré : « Pour commencer » revient avec **Annuler**.
    fn removed_last() -> UiDisplayModel {
        let mut view = first_launch(true, true);
        view.configuration.rules.clear();
        let mut model = display(&view, false, false, None);
        model.removed = Some("Battlefield 6".into());
        model
    }

    /// `config.json` illisible au lancement : sans contrôle ni liste.
    fn unreadable() -> UiDisplayModel {
        let view = ViewState {
            configuration: Default::default(),
            observed_plan: Some(BALANCED),
            status: Status::Blocked(Error::InvalidConfiguration("illisible".into())),
            cycle: None,
            open_rules: vec![],
            poll_processes: false,
            can_exit: true,
            ..active()
        };
        settings_unreadable(display(&view, false, false, None))
    }

    /// « Pour commencer » : rien d'ajouté, avec ou sans le plan normal, puis prêt à activer.
    fn first_launch(normal_plan: bool, ready: bool) -> ViewState {
        let mut view = active();
        let first = if normal_plan {
            (BALANCED, "Utilisation normale")
        } else {
            (PlanId(0xcafe), "Équilibré")
        };
        view.plans = [
            first,
            (HIGH_PERFORMANCE, "Haute performance"),
            (ULTIMATE_PERFORMANCE, "Performances optimales"),
        ]
        .map(|(id, name)| PowerPlan {
            id,
            name: name.into(),
        })
        .to_vec();
        view.observed_plan = Some(first.0);
        view.configuration.automation_enabled = false;
        view.configuration.return_plan = ready.then_some(BALANCED);
        view.configuration.rules.truncate(if ready { 1 } else { 0 });
        view.status = if ready {
            Status::Idle
        } else {
            Status::Unconfigured
        };
        view.cycle = None;
        view.open_rules.clear();
        view
    }

    /// Comme le coordinateur sans contrôle : configuration non lue, plan actif lu, refus en
    /// erreur.
    fn unavailable() -> UiDisplayModel {
        let view = ViewState {
            configuration: Default::default(),
            observed_plan: Some(HIGH_PERFORMANCE),
            status: Status::Blocked(Error::InvalidConfiguration(strings::CONTROL_HELD.into())),
            cycle: None,
            open_rules: vec![],
            poll_processes: false,
            can_exit: true,
            ..active()
        };
        without_control(display(&view, false, false, None))
    }

    fn running(label: &str, path: &str) -> RunningAppDisplay {
        RunningAppDisplay {
            label: label.into(),
            path: path.into(),
            accessible: !path.is_empty(),
        }
    }

    /// Le thème de contraste « Ciel nocturne » de Windows 11.
    const NIGHT_SKY: SystemColors = SystemColors {
        window: 0x000000,
        window_text: 0xffffff,
        highlight: 0xd6b4fd,
        highlight_text: 0x2b2b2b,
        gray_text: 0xa6a6a6,
    };

    /// Le thème de contraste « Désert » de Windows 11.
    const DESERT: SystemColors = SystemColors {
        window: 0xfffaef,
        window_text: 0x3d3d3d,
        highlight: 0x903909,
        highlight_text: 0xfff5e3,
        gray_text: 0x676767,
    };

    #[derive(Clone, Copy)]
    enum View {
        Software,
        Settings,
        Help,
        Palette,
        Dialog(DialogCase),
    }

    /// La recherche terminée des jeux fictifs, dont Hollow Bloom est déjà suivi si `rules` le dit.
    fn found_games(rules: &[AppRule]) -> GameSearch {
        let listing = Listing::new(demo_catalogue().games, |path| {
            Some(executable(path.to_str()?))
        });
        received(listing.display(rules))
    }

    fn received(games: Vec<GameDisplay>) -> GameSearch {
        let mut search = GameSearch::default();
        search.receive(GamesPart {
            list: 1,
            games,
            last: true,
        });
        search
    }

    /// Un jeu suivi a ouvert son autre fichier.
    fn other_file() -> UiDisplayModel {
        let mut model = display(&waiting(), false, false, None);
        model.other_file = Some(OtherFileDisplay {
            id: 1,
            label: "Hollow Bloom".into(),
            followed: "HollowBloom.exe".into(),
            opened: "HollowBloom_dx11.exe".into(),
            plan_unchanged: true,
        });
        model
    }

    fn software_page(model: &UiDisplayModel, cx: &mut App) -> Entity<SoftwarePage> {
        let games = cx.new(|_| found_games(&[]));
        cx.new(|_| SoftwarePage::new(model.clone(), |_, _| {}).with_games(games))
    }

    fn show_software(
        main: &mut MainWindow,
        page: Entity<SoftwarePage>,
        cx: &mut Context<MainWindow>,
    ) {
        main.set_page_view(Page::Software, page.clone().into(), cx);
        let bar = cx.new(|cx| OtherFileBar::new(page, cx));
        main.set_software_bar(bar.into(), cx);
    }

    /// Les dialogues de T059 sur la page **Logiciels**, dans l'état de leur maquette.
    #[derive(Clone, Copy)]
    enum DialogCase {
        /// Trois jeux choisis, dont un avec un de ses deux fichiers.
        Games,
        /// La liste des fichiers d'un jeu coché, ouverte.
        GamesFile,
        GamesSearching,
        NoGames,
        /// **Applications ouvertes** : Battlefield 6 choisi, une application inaccessible.
        Add,
        /// Rien de choisi puis Entrée : chaque champ dit quoi corriger.
        AddInvalid,
        /// Hollow Bloom introuvable.
        EditMissing,
    }

    fn dialog(
        case: DialogCase,
        model: &UiDisplayModel,
        animate: bool,
        window: &mut Window,
        cx: &mut Context<RuleDialog>,
    ) -> RuleDialog {
        let mode = match case {
            DialogCase::Add | DialogCase::AddInvalid => RuleDialogMode::Add(AddTab::Applications),
            DialogCase::Games
            | DialogCase::GamesFile
            | DialogCase::GamesSearching
            | DialogCase::NoGames => RuleDialogMode::Add(AddTab::Games),
            DialogCase::EditMissing => RuleDialogMode::Edit {
                rule: Box::new(model.rules[2].clone()),
                missing: true,
            },
        };
        let search = match case {
            DialogCase::GamesSearching => GameSearch::default(),
            DialogCase::NoGames => received(vec![]),
            _ => found_games(&[rule(
                1,
                "Hollow Bloom",
                r"D:\Jeux\Steam\steamapps\common\Hollow Bloom\HollowBloom.exe",
                HIGH_PERFORMANCE,
                true,
            )]),
        };
        let search = cx.new(|_| search);
        let results = search.clone();
        let mut dialog = RuleDialog::new(mode, model, search, animate, |_, _| {}, window, cx);
        if !matches!(case, DialogCase::GamesSearching) {
            results.update(cx, |search, cx| {
                search.searching = false;
                cx.notify();
            });
        }
        let toggle = |dialog: &mut RuleDialog, games: &[usize], cx: &mut Context<RuleDialog>| {
            dialog.games().clone().update(cx, |tab, cx| {
                for game in games {
                    tab.toggle(*game, cx);
                }
            });
            dialog.select_plan(1, cx);
        };
        match case {
            DialogCase::Add => {
                let bf6 = r"C:\Jeux\EA\Battlefield 6\bf6.exe";
                dialog.set_running_apps(
                    vec![
                        running("bf6.exe", bf6),
                        running(
                            "EADesktop.exe",
                            r"C:\Program Files\Electronic Arts\EA Desktop\EADesktop.exe",
                        ),
                        running("AntiCheat.exe", ""),
                    ],
                    cx,
                );
                dialog.choose(0, cx);
                dialog.show_file(bf6.into(), "Battlefield 6".into(), cx);
                dialog.select_plan(1, cx);
            }
            DialogCase::AddInvalid => {
                dialog.set_running_apps(Vec::new(), cx);
                dialog.confirm(window, cx);
            }
            DialogCase::Games => {
                toggle(&mut dialog, &[0, 1, 5], cx);
                dialog
                    .games()
                    .clone()
                    .update(cx, |tab, cx| tab.choose_file(1, 0, cx));
            }
            DialogCase::GamesFile => {
                toggle(&mut dialog, &[0, 1, 5], cx);
                dialog.games().clone().update(cx, |tab, _| tab.open_menu(1));
            }
            DialogCase::GamesSearching | DialogCase::NoGames | DialogCase::EditMissing => {}
        }
        dialog
    }

    /// Les composants de T053, rendus seuls.
    struct Gallery {
        select: Entity<Select>,
        invalid: Entity<Select>,
        input: Entity<TextInput>,
    }

    impl Gallery {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let options = || {
                [
                    ("Utilisation normale", PlanTint::Normal),
                    ("Haute performance", PlanTint::High),
                    ("Performances optimales", PlanTint::Ultimate),
                ]
                .map(|(label, tint)| SelectOption {
                    label: label.into(),
                    mark: Some(PlanMark {
                        tint,
                        initials: label[..1].into(),
                    }),
                })
                .to_vec()
            };
            let select = cx.new(|cx| {
                let mut select = Select::new("Plan pendant l’exécution", window, cx);
                select.set_options(options(), Some(1), cx);
                select
            });
            let invalid = cx.new(|cx| {
                let mut select = Select::new("Plan de retour", window, cx);
                select.set_options(options(), None, cx);
                select.error = Some("Ce plan n’existe plus dans Windows.".into());
                select
            });
            let input = cx.new(|cx| {
                let mut input = TextInput::new("Nom affiché", "Nom du logiciel", None, cx);
                input.set_text("Blender", cx);
                input
            });
            Self {
                select,
                invalid,
                input,
            }
        }
    }

    impl Render for Gallery {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::of(window, cx);
            let mark = PlanMark {
                tint: PlanTint::High,
                initials: "H".into(),
            };
            let row = || div().flex().flex_wrap().items_center().gap(px(12.));
            div()
                .size_full()
                .bg(theme.background)
                .font_family(theme::FONT_FAMILY)
                .text_color(theme.text)
                .p(px(24.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(
                    row()
                        .child(
                            Button::new("add", "Ajouter un logiciel", ButtonStyle::Primary)
                                .icon("plus")
                                .keys(["Ctrl", "N"])
                                .backdrop(theme.background),
                        )
                        .child(
                            Button::new("pause", "Mettre en pause", ButtonStyle::Subtle)
                                .icon("pause")
                                .keys(["Ctrl", "Alt", "P"])
                                .backdrop(theme.background),
                        )
                        .child(Button::new("browse", "Parcourir…", ButtonStyle::Chosen))
                        .child(Button::new("confirm", "Confirmer", ButtonStyle::Outlined))
                        .child(
                            Button::new("off", "Activer l’automatisation", ButtonStyle::Primary)
                                .disabled(true),
                        )
                        .child(Button::icon_only("edit", "pencil", "Modifier")),
                )
                .child(
                    row()
                        .child(Switch::new("on", "Suivre Blender", true))
                        .child(Switch::new("off-switch", "Suivre Hollow Bloom", false))
                        .child(widgets::badge(Badge::Applied, Some(&mark), &theme))
                        .child(widgets::badge(Badge::Open, Some(&mark), &theme))
                        .child(widgets::badge(Badge::Suspended, Some(&mark), &theme))
                        .child(widgets::badge(Badge::Refused, Some(&mark), &theme))
                        .child(widgets::keys(["Ctrl", "Z"], &theme)),
                )
                .child(row().child(self.select.clone()).child(self.invalid.clone()))
                .child(div().w(px(280.)).child(self.input.clone()))
                .child(
                    Message::new(
                        "error",
                        MessageKind::Error,
                        "Une autre application a peut-être verrouillé les plans.",
                    )
                    .title("Windows a refusé le changement de plan")
                    .action(
                        Button::new("retry", "Réessayer", ButtonStyle::Outlined)
                            .icon("refresh-cw")
                            .backdrop(theme.error_background),
                    ),
                )
                .child(Message::new(
                    "info",
                    MessageKind::Info,
                    "Hollow Bloom a été retiré de la liste.",
                ))
                .child(widgets::field_error(
                    "field-error",
                    "Ce plan n’existe plus dans Windows.",
                    &theme,
                ))
        }
    }

    /// Un seul moteur de rendu pour toutes les fenêtres : en créer un recompile les shaders.
    #[derive(Clone)]
    struct SharedRenderer(Rc<RefCell<Box<dyn PlatformHeadlessRenderer>>>);

    impl PlatformHeadlessRenderer for SharedRenderer {
        fn render_scene_to_image(
            &mut self,
            scene: &Scene,
            size: Size<DevicePixels>,
        ) -> anyhow::Result<image::RgbaImage> {
            self.0.borrow_mut().render_scene_to_image(scene, size)
        }

        fn render_scene(&mut self, scene: &Scene, size: Size<DevicePixels>) -> anyhow::Result<()> {
            self.0.borrow_mut().render_scene(scene, size)
        }

        fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
            self.0.borrow().sprite_atlas()
        }
    }

    /// Le dossier de sortie et les captures demandées : toutes si `requested` est vide.
    struct Output {
        folder: PathBuf,
        requested: Vec<String>,
        known: Vec<String>,
    }

    impl Output {
        fn wants(&mut self, name: &str) -> bool {
            self.known.push(name.into());
            self.requested.is_empty() || self.requested.iter().any(|requested| requested == name)
        }

        /// Demander une des deux images d’une animation rend les deux.
        fn wants_motion(&mut self, name: &str) -> bool {
            let start = self.wants(&format!("motion-{name}-000"));
            let half = self.wants(&format!("motion-{name}-050"));
            start || half
        }

        fn check_names(&self) -> anyhow::Result<()> {
            let unknown: Vec<_> = self
                .requested
                .iter()
                .filter(|name| !self.known.contains(name))
                .map(String::as_str)
                .collect();
            anyhow::ensure!(
                unknown.is_empty(),
                "Captures inconnues : {}. Noms possibles : {}",
                unknown.join(", "),
                self.known.join(", ")
            );
            Ok(())
        }
    }

    fn capture(
        cx: &mut HeadlessAppContext,
        window: AnyWindowHandle,
        output: &Output,
        name: &str,
    ) -> anyhow::Result<()> {
        let path = output.folder.join(format!("{name}.png"));
        cx.run_until_parked();
        cx.update_window(window, |_, window, _| window.refresh())?;
        cx.run_until_parked();
        cx.capture_screenshot(window)?.save(&path)?;
        println!("{}", path.display());
        Ok(())
    }

    fn click(
        cx: &mut HeadlessAppContext,
        window: AnyWindowHandle,
        (x, y): (f32, f32),
    ) -> anyhow::Result<()> {
        let position = point(px(x), px(y));
        cx.update_window(window, |_, window, cx| {
            window.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                    first_mouse: false,
                }),
                cx,
            );
            window.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    button: MouseButton::Left,
                    position,
                    modifiers: Modifiers::none(),
                    click_count: 1,
                }),
                cx,
            );
        })?;
        cx.run_until_parked();
        Ok(())
    }

    fn capture_motion(
        cx: &mut HeadlessAppContext,
        window: AnyWindowHandle,
        output: &Output,
        name: &str,
        half: Duration,
    ) -> anyhow::Result<()> {
        capture(cx, window, output, &format!("motion-{name}-000"))?;
        cx.advance_clock(half);
        capture(cx, window, output, &format!("motion-{name}-050"))
    }

    fn motion(cx: &mut HeadlessAppContext, output: &mut Output) -> anyhow::Result<()> {
        cx.update(|cx| cx.set_global(ForcedAppearance(WindowAppearance::Dark)));
        let main_window = |cx: &mut HeadlessAppContext, model: UiDisplayModel| {
            let page = cx.update(|cx| software_page(&model, cx));
            let shown = page.clone();
            let window = cx.open_window(size(px(960.), px(660.)), move |window, cx| {
                cx.new(|cx| {
                    let mut main = MainWindow::new(model, window, cx);
                    show_software(&mut main, shown, cx);
                    main
                })
            })?;
            cx.run_until_parked();
            anyhow::Ok((page, AnyWindowHandle::from(window)))
        };
        let set_model =
            |cx: &mut HeadlessAppContext, page: &Entity<SoftwarePage>, model: UiDisplayModel| {
                cx.update(|cx| page.update(cx, |page, cx| page.set_model(model, cx)));
            };

        if output.wants_motion("reorder") {
            let (page, window) = main_window(cx, display(&active(), false, false, None))?;
            click(cx, window, (743., 354.))?;
            let mut reordered = active();
            reordered.configuration.rules.swap(0, 1);
            set_model(cx, &page, display(&reordered, false, false, None));
            capture_motion(cx, window, output, "reorder", Duration::from_millis(100))?;
        }

        if output.wants_motion("removed") {
            let (page, window) = main_window(cx, display(&active(), false, false, None))?;
            click(cx, window, (833., 354.))?;
            set_model(cx, &page, removed());
            capture_motion(cx, window, output, "removed", Duration::from_millis(100))?;
        }

        if output.wants_motion("switch") {
            let (page, window) = main_window(cx, display(&active(), false, false, None))?;
            click(cx, window, (703., 408.))?;
            let mut followed = active();
            followed.configuration.rules[2].enabled = true;
            set_model(cx, &page, display(&followed, false, false, None));
            capture_motion(cx, window, output, "switch", Duration::from_millis(70))?;
        }

        if output.wants_motion("route") {
            // À mi-course, la station est à 60 % de son trajet.
            let (page, window) = main_window(cx, display(&waiting(), false, false, None))?;
            set_model(cx, &page, display(&active(), false, false, None));
            capture_motion(cx, window, output, "route", Duration::from_millis(125))?;
        }

        if output.wants_motion("first-launch-ready") {
            let mut pending = first_launch(true, true);
            pending.configuration.return_plan = None;
            let (page, window) = main_window(cx, display(&pending, false, false, None))?;
            cx.update(|cx| note_validating_input(false, cx));
            set_model(
                cx,
                &page,
                display(&first_launch(true, true), false, false, None),
            );
            capture_motion(
                cx,
                window,
                output,
                "first-launch-ready",
                Duration::from_millis(125),
            )?;
        }

        if output.wants_motion("add-rule") {
            let model = display(&active(), false, false, None);
            let window = cx.open_window(size(px(960.), px(660.)), |window, cx| {
                let page = software_page(&model, cx);
                let dialog = cx.new(|cx| dialog(DialogCase::Add, &model, true, window, cx));
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    main.set_dialog(dialog, cx);
                    main
                })
            })?;
            capture_motion(
                cx,
                window.into(),
                output,
                "add-rule",
                Duration::from_millis(125),
            )?;
        }
        Ok(())
    }

    /// Les trois onglets, **Commandes**, **Ajouter un logiciel** et **Mettre en pause**.
    const TABS_TO_FIRST_ROW: usize = 7;

    pub fn run() -> anyhow::Result<()> {
        let mut arguments = std::env::args().skip(1);
        let mut output = Output {
            folder: arguments.next().unwrap_or("out".into()).into(),
            requested: arguments.collect(),
            known: Vec::new(),
        };
        std::fs::create_dir_all(&output.folder)?;
        let text_system = Arc::new(gpui_wgpu::CosmicTextSystem::new_without_system_fonts(
            theme::FONT_FAMILY,
        ));
        let renderer = gpui_platform::current_headless_renderer()?
            .map(|renderer| SharedRenderer(Rc::new(RefCell::new(renderer))));
        let mut cx = HeadlessAppContext::with_platform(text_system, Arc::new(Assets), move || {
            Ok(renderer.clone().map(|renderer| Box::new(renderer) as _))
        });
        cx.update(|cx| {
            theme::load_fonts(cx)?;
            widgets::bind_keys(cx);
            power_plan_sync::interface::window::bind_keys(cx);
            power_plan_sync::interface::text_input::bind_keys(cx);
            power_plan_sync::interface::rule_dialog::bind_keys(cx);
            power_plan_sync::interface::palette::bind_keys(cx);
            power_plan_sync::interface::software_page::bind_keys(cx);
            anyhow::Ok(())
        })?;
        let cases = [
            (
                "main-dark",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&active(), false, false, None),
            ),
            (
                "main-light",
                WindowAppearance::Light,
                960.,
                660.,
                display(&active(), false, false, None),
            ),
            (
                "main-narrow",
                WindowAppearance::Dark,
                420.,
                760.,
                display(&active(), false, false, None),
            ),
            (
                "waiting",
                WindowAppearance::Light,
                960.,
                660.,
                display(&waiting(), false, false, None),
            ),
            (
                "waiting-dark",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&waiting(), false, false, None),
            ),
            (
                "waiting-aside",
                WindowAppearance::Light,
                960.,
                660.,
                display(&waiting_aside(), false, false, None),
            ),
            (
                "waiting-narrow",
                WindowAppearance::Light,
                420.,
                760.,
                display(&waiting(), false, false, None),
            ),
            (
                "external-narrow",
                WindowAppearance::Light,
                420.,
                900.,
                display(&external(), false, false, None),
            ),
            (
                "refused-narrow",
                WindowAppearance::Dark,
                420.,
                900.,
                display(&refused(), false, false, None),
            ),
            (
                "external-light",
                WindowAppearance::Light,
                960.,
                660.,
                display(&external(), false, false, None),
            ),
            (
                "long-names",
                WindowAppearance::Light,
                960.,
                660.,
                display(&long_names(), false, false, None),
            ),
            (
                "long-names-narrow",
                WindowAppearance::Light,
                420.,
                900.,
                display(&long_names(), false, false, None),
            ),
            (
                "minimum-wide",
                WindowAppearance::Light,
                840.,
                660.,
                display(&active(), false, false, None),
            ),
            (
                "maximized",
                WindowAppearance::Light,
                1600.,
                900.,
                display(&active(), false, false, None),
            ),
            (
                "paused",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&paused(), false, false, None),
            ),
            (
                "battery",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&battery(), false, false, None),
            ),
            (
                "first-launch",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&first_launch(true, false), false, false, None),
            ),
            (
                "first-launch-missing",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&first_launch(false, false), false, false, None),
            ),
            (
                "first-launch-ready",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&first_launch(true, true), false, false, None),
            ),
            (
                "first-launch-unfollowed",
                WindowAppearance::Dark,
                960.,
                660.,
                display(
                    &{
                        let mut view = first_launch(true, true);
                        view.configuration.rules[0].enabled = false;
                        view
                    },
                    false,
                    false,
                    None,
                ),
            ),
            (
                "first-launch-light",
                WindowAppearance::Light,
                960.,
                660.,
                display(&first_launch(true, false), false, false, None),
            ),
            (
                "other-file",
                WindowAppearance::Light,
                960.,
                660.,
                other_file(),
            ),
            (
                "other-file-narrow",
                WindowAppearance::Dark,
                420.,
                760.,
                other_file(),
            ),
            (
                "other-file-minimum",
                WindowAppearance::Light,
                360.,
                420.,
                other_file(),
            ),
            (
                "first-launch-narrow",
                WindowAppearance::Dark,
                420.,
                760.,
                display(&first_launch(true, false), false, false, None),
            ),
            (
                "external",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&external(), false, false, None),
            ),
            (
                "refused",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&refused(), false, false, None),
            ),
            (
                "refused-light",
                WindowAppearance::Light,
                960.,
                660.,
                display(&refused(), false, false, None),
            ),
            (
                "quit-failed",
                WindowAppearance::Dark,
                960.,
                660.,
                quit_failed(),
            ),
            (
                "quit-failed-narrow",
                WindowAppearance::Dark,
                420.,
                760.,
                quit_failed(),
            ),
            (
                "demo",
                WindowAppearance::Dark,
                960.,
                660.,
                display(&demo(), true, false, None),
            ),
            (
                "demo-light",
                WindowAppearance::Light,
                960.,
                660.,
                display(&demo(), true, false, None),
            ),
            ("removed", WindowAppearance::Dark, 960., 660., removed()),
            (
                "removed-light",
                WindowAppearance::Light,
                960.,
                660.,
                removed(),
            ),
            (
                "removed-narrow",
                WindowAppearance::Dark,
                420.,
                760.,
                removed(),
            ),
            (
                "removed-last",
                WindowAppearance::Dark,
                960.,
                660.,
                removed_last(),
            ),
            (
                "settings-unreadable",
                WindowAppearance::Dark,
                960.,
                660.,
                unreadable(),
            ),
            (
                "settings-unreadable-light",
                WindowAppearance::Light,
                960.,
                660.,
                unreadable(),
            ),
            (
                "unavailable-dark",
                WindowAppearance::Dark,
                960.,
                660.,
                unavailable(),
            ),
            (
                "unavailable-light",
                WindowAppearance::Light,
                960.,
                660.,
                unavailable(),
            ),
        ];
        for (name, appearance, width, height, model) in cases {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let page = software_page(&model, cx);
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    main
                })
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        for (name, appearance, down) in [
            ("keyboard-row", WindowAppearance::Dark, true),
            ("keyboard-row-light", WindowAppearance::Light, false),
        ] {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let model = display(&active(), false, false, None);
            let window = cx.open_window(size(px(960.), px(660.)), |window, cx| {
                let page = software_page(&model, cx);
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    main
                })
            })?;
            cx.run_until_parked();
            cx.update_window(window.into(), |_, window, cx| {
                let down = down.then_some("down");
                for key in std::iter::repeat_n("tab", TABS_TO_FIRST_ROW).chain(down) {
                    window.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
                }
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        let shown = |view: ViewState| {
            let mut model = display(&view, false, false, None);
            model.update = UpdateState::Quiet;
            model
        };
        let update_ready = {
            let mut model = shown(paused());
            model.update = UpdateState::Ready("0.2.0".into());
            model
        };
        let refused = {
            let mut model = shown(active());
            model.notice = Some(Notice::Problem(strings::START_AT_LOGIN_CUSTOM_DATA.into()));
            model
        };
        let settings = [
            (
                "settings",
                WindowAppearance::Dark,
                960.,
                660.,
                shown(reserved_return()),
            ),
            (
                "settings-light",
                WindowAppearance::Light,
                960.,
                660.,
                shown(reserved_return()),
            ),
            (
                "settings-idle",
                WindowAppearance::Dark,
                960.,
                760.,
                update_ready,
            ),
            (
                "settings-narrow",
                WindowAppearance::Dark,
                420.,
                900.,
                shown(reserved_return()),
            ),
            (
                "settings-refused",
                WindowAppearance::Dark,
                960.,
                760.,
                refused.clone(),
            ),
            (
                "settings-refused-narrow",
                WindowAppearance::Dark,
                420.,
                1000.,
                refused.clone(),
            ),
            (
                "settings-read-only",
                WindowAppearance::Dark,
                960.,
                660.,
                unavailable(),
            ),
            (
                "settings-read-only-narrow",
                WindowAppearance::Dark,
                420.,
                900.,
                unavailable(),
            ),
            (
                "settings-read-only-unreadable",
                WindowAppearance::Dark,
                960.,
                660.,
                unreadable(),
            ),
        ];
        for (name, appearance, width, height, model) in settings {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let settings = cx.new(|cx| SettingsPage::new(model.clone(), |_, _| {}, window, cx));
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    main.set_page_view(Page::Settings, settings.into(), cx);
                    main.show_page(Page::Settings, cx);
                    main
                })
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        let help = [
            ("help", WindowAppearance::Dark, 960., 660.),
            ("help-light", WindowAppearance::Light, 960., 660.),
            ("help-narrow", WindowAppearance::Dark, 420., 1100.),
        ];
        for (name, appearance, width, height) in help {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let model = shown(active());
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let help = cx.new(|_| HelpPage::new(|_, _| {}));
                cx.new(|cx| {
                    let mut main = MainWindow::new(model, window, cx);
                    main.set_page_view(Page::Help, help.into(), cx);
                    main.show_page(Page::Help, cx);
                    main
                })
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        let palettes = [
            ("palette", WindowAppearance::Dark, 960., 660., ""),
            ("palette-light", WindowAppearance::Light, 960., 660., ""),
            ("palette-filtered", WindowAppearance::Dark, 960., 660., "ou"),
            (
                "palette-no-match",
                WindowAppearance::Dark,
                960.,
                660.,
                "blender",
            ),
            ("palette-narrow", WindowAppearance::Dark, 420., 760., ""),
        ];
        for (name, appearance, width, height, query) in palettes {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let model = shown(active());
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let page = software_page(&model, cx);
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    main
                })
            })?;
            window.update(&mut cx, |main, window, cx| {
                main.open_commands(window, cx);
                if let Some(palette) = main.palette() {
                    palette.update(cx, |palette, cx| palette.type_query(query, cx));
                }
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        let empty = {
            let mut view = active();
            view.configuration.rules.clear();
            view.configuration.automation_enabled = false;
            view.configuration.return_plan = None;
            view.status = Status::Unconfigured;
            view.cycle = None;
            view.open_rules.clear();
            view.observed_plan = Some(BALANCED);
            display(&view, false, false, None)
        };
        let games = display(&waiting(), false, false, None);
        let (dark, light) = (WindowAppearance::Dark, WindowAppearance::Light);
        let (wide, narrow) = ((960., 660.), (420., 760.));
        let dialogs = [
            ("add-games", dark, wide, DialogCase::Games, &games),
            ("add-games-light", light, wide, DialogCase::Games, &games),
            ("add-games-file", light, wide, DialogCase::GamesFile, &games),
            (
                "add-games-searching",
                light,
                wide,
                DialogCase::GamesSearching,
                &games,
            ),
            ("add-games-none", light, wide, DialogCase::NoGames, &games),
            ("add-games-narrow", light, narrow, DialogCase::Games, &games),
            ("add-rule", dark, wide, DialogCase::Add, &empty),
            ("add-rule-light", light, wide, DialogCase::Add, &empty),
            ("add-rule-narrow", light, narrow, DialogCase::Add, &empty),
            (
                "add-rule-invalid",
                dark,
                wide,
                DialogCase::AddInvalid,
                &empty,
            ),
            (
                "edit-rule",
                dark,
                wide,
                DialogCase::EditMissing,
                &shown(active()),
            ),
        ];
        for (name, appearance, (width, height), case, model) in dialogs {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let page = software_page(model, cx);
                let dialog = cx.new(|cx| dialog(case, model, false, window, cx));
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    main.set_dialog(dialog, cx);
                    main
                })
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        let shot =
            |name, contrast, text, view, model| (name, contrast, text, (960., 660.), view, model);
        let night = Some(NIGHT_SKY);
        let accessibility = [
            shot("text-125", None, 125, View::Software, shown(active())),
            shot("text-150", None, 150, View::Software, shown(active())),
            shot("text-200", None, 200, View::Software, shown(active())),
            (
                "text-200-wide",
                None,
                200,
                (1280., 720.),
                View::Software,
                shown(active()),
            ),
            (
                "text-200-narrow",
                None,
                200,
                (420., 760.),
                View::Software,
                shown(active()),
            ),
            shot(
                "text-200-settings",
                None,
                200,
                View::Settings,
                shown(reserved_return()),
            ),
            shot(
                "text-200-first-launch",
                None,
                200,
                View::Software,
                shown(first_launch(true, false)),
            ),
            shot(
                "text-200-refused",
                None,
                200,
                View::Software,
                shown(self::refused()),
            ),
            shot("text-200-removed", None, 200, View::Software, removed()),
            shot("text-200-help", None, 200, View::Help, shown(active())),
            shot(
                "text-200-palette",
                None,
                200,
                View::Palette,
                shown(active()),
            ),
            shot(
                "text-200-add-rule",
                None,
                200,
                View::Dialog(DialogCase::AddInvalid),
                shown(active()),
            ),
            (
                "text-200-add-rule-plan",
                None,
                200,
                (960., 1500.),
                View::Dialog(DialogCase::Add),
                shown(active()),
            ),
            shot(
                "text-200-add-games",
                None,
                200,
                View::Dialog(DialogCase::Games),
                shown(active()),
            ),
            shot(
                "contrast-add-games",
                night,
                100,
                View::Dialog(DialogCase::GamesFile),
                shown(active()),
            ),
            shot("contrast-dark", night, 100, View::Software, shown(active())),
            shot("contrast-help", night, 100, View::Help, shown(active())),
            shot(
                "contrast-light",
                Some(DESERT),
                100,
                View::Software,
                shown(active()),
            ),
            shot(
                "contrast-settings",
                night,
                100,
                View::Settings,
                shown(reserved_return()),
            ),
            shot(
                "contrast-refused",
                night,
                100,
                View::Software,
                shown(self::refused()),
            ),
            shot(
                "contrast-add-rule",
                Some(DESERT),
                100,
                View::Dialog(DialogCase::Add),
                shown(active()),
            ),
            shot(
                "contrast-text-200",
                night,
                200,
                View::Software,
                shown(active()),
            ),
        ];
        for (name, contrast, text, (width, height), view, model) in accessibility {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| {
                cx.set_global(ForcedAppearance(WindowAppearance::Dark));
                cx.set_global(HighContrast(contrast));
                cx.set_global(TextScale::from_percent(text));
            });
            let window = cx.open_window(size(px(width), px(height)), |window, cx| {
                let page = software_page(&model, cx);
                let help = matches!(view, View::Help).then(|| cx.new(|_| HelpPage::new(|_, _| {})));
                let settings = matches!(view, View::Settings)
                    .then(|| cx.new(|cx| SettingsPage::new(model.clone(), |_, _| {}, window, cx)));
                let dialog = match view {
                    View::Dialog(case) => {
                        Some(cx.new(|cx| dialog(case, &model, false, window, cx)))
                    }
                    View::Software | View::Settings | View::Help | View::Palette => None,
                };
                cx.new(|cx| {
                    let mut main = MainWindow::new(model.clone(), window, cx);
                    show_software(&mut main, page, cx);
                    if let Some(settings) = settings {
                        main.set_page_view(Page::Settings, settings.into(), cx);
                        main.show_page(Page::Settings, cx);
                    }
                    if let Some(help) = help {
                        main.set_page_view(Page::Help, help.into(), cx);
                        main.show_page(Page::Help, cx);
                    }
                    if let Some(dialog) = dialog {
                        main.set_dialog(dialog, cx);
                    }
                    main
                })
            })?;
            if matches!(view, View::Palette) {
                window.update(&mut cx, |main, window, cx| main.open_commands(window, cx))?;
            }
            capture(&mut cx, window.into(), &output, name)?;
        }
        cx.update(|cx| {
            cx.set_global(HighContrast(None));
            cx.set_global(TextScale::NONE);
        });
        for (name, appearance) in [
            ("widgets-dark", WindowAppearance::Dark),
            ("widgets-light", WindowAppearance::Light),
        ] {
            if !output.wants(name) {
                continue;
            }
            cx.update(|cx| cx.set_global(ForcedAppearance(appearance)));
            let window = cx.open_window(size(px(960.), px(560.)), |window, cx| {
                cx.new(|cx| Gallery::new(window, cx))
            })?;
            capture(&mut cx, window.into(), &output, name)?;
        }
        motion(&mut cx, &mut output)?;
        output.check_names()
    }
}
