//! Sonde GPUI (T047) : fenêtre à barre de titre dessinée, contrôles accessibles,
//! icône de notification, mouvement réduit et sélection d'un exécutable.
//!
//! `--smoke` ouvre la fenêtre, la détruit, la rouvre puis quitte.
//! `--tray-only` démarre sans fenêtre, pour mesurer le coût de GPUI avant tout rendu.
//! `--lifecycle` suit le protocole de `scripts/verify-window-lifecycle.ps1` : une ouverture
//! d'échauffement, cent cycles entre deux marqueurs de mesure, puis cinq secondes sans fenêtre.
//! `--route` trace une déviation en trois thèmes et trois échelles, puis mesure le coût d'une image
//! avec et sans tracé (T082). `--route-hold` garde la fenêtre ouverte, pour la capturer.

#[cfg(windows)]
fn main() {
    if std::env::args().any(|argument| argument.starts_with("--route")) {
        route::run(std::env::args().any(|argument| argument == "--route-hold"));
        return;
    }
    let mode = if std::env::args().any(|argument| argument == "--smoke") {
        probe::Mode::Smoke
    } else if std::env::args().any(|argument| argument == "--tray-only") {
        probe::Mode::TrayOnly
    } else if std::env::args().any(|argument| argument == "--lifecycle") {
        probe::Mode::Lifecycle
    } else {
        probe::Mode::Interactive
    };
    probe::run(mode);
}

#[cfg(not(windows))]
fn main() {
    eprintln!("La sonde GPUI ne fonctionne que sous Windows.");
}

#[cfg(windows)]
mod probe {
    use std::cell::Cell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::time::Duration;

    use gpui::{
        AnimationExt as _, App, Bounds, Context, FocusHandle, KeyBinding, PathPromptOptions,
        QuitMode, Role, SharedString, SpringAnimation, SpringConfig, Toggled, Window, WindowBounds,
        WindowControlArea, WindowHandle, WindowId, WindowOptions, actions, div, prelude::*, px,
        rgb, size,
    };
    use power_plan_sync::windows::file_dialog::choose_executable;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{
        Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    };
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::System::Variant::VARIANT;
    use windows::Win32::UI::Accessibility::{
        IRawElementProviderSimple, IRawElementProviderSimple_Impl,
        NotificationKind_ActionCompleted, NotificationProcessing_ImportantMostRecent,
        ProviderOptions, ProviderOptions_ServerSideProvider, UIA_PATTERN_ID, UIA_PROPERTY_ID,
        UiaHostProviderFromHwnd, UiaRaiseNotificationEvent,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        PostMessageW, SPI_GETCLIENTAREAANIMATION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
        SystemParametersInfoW, WM_CLOSE,
    };
    use windows::core::{BOOL, BSTR, IUnknown, implement};

    actions!(gpui_probe, [Tab, TabPrev, Announce]);

    const SOFTWARE: [&str; 3] = ["Battlefield 6", "Blender", "OBS Studio"];
    const SWITCH_SPRING: SpringConfig = SpringConfig::new(380.0, 30.0, 1.0);

    const LIFECYCLE_CYCLES: usize = 100;

    #[derive(Clone, Copy, PartialEq)]
    pub enum Mode {
        Interactive,
        Smoke,
        Lifecycle,
        TrayOnly,
    }

    pub fn run(mode: Mode) {
        gpui_platform::application()
            .with_quit_mode(QuitMode::Explicit)
            .run(move |cx: &mut App| {
                cx.bind_keys([
                    KeyBinding::new("tab", Tab, None),
                    KeyBinding::new("shift-tab", TabPrev, None),
                    KeyBinding::new("ctrl-alt-a", Announce, None),
                ]);
                cx.set_reduce_motion(!client_area_animation_enabled());

                let (tray, open_id, quit_id) = match build_tray() {
                    Ok(tray) => tray,
                    Err(error) => {
                        eprintln!("Icône de notification impossible : {error}");
                        cx.quit();
                        return;
                    }
                };

                // Fenêtre ouverte, effacée par GPUI à sa fermeture. Un `update` refusé ne
                // prouve pas une fermeture : l'application peut être occupée.
                let open_window: Rc<Cell<Option<WindowId>>> = Rc::default();
                let closed = Rc::clone(&open_window);
                cx.on_window_closed(move |_, id| {
                    if closed.get() == Some(id) {
                        closed.set(None);
                    }
                })
                .detach();

                let first = if mode == Mode::TrayOnly {
                    None
                } else {
                    open_probe_window(cx, &open_window)
                };
                cx.spawn(async move |cx| {
                    // L'icône vit tant que la boucle tourne.
                    let _tray: TrayIcon = tray;
                    let mut window = first;
                    if mode == Mode::Lifecycle {
                        run_lifecycle(window, &open_window, cx).await;
                        cx.update(|cx| cx.quit());
                        return;
                    }
                    if mode == Mode::Smoke {
                        cx.background_executor()
                            .timer(Duration::from_millis(400))
                            .await;
                        close_probe_window(window.take(), cx);
                        cx.background_executor()
                            .timer(Duration::from_millis(400))
                            .await;
                        window = cx.update(|cx| open_probe_window(cx, &open_window));
                        cx.background_executor()
                            .timer(Duration::from_millis(400))
                            .await;
                        close_probe_window(window.take(), cx);
                        cx.update(|cx| cx.quit());
                        return;
                    }
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(100))
                            .await;
                        let wants_open = TrayIconEvent::receiver().try_iter().any(|event| {
                            matches!(
                                event,
                                TrayIconEvent::Click {
                                    button: MouseButton::Left,
                                    button_state: MouseButtonState::Up,
                                    ..
                                }
                            )
                        });
                        let mut wants_quit = false;
                        let mut open_from_menu = false;
                        for event in MenuEvent::receiver().try_iter() {
                            wants_quit |= event.id == quit_id;
                            open_from_menu |= event.id == open_id;
                        }
                        if wants_quit {
                            close_probe_window(window.take(), cx);
                            cx.update(|cx| cx.quit());
                            return;
                        }
                        if open_window.get().is_none() {
                            window = None;
                        }
                        if (wants_open || open_from_menu) && window.is_none() {
                            window = cx.update(|cx| open_probe_window(cx, &open_window));
                        }
                    }
                })
                .detach();
            });
    }

    async fn run_lifecycle(
        first: Option<WindowHandle<ProbeView>>,
        open_window: &Rc<Cell<Option<WindowId>>>,
        cx: &mut gpui::AsyncApp,
    ) {
        let pid = std::process::id();
        println!("phase=warmup_begin pid={pid} cycles={LIFECYCLE_CYCLES}");
        let mut opens = usize::from(first.is_some());
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        close_probe_window(first, cx);
        let mut hides = 1;
        cx.background_executor()
            .timer(Duration::from_millis(5_000))
            .await;
        println!("phase=baseline_begin pid={pid} warmup=1 window=none");
        cx.background_executor()
            .timer(Duration::from_millis(200))
            .await;
        for _ in 0..LIFECYCLE_CYCLES {
            let window = cx.update(|cx| open_probe_window(cx, open_window));
            opens += usize::from(window.is_some());
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            close_probe_window(window, cx);
            hides += 1;
            cx.background_executor()
                .timer(Duration::from_millis(100))
                .await;
        }
        cx.background_executor()
            .timer(Duration::from_millis(5_000))
            .await;
        println!(
            "phase=baseline_end pid={pid} cycles={LIFECYCLE_CYCLES} successful_opens={opens} hides={hides} window=none"
        );
        println!("phase=hidden_begin pid={pid} window=none");
        cx.background_executor()
            .timer(Duration::from_millis(5_000))
            .await;
        println!("phase=hidden_end pid={pid} duration_ms=5000 window=none");
        println!(
            "phase=complete pid={pid} cycles={LIFECYCLE_CYCLES} successful_opens={opens} hides={hides} window=none"
        );
        cx.background_executor()
            .timer(Duration::from_millis(500))
            .await;
    }

    fn build_tray() -> Result<(TrayIcon, tray_icon::menu::MenuId, tray_icon::menu::MenuId), String>
    {
        let open = MenuItem::new("Ouvrir la sonde", true, None);
        let quit = MenuItem::new("Quitter la sonde", true, None);
        let menu = Menu::new();
        menu.append(&open).map_err(|error| error.to_string())?;
        menu.append(&quit).map_err(|error| error.to_string())?;
        let tray = TrayIconBuilder::new()
            .with_tooltip("Sonde GPUI PowerPlanSync")
            .with_icon(tray_icon_image()?)
            .with_menu(Box::new(menu))
            .with_menu_on_left_click(false)
            .build()
            .map_err(|error| error.to_string())?;
        Ok((tray, open.id().clone(), quit.id().clone()))
    }

    fn tray_icon_image() -> Result<Icon, String> {
        const SIDE: u32 = 16;
        let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
        for y in 0..SIDE {
            for x in 0..SIDE {
                let inside = (2..14).contains(&x) && (2..14).contains(&y);
                rgba.extend_from_slice(if inside {
                    &[0x2f, 0x6f, 0xeb, 0xff]
                } else {
                    &[0, 0, 0, 0]
                });
            }
        }
        Icon::from_rgba(rgba, SIDE, SIDE).map_err(|error| error.to_string())
    }

    fn open_probe_window(
        cx: &mut App,
        open_window: &Cell<Option<WindowId>>,
    ) -> Option<WindowHandle<ProbeView>> {
        let bounds = Bounds::centered(None, size(px(520.), px(440.)), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Sonde GPUI".into()),
                appears_transparent: true,
                ..Default::default()
            }),
            ..Default::default()
        };
        match cx.open_window(options, |window, cx| {
            cx.new(|cx| ProbeView::new(window, cx))
        }) {
            Ok(handle) => {
                open_window.set(Some(handle.window_id()));
                cx.activate(true);
                Some(handle)
            }
            Err(error) => {
                eprintln!("Ouverture de la fenêtre impossible : {error}");
                None
            }
        }
    }

    /// `POWERPLANSYNC_PROBE_CLOSE=wm` ferme par `WM_CLOSE`, comme le bouton × de la barre de
    /// titre ou UI Automation, au lieu de `remove_window`. `wm-raw` laisse en plus Windows
    /// détruire la fenêtre, sans le contournement de [`ProbeView::new`].
    fn close_probe_window(window: Option<WindowHandle<ProbeView>>, cx: &mut gpui::AsyncApp) {
        let by_message =
            std::env::var("POWERPLANSYNC_PROBE_CLOSE").is_ok_and(|close| close.starts_with("wm"));
        if let Some(window) = window {
            let _ = window.update(cx, |_, window, _| {
                if by_message && let Some(hwnd) = window_hwnd(window) {
                    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
                } else {
                    window.remove_window();
                }
            });
        }
    }

    /// « Effets d'animation » de Windows. Une lecture échouée garde le mouvement.
    fn client_area_animation_enabled() -> bool {
        let mut enabled = BOOL(1);
        let read = unsafe {
            SystemParametersInfoW(
                SPI_GETCLIENTAREAANIMATION,
                0,
                Some((&mut enabled as *mut BOOL).cast()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
            )
        };
        read.is_err() || enabled.as_bool()
    }

    fn window_hwnd(window: &Window) -> Option<HWND> {
        match HasWindowHandle::window_handle(window).ok()?.as_raw() {
            RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as *mut _)),
            _ => None,
        }
    }

    /// Fournisseur UIA minimal dont l'hôte est la fenêtre. GPUI 0.3.9 ne pose aucune région
    /// active : un changement de `Role::Status` ne lève qu'un `NameChanged`, que le Narrateur
    /// ne lit pas hors focus. Une notification levée sur ce fournisseur est lue sans déplacer
    /// le focus. Le fournisseur hôte seul, renvoyé par `UiaHostProviderFromHwnd`, n'est pas
    /// relayé aux clients.
    #[implement(IRawElementProviderSimple)]
    struct Announcer {
        hwnd: HWND,
    }

    impl IRawElementProviderSimple_Impl for Announcer_Impl {
        fn ProviderOptions(&self) -> windows::core::Result<ProviderOptions> {
            Ok(ProviderOptions_ServerSideProvider)
        }

        fn GetPatternProvider(&self, _: UIA_PATTERN_ID) -> windows::core::Result<IUnknown> {
            Err(windows::core::Error::empty())
        }

        fn GetPropertyValue(&self, _: UIA_PROPERTY_ID) -> windows::core::Result<VARIANT> {
            Ok(VARIANT::default())
        }

        fn HostRawElementProvider(&self) -> windows::core::Result<IRawElementProviderSimple> {
            unsafe { UiaHostProviderFromHwnd(self.hwnd) }
        }
    }

    fn announce(hwnd: Option<HWND>, text: &str) {
        let Some(hwnd) = hwnd else { return };
        let provider: IRawElementProviderSimple = Announcer { hwnd }.into();
        let result = unsafe {
            UiaRaiseNotificationEvent(
                &provider,
                NotificationKind_ActionCompleted,
                NotificationProcessing_ImportantMostRecent,
                &BSTR::from(text),
                &BSTR::from("probe-status"),
            )
        };
        if let Err(error) = result {
            eprintln!("Annonce impossible : {error}");
        }
    }

    struct ProbeView {
        hwnd: Option<HWND>,
        focus_handle: FocusHandle,
        following: bool,
        selected: usize,
        status: SharedString,
        announcements: usize,
    }

    impl ProbeView {
        fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
            let focus_handle = cx.focus_handle();
            window.focus(&focus_handle, cx);
            // GPUI 0.3.9 sous Windows : une fenêtre détruite par `WM_CLOSE` garde son rendu
            // DirectX, environ 13 Mio par fermeture. `remove_window` le libère : la demande de
            // fermeture native est refusée et remplacée par ce chemin.
            if std::env::var("POWERPLANSYNC_PROBE_CLOSE").as_deref() != Ok("wm-raw") {
                window.on_window_should_close(cx, |window, _| {
                    window.remove_window();
                    false
                });
            }
            Self {
                hwnd: window_hwnd(window),
                focus_handle,
                following: true,
                selected: 0,
                status: "Prêt".into(),
                announcements: 0,
            }
        }

        fn set_status(&mut self, status: impl Into<SharedString>, cx: &mut Context<Self>) {
            self.status = status.into();
            announce(self.hwnd, &self.status);
            cx.notify();
        }

        fn show_selection(&mut self, source: &str, path: Option<PathBuf>, cx: &mut Context<Self>) {
            let status = match path {
                Some(path) => format!("{source} : {}", path.display()),
                None => format!("{source} : aucun fichier choisi"),
            };
            self.set_status(status, cx);
        }

        fn browse_with_gpui(&mut self, cx: &mut Context<Self>) {
            let paths = cx.prompt_for_paths(PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some("Choisir".into()),
            });
            cx.spawn(async move |this, cx| {
                let path = match paths.await {
                    Ok(Ok(paths)) => paths.and_then(|paths| paths.into_iter().next()),
                    Ok(Err(error)) => {
                        let _ = this.update(cx, |this, cx| {
                            this.set_status(format!("GPUI : échec du sélecteur ({error})"), cx);
                        });
                        return;
                    }
                    Err(_) => None,
                };
                let _ = this.update(cx, |this, cx| this.show_selection("GPUI", path, cx));
            })
            .detach();
        }

        /// La boucle modale du sélecteur distribue les messages de la fenêtre propriétaire.
        /// Appelé depuis un écouteur GPUI, elle relancerait les tâches pendant que `App` est
        /// emprunté : le sélecteur tourne donc sur son propre thread, comme les dialogues GPUI.
        fn browse_with_win32(&mut self, window: &mut Window, cx: &mut Context<Self>) {
            let owner = window_hwnd(window).map(|hwnd| hwnd.0 as isize);
            let (sender, receiver) = futures::channel::oneshot::channel();
            let started = std::thread::Builder::new()
                .name("probe-file-dialog".into())
                .spawn(move || {
                    let owner = owner.map(|hwnd| HWND(hwnd as *mut _));
                    let _ = sender.send(choose_executable(owner));
                });
            if let Err(error) = started {
                self.set_status(format!("Win32 : thread impossible ({error})"), cx);
                return;
            }
            cx.spawn(async move |this, cx| {
                let status = receiver.await;
                let _ = this.update(cx, |this, cx| match status {
                    Ok(Ok(path)) => this.show_selection("Win32", path, cx),
                    Ok(Err(error)) => this.set_status(format!("Win32 : {error}"), cx),
                    Err(_) => this.set_status("Win32 : sélecteur interrompu", cx),
                });
            })
            .detach();
        }
    }

    impl Render for ProbeView {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let following = self.following;
            let knob_offset = if following { px(22.) } else { px(2.) };
            div()
                .id("root")
                .role(Role::Application)
                .aria_label("Sonde GPUI")
                .track_focus(&self.focus_handle)
                .on_action(cx.listener(|_, _: &Tab, window, cx| window.focus_next(cx)))
                .on_action(cx.listener(|_, _: &TabPrev, window, cx| window.focus_prev(cx)))
                .on_action(cx.listener(|this, _: &Announce, _, cx| {
                    this.announcements += 1;
                    let count = this.announcements;
                    this.set_status(format!("Annonce de test {count}"), cx);
                }))
                .size_full()
                .flex()
                .flex_col()
                .bg(rgb(0xf7f7f8))
                .text_color(rgb(0x1b1b1f))
                .font_family("Segoe UI")
                .child(
                    div()
                        .id("titlebar")
                        .h(px(36.))
                        .flex()
                        .items_center()
                        .justify_between()
                        .pl_3()
                        .bg(rgb(0xe9e9ec))
                        .child(
                            div()
                                .id("title")
                                .flex_1()
                                .h_full()
                                .flex()
                                .items_center()
                                .window_control_area(WindowControlArea::Drag)
                                .child("Sonde GPUI"),
                        )
                        .child(
                            div()
                                .id("close")
                                .role(Role::Button)
                                .aria_label("Fermer la fenêtre")
                                .w(px(46.))
                                .h_full()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(|style| style.bg(rgb(0xc42b1c)).text_color(rgb(0xffffff)))
                                .window_control_area(WindowControlArea::Close)
                                .child("✕"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .p_4()
                        .child(
                            div()
                                .flex()
                                .gap_2()
                                .child(probe_button("browse-gpui", "Parcourir avec GPUI").on_click(
                                    cx.listener(|this, _, _, cx| this.browse_with_gpui(cx)),
                                ))
                                .child(
                                    probe_button("browse-win32", "Parcourir avec Win32").on_click(
                                        cx.listener(|this, _, window, cx| {
                                            this.browse_with_win32(window, cx)
                                        }),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    div()
                                        .id("follow")
                                        .focusable()
                                        .tab_stop(true)
                                        .role(Role::Switch)
                                        .aria_label("Suivre")
                                        .aria_toggled(if following {
                                            Toggled::True
                                        } else {
                                            Toggled::False
                                        })
                                        .w(px(44.))
                                        .h(px(24.))
                                        .rounded_full()
                                        .cursor_pointer()
                                        .bg(if following {
                                            rgb(0x2f6feb)
                                        } else {
                                            rgb(0x8a8a93)
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.following = !this.following;
                                            let state = if this.following {
                                                "activé"
                                            } else {
                                                "désactivé"
                                            };
                                            this.set_status(format!("Suivi {state}"), cx);
                                        }))
                                        .child(
                                            div()
                                                .size(px(20.))
                                                .mt(px(2.))
                                                .rounded_full()
                                                .bg(rgb(0xffffff))
                                                .with_spring(
                                                    "follow-knob",
                                                    SpringAnimation::new(SWITCH_SPRING)
                                                        .to(knob_offset)
                                                        .with_epsilon(0.25),
                                                    |knob, offset| knob.ml(offset),
                                                ),
                                        ),
                                )
                                .child("Suivre"),
                        )
                        .child(
                            div()
                                .id("software")
                                .role(Role::List)
                                .aria_label("Logiciels associés")
                                // AccessKit lit la taille sur le conteneur et compte les
                                // positions à partir de 0.
                                .aria_size_of_set(SOFTWARE.len())
                                .flex()
                                .flex_col()
                                .gap_1()
                                .children(SOFTWARE.iter().enumerate().map(|(index, name)| {
                                    let selected = index == self.selected;
                                    div()
                                        .id(("software-item", index))
                                        .focusable()
                                        .tab_stop(true)
                                        .role(Role::ListItem)
                                        .aria_label(SharedString::from(format!(
                                            "{}. {name}",
                                            index + 1
                                        )))
                                        .aria_position_in_set(index)
                                        .aria_selected(selected)
                                        .px_2()
                                        .py_1()
                                        .rounded_md()
                                        .when(selected, |item| item.bg(rgb(0xdbe6fd)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.selected = index;
                                            this.set_status(format!("{name} sélectionné"), cx);
                                        }))
                                        .child(format!("{}. {name}", index + 1))
                                })),
                        )
                        .child(
                            div()
                                .id("status")
                                .role(Role::Status)
                                .aria_label(self.status.clone())
                                .text_sm()
                                .child(self.status.clone()),
                        ),
                )
        }
    }

    fn probe_button(id: &'static str, label: &'static str) -> gpui::Stateful<gpui::Div> {
        div()
            .id(id)
            .focusable()
            .tab_stop(true)
            .role(Role::Button)
            .aria_label(label)
            .px_3()
            .py_1()
            .rounded_md()
            .bg(rgb(0x2f6feb))
            .text_color(rgb(0xffffff))
            .cursor_pointer()
            .child(label)
    }
}

#[cfg(windows)]
mod route {
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::{Duration, Instant};

    use gpui::{
        App, Bounds, Context, Hsla, PathBuilder, Pixels, Point, QuitMode, Window, WindowBounds,
        WindowOptions, canvas, div, point, prelude::*, px, rgb, size,
    };
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    /// Le motif tient dans 200 x 130 px à 100 %.
    const WIDTH: f32 = 200.;
    const HEIGHT: f32 = 130.;
    const SCALES: [f32; 3] = [1., 1.5, 2.];
    /// Fond, voie principale, déviation, voie non empruntée : clair, sombre, contrasté.
    const THEMES: [[u32; 4]; 3] = [
        [0xf1f4f7, 0x1c5fc4, 0xcf1b5b, 0xc9d2de],
        [0x0d1c30, 0x6aa5ff, 0xff6c9b, 0x314863],
        [0x000000, 0xffffff, 0xd6b4fd, 0xa6a6a6],
    ];
    const FRAMES: usize = 300;

    #[derive(Default)]
    struct Costs {
        paint: Vec<Duration>,
        intervals: Vec<Duration>,
        last: Option<Instant>,
    }

    struct RouteView {
        draws: bool,
        animates: bool,
        costs: Rc<RefCell<Costs>>,
    }

    fn cpu_time() -> Duration {
        let mut times = [FILETIME::default(); 4];
        let [creation, exit, kernel, user] = &mut times;
        unsafe { GetProcessTimes(GetCurrentProcess(), creation, exit, kernel, user) }.unwrap();
        let ticks =
            |time: &FILETIME| u64::from(time.dwHighDateTime) << 32 | u64::from(time.dwLowDateTime);
        Duration::from_nanos((ticks(&times[2]) + ticks(&times[3])) * 100)
    }

    fn stroke(points: &[Point<Pixels>], width: Pixels, color: Hsla, window: &mut Window) {
        let mut path = PathBuilder::stroke(width);
        path.move_to(points[0]);
        for to in &points[1..] {
            path.line_to(*to);
        }
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    }

    fn draw(bounds: Bounds<Pixels>, colors: [u32; 4], unit: f32, window: &mut Window) {
        let at = |x: f32, y: f32| bounds.origin + point(px(x * unit), px(y * unit));
        let [ground, main, branch, idle] = colors.map(|color| Hsla::from(rgb(color)));
        let width = px(10. * unit);
        stroke(&[at(0., 114.), at(20., 114.)], width, main, window);
        stroke(&[at(20., 114.), at(200., 114.)], width, idle, window);
        stroke(
            &[at(20., 114.), at(114., 20.), at(200., 20.)],
            width,
            branch,
            window,
        );
        for (radius, color) in [(15., branch), (6., ground)] {
            let radii = point(px(radius * unit), px(radius * unit));
            let mut circle = PathBuilder::fill();
            circle.move_to(at(150. - radius, 20.));
            circle.arc_to(radii, px(0.), false, true, at(150. + radius, 20.));
            circle.arc_to(radii, px(0.), false, true, at(150. - radius, 20.));
            circle.close();
            if let Ok(circle) = circle.build() {
                window.paint_path(circle, color);
            }
        }
    }

    impl Render for RouteView {
        fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            if self.animates {
                window.request_animation_frame();
            }
            let mut costs = self.costs.borrow_mut();
            let now = Instant::now();
            if let Some(last) = costs.last.replace(now) {
                costs.intervals.push(now - last);
            }
            let physical = 1. / window.scale_factor();
            div().size_full().flex().children(THEMES.map(|colors| {
                div()
                    .h_full()
                    .w(px(WIDTH * 2. * physical))
                    .bg(rgb(colors[0]))
                    .children(SCALES.map(|scale| {
                        let unit = scale * physical;
                        let (draws, costs) = (self.draws, Rc::clone(&self.costs));
                        canvas(
                            |_, _, _| {},
                            move |bounds, _, window, _| {
                                if draws {
                                    let start = Instant::now();
                                    draw(bounds, colors, unit, window);
                                    costs.borrow_mut().paint.push(start.elapsed());
                                }
                            },
                        )
                        .w(px(WIDTH * unit))
                        .h(px(HEIGHT * unit))
                    }))
            }))
        }
    }

    fn median(mut values: Vec<Duration>) -> Duration {
        values.sort();
        values.get(values.len() / 2).copied().unwrap_or_default()
    }

    pub fn run(hold: bool) {
        gpui_platform::application()
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(move |cx: &mut App| {
                let costs = Rc::new(RefCell::new(Costs::default()));
                let shared = Rc::clone(&costs);
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(WIDTH * 6.), px(HEIGHT * 4.5)),
                        cx,
                    ))),
                    ..Default::default()
                };
                let window = cx
                    .open_window(options, |_, cx| {
                        cx.new(|_| RouteView {
                            draws: true,
                            animates: !hold,
                            costs: shared,
                        })
                    })
                    .expect("fenêtre de la sonde");
                if hold {
                    return;
                }
                cx.spawn(async move |cx| {
                    let executor = cx.background_executor().clone();
                    executor.timer(Duration::from_secs(1)).await;
                    for draws in [false, true, false, true] {
                        let _ = window.update(cx, |view, _, _| view.draws = draws);
                        executor.timer(Duration::from_millis(200)).await;
                        *costs.borrow_mut() = Costs::default();
                        let cpu = cpu_time();
                        while costs.borrow().intervals.len() < FRAMES {
                            executor.timer(Duration::from_millis(20)).await;
                        }
                        let spent = cpu_time() - cpu;
                        let costs = costs.take();
                        let frames = costs.intervals.len();
                        println!(
                            "route draws={draws} frames={frames} interval_median={:?} \
                             motif_median={:?} cpu_per_frame={:?}",
                            median(costs.intervals),
                            median(costs.paint),
                            spent / frames as u32,
                        );
                    }
                    cx.update(|cx| cx.quit());
                })
                .detach();
            });
    }
}
