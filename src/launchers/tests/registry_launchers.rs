use super::*;

fn uninstall_entry(
    registry: FakeRegistry,
    key: &str,
    name: &str,
    dir: &Path,
    publisher: &str,
    command: &str,
) -> FakeRegistry {
    registry.key(
        Hive::LocalMachine,
        &format!(r"{UNINSTALL_32}\{key}"),
        &[
            ("DisplayName", name),
            ("InstallLocation", text(dir)),
            ("Publisher", publisher),
            ("UninstallString", command),
        ],
    )
}
fn ea_game(registry: FakeRegistry, key: &str, name: &str, dir: &Path) -> FakeRegistry {
    let command = r#""C:\Program Files\Common Files\EAInstaller\Cleanup.exe" uninstall_game"#;
    uninstall_entry(registry, key, name, dir, "Electronic Arts", command)
}
fn blizzard(uid: &str) -> String {
    format!(r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --lang=frFR --uid={uid}"#)
}

#[test]
fn gog_games_come_with_their_declared_file_but_without_their_addons() {
    let tree = TempTree::new();
    let dir = tree.dir("GOG/Planete");
    let exe = tree.sized("GOG/Planete/bin/planete.exe", 1);
    let registry = gog_game(
        FakeRegistry::default(),
        "1",
        "Planète Lointaine",
        &dir,
        text(&exe),
    )
    .key(
        Hive::LocalMachine,
        &format!(r"{GOG_GAMES}\2"),
        &[
            ("gameName", "Planète Lointaine : bande-son"),
            ("path", text(&dir)),
            ("dependsOn", "1"),
        ],
    );
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), ["Planète Lointaine"]);
    assert_eq!(catalogue.games[0].launcher, Launcher::Gog);
    assert_eq!(catalogue.games[0].declared, Some(exe));
}

#[test]
fn ea_games_exclude_the_app_itself_and_the_games_installed_by_steam() {
    let tree = TempTree::new();
    let dir = tree.dir("EA/Course");
    let registry = ea_game(FakeRegistry::default(), "{1}", "Course Lointaine", &dir);
    let registry = ea_game(registry, "{2}", "EA app", &tree.dir("EA Desktop"));
    let registry = ea_game(registry, "Steam App 3", "Course", &tree.dir("Course A"));
    let registry = uninstall_entry(
        registry,
        "{4}",
        "Course Rapide",
        &tree.dir("Course B"),
        "Electronic Arts",
        r#""C:\Steam\steam.exe" steam://uninstall/4"#,
    );
    let registry = uninstall_entry(registry, "{5}", "Autre", &tree.dir("Autre"), "Autre", "x");
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), ["Course Lointaine"]);
    assert_eq!(catalogue.games[0].launcher, Launcher::EaApp);
    assert_eq!(catalogue.games[0].directory, dir);
}

#[test]
fn an_installed_launcher_without_games_is_not_absent() {
    let tree = TempTree::new();
    let registry = ea_game(
        FakeRegistry::default(),
        "{2}",
        "EA app",
        &tree.dir("EA Desktop"),
    );
    let registry = uninstall_entry(
        registry,
        "Battle.net",
        "Battle.net",
        &tree.dir("Battle.net"),
        "Blizzard Entertainment",
        &blizzard("battle.net"),
    );
    let catalogue = read(&registry, &tree);
    assert!(catalogue.games.is_empty());
    assert_eq!(reason(&catalogue, Launcher::EaApp), None);
    assert_eq!(reason(&catalogue, Launcher::BattleNet), None);
}

#[test]
fn ubisoft_games_are_named_by_their_uninstall_entry_or_their_folder() {
    let tree = TempTree::new();
    let rivages = tree.dir("Ubisoft/Rivages");
    let horizon = tree.dir("Ubisoft/Cap Horizon");
    let install = |registry: FakeRegistry, id: &str, dir: &Path| {
        registry.key(
            Hive::LocalMachine,
            &format!(r"{UBISOFT_INSTALLS}\{id}"),
            &[("InstallDir", &format!("{}/", text(dir).replace('\\', "/")))],
        )
    };
    let registry = install(FakeRegistry::default(), "11", &rivages);
    let registry = install(registry, "12", &horizon).key(
        Hive::LocalMachine,
        &format!(r"{UNINSTALL_32}\Uplay Install 11"),
        &[("DisplayName", "Les Rives d'Argent")],
    );
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), ["Les Rives d'Argent", "Cap Horizon"]);
    assert_eq!(catalogue.games[0].directory, rivages);
    assert_eq!(catalogue.games[1].directory, horizon);
    assert_eq!(catalogue.games[1].launcher, Launcher::UbisoftConnect);
}

#[test]
fn battlenet_games_are_those_removed_by_the_blizzard_uninstaller() {
    let tree = TempTree::new();
    let add = |registry, key: &str, command: &str| {
        let dir = tree.dir(key);
        uninstall_entry(registry, key, key, &dir, "Blizzard Entertainment", command)
    };
    let registry = add(FakeRegistry::default(), "Diablo IV", &blizzard("fenris"));
    let registry = add(registry, "Battle.net", &blizzard("battle.net"));
    let registry = add(registry, "Sans identifiant", &blizzard(""));
    let registry = add(registry, "Autre", r#""C:\Autre\uninstall.exe" --uid=x"#);
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), ["Diablo IV"]);
    assert_eq!(catalogue.games[0].launcher, Launcher::BattleNet);
}

#[test]
fn an_entry_seen_in_two_registry_views_counts_once() {
    let tree = TempTree::new();
    let dir = tree.dir("Wow");
    let command = blizzard("wow");
    let values = [
        ("DisplayName", "World of Warcraft"),
        ("InstallLocation", text(&dir)),
        ("UninstallString", command.as_str()),
    ];
    let registry = FakeRegistry::default()
        .key(Hive::LocalMachine, &format!(r"{UNINSTALL}\wow"), &values)
        .key(Hive::CurrentUser, &format!(r"{UNINSTALL}\WOW"), &values);
    assert_eq!(names(&read(&registry, &tree)), ["World of Warcraft"]);
}

#[test]
fn a_denied_registry_key_is_reported_as_unreadable() {
    let tree = TempTree::new();
    let registry = FakeRegistry::default()
        .deny(Hive::LocalMachine, GOG_GAMES)
        .deny(Hive::LocalMachine, UNINSTALL_32);
    let catalogue = read(&registry, &tree);
    for launcher in [Launcher::Gog, Launcher::EaApp, Launcher::BattleNet] {
        assert_eq!(
            reason(&catalogue, launcher),
            Some(IgnoredReason::Unreadable)
        );
    }
}

#[test]
fn a_folder_declared_by_an_earlier_launcher_is_not_repeated() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    let steam = steam_game(&tree, "Steam", 1, "Rivages", 4);
    let same_folder = steam.join("..").join("Rivages");
    let registry = gog_game(registry, "1", "Planète", &tree.dir("GOG/Planete"), "");
    let registry = registry.key(
        Hive::LocalMachine,
        &format!(r"{UBISOFT_INSTALLS}\11"),
        &[("InstallDir", text(&same_folder))],
    );
    let registry = ea_game(registry, "{1}", "Course", &tree.dir("EA/Course"));
    let catalogue = read(&registry, &tree);
    let found: Vec<_> = catalogue
        .games
        .iter()
        .map(|g| (g.name.as_str(), g.launcher))
        .collect();
    assert_eq!(
        found,
        [
            ("Rivages", Launcher::Steam),
            ("Planète", Launcher::Gog),
            ("Course", Launcher::EaApp),
        ]
    );
}

#[test]
fn two_games_of_one_launcher_in_one_folder_are_both_kept() {
    let tree = TempTree::new();
    let dir = tree.dir("GOG/Trilogie");
    let registry = gog_game(FakeRegistry::default(), "1", "Tome I", &dir, "un.exe");
    let registry = gog_game(registry, "2", "Tome II", &dir, "deux.exe");
    assert_eq!(names(&read(&registry, &tree)), ["Tome I", "Tome II"]);
}

#[test]
fn a_game_whose_folder_is_missing_or_unusable_is_left_out() {
    let tree = TempTree::new();
    let registry = FakeRegistry::default();
    let registry = gog_game(registry, "1", "Disparu", &tree.path("Disparu"), "");
    let registry = gog_game(registry, "2", "Relatif", Path::new("src"), "");
    let root = tree.0.ancestors().last().unwrap().to_owned();
    let registry = gog_game(registry, "3", "Disque entier", &root, "");
    let registry = gog_game(registry, "4", "Vide", Path::new(""), "");
    let catalogue = read(&registry, &tree);
    assert!(catalogue.games.is_empty());
    assert_eq!(reason(&catalogue, Launcher::Gog), None);
}

#[cfg(windows)]
#[test]
fn a_network_folder_is_never_opened() {
    assert_eq!(local_path(Path::new(r"\\serveur\jeux\Hades")), None);
    assert_eq!(local_path(Path::new(r"\\?\UNC\serveur\jeux\Hades")), None);
    assert_eq!(
        local_path(Path::new("d:/Jeux/Hades/")),
        Some(PathBuf::from(r"d:\Jeux\Hades"))
    );
}

#[test]
fn games_beyond_the_limit_are_counted() {
    let tree = TempTree::new();
    let dir = tree.dir("GOG");
    let registry = (0..MAX_GAMES + 2).fold(FakeRegistry::default(), |registry, i| {
        gog_game(registry, &format!("{i:04}"), &format!("Jeu {i}"), &dir, "")
    });
    let catalogue = read(&registry, &tree);
    assert_eq!(catalogue.games.len(), MAX_GAMES);
    assert_eq!(catalogue.omitted, 2);
    assert_eq!(catalogue.games[0].name, "Jeu 0");
}
