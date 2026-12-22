use super::*;

fn libraries(tree: &TempTree, paths: &[&Path]) {
    let entries: String = paths
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let path = text(path).replace('\\', "\\\\");
            format!("\t\"{i}\"\n\t{{\n\t\t\"path\"\t\t\"{path}\"\n\t}}\n")
        })
        .collect();
    tree.write(
        "Steam/steamapps/libraryfolders.vdf",
        format!("\"libraryfolders\"\n{{\n{entries}}}\n"),
    );
}

#[test]
fn steam_reads_every_library_once_and_skips_an_unplugged_one() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    let first = steam_game(&tree, "Steam", 10, "Hades", 4);
    let second = steam_game(&tree, "Disque D/SteamLibrary", 20, "Factorio", 4);
    libraries(
        &tree,
        &[
            &tree.path("Steam"),
            &tree.path("Disque D/SteamLibrary"),
            &tree.path("Débranché"),
        ],
    );

    let catalogue = read(&registry, &tree);

    let found: Vec<_> = catalogue
        .games
        .iter()
        .map(|g| (g.name.as_str(), g.launcher, g.directory.as_path()))
        .collect();
    assert_eq!(
        found,
        [
            ("Factorio", Launcher::Steam, second.as_path()),
            ("Hades", Launcher::Steam, first.as_path()),
        ]
    );
    assert_eq!(reason(&catalogue, Launcher::Steam), None);
}

#[test]
fn steam_keeps_a_game_waiting_for_an_update_but_not_an_uninstalled_one() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    steam_game(&tree, "Steam", 1, "Installé", 4);
    steam_game(&tree, "Steam", 2, "Mise à jour en attente", 6);
    steam_game(&tree, "Steam", 3, "En téléchargement", 1026);
    steam_game(&tree, "Steam", 4, "Désinstallé", 1);
    assert_eq!(
        names(&read(&registry, &tree)),
        ["Installé", "Mise à jour en attente"]
    );
}

#[test]
fn steam_tools_and_runtimes_are_not_games() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    steam_game(
        &tree,
        "Steam",
        228_980,
        "Steamworks Common Redistributables",
        4,
    );
    steam_game(&tree, "Steam", 250_820, "SteamVR", 4);
    steam_game(&tree, "Steam", 9_001, "Proton 12.0", 4);
    steam_game(&tree, "Steam", 9_002, "Steam Linux Runtime 5.0", 4);
    steam_game(&tree, "Steam", 9_003, "Proton Pulse", 4);
    assert_eq!(names(&read(&registry, &tree)), ["Proton Pulse"]);
}

#[test]
fn a_truncated_steam_manifest_does_not_hide_the_other_games() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    steam_game(&tree, "Steam", 1, "Hades", 4);
    tree.write(
        "Steam/steamapps/appmanifest_2.acf",
        "\"AppState\"\n{\n\t\"appid\"\t\"2\"\n\t\"name\"\t\"Fac",
    );
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), ["Hades"]);
    assert_eq!(reason(&catalogue, Launcher::Steam), None);
}

#[test]
fn steam_with_only_unknown_files_is_ignored_with_that_reason() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    tree.write("Steam/steamapps/appmanifest_2.acf", [0_u8; 64]);
    assert_eq!(
        reason(&read(&registry, &tree), Launcher::Steam),
        Some(IgnoredReason::UnknownFormat)
    );

    steam_game(&tree, "Steam", 1, "Hades", 4);
    tree.write(
        "Steam/steamapps/libraryfolders.vdf",
        "\"libraryfolders\"\n{\n\t\"0\"",
    );
    let catalogue = read(&registry, &tree);
    assert_eq!(names(&catalogue), [""; 0]);
    assert_eq!(
        reason(&catalogue, Launcher::Steam),
        Some(IgnoredReason::UnknownFormat)
    );
}

#[test]
fn a_steam_folder_outside_its_library_is_refused() {
    let tree = TempTree::new();
    let registry = steam_registry(&tree);
    tree.dir("Steam/steamapps/common");
    for (id, dir) in [(1, ".."), (2, "../../../Ailleurs"), (3, "")] {
        tree.write(
            &format!("Steam/steamapps/appmanifest_{id}.acf"),
            format!(
                "\"AppState\"\n{{\n\"name\" \"x\"\n\"StateFlags\" \"4\"\n\"appid\" \"{id}\"\n\"installdir\" \"{dir}\"\n}}"
            ),
        );
    }
    tree.dir("Ailleurs");
    assert_eq!(names(&read(&registry, &tree)), [""; 0]);
}

#[test]
fn absent_launchers_are_ignored_without_an_error() {
    let tree = TempTree::new();
    let catalogue = read(&FakeRegistry::default(), &tree);
    assert!(catalogue.games.is_empty());
    assert_eq!(
        catalogue.ignored,
        [
            Launcher::Steam,
            Launcher::EpicGames,
            Launcher::Gog,
            Launcher::EaApp,
            Launcher::UbisoftConnect,
            Launcher::BattleNet,
        ]
        .map(|launcher| IgnoredLauncher {
            launcher,
            reason: IgnoredReason::Absent
        })
    );
    let without_program_data = read_catalogue(&Sources {
        registry: &FakeRegistry::default(),
        program_data: None,
    });
    assert_eq!(without_program_data, catalogue);
}

const MANIFESTS: &str = "ProgramData/Epic/EpicGamesLauncher/Data/Manifests";

fn epic_item(tree: &TempTree, file: &str, dir: &Path, fields: serde_json::Value) {
    let mut item = serde_json::json!({
        "bIsIncompleteInstall": false,
        "LaunchExecutable": "",
        "AppCategories": ["public", "games", "applications"],
        "DisplayName": file,
        "InstallLocation": text(dir),
        "AppName": file,
        "MainGameAppName": file,
    });
    for (key, value) in fields.as_object().unwrap() {
        item[key] = value.clone();
    }
    tree.write(&format!("{MANIFESTS}/{file}.item"), item.to_string());
}

#[test]
fn epic_games_come_with_their_declared_file() {
    let tree = TempTree::new();
    let dir = tree.dir("Epic/Vallee");
    let exe = tree.sized("Epic/Vallee/Vallee/Binaries/Win64/Vallee.exe", 1);
    epic_item(
        &tree,
        "Brume",
        &dir,
        serde_json::json!({
            "DisplayName": "La Vallée brumeuse",
            "LaunchExecutable": "Vallee/Binaries/Win64/Vallee.exe",
        }),
    );
    let catalogue = read(&FakeRegistry::default(), &tree);
    assert_eq!(
        catalogue.games,
        [InstalledGame {
            name: "La Vallée brumeuse".into(),
            launcher: Launcher::EpicGames,
            directory: dir,
            declared: Some(exe.clone()),
            candidates: vec![exe],
        }]
    );
}

#[test]
fn epic_addons_engines_and_unfinished_installs_are_not_games() {
    let tree = TempTree::new();
    let dir = tree.dir("Epic/Jeu");
    epic_item(&tree, "Jeu", &dir, serde_json::json!({}));
    epic_item(
        &tree,
        "Extension",
        &dir,
        serde_json::json!({ "MainGameAppName": "Jeu" }),
    );
    epic_item(
        &tree,
        "Moteur",
        &tree.dir("Epic/UE"),
        serde_json::json!({ "AppCategories": ["public", "engines"] }),
    );
    epic_item(
        &tree,
        "Phare",
        &tree.dir("Epic/Phare"),
        serde_json::json!({ "bIsIncompleteInstall": true }),
    );
    assert_eq!(names(&read(&FakeRegistry::default(), &tree)), ["Jeu"]);
}

#[test]
fn a_truncated_epic_manifest_hides_the_launcher_only_when_nothing_else_is_readable() {
    let tree = TempTree::new();
    tree.write(&format!("{MANIFESTS}/Casse.item"), "{ \"AppName\": \"Ca");
    let catalogue = read(&FakeRegistry::default(), &tree);
    assert_eq!(
        reason(&catalogue, Launcher::EpicGames),
        Some(IgnoredReason::UnknownFormat)
    );

    epic_item(&tree, "Jeu", &tree.dir("Epic/Jeu"), serde_json::json!({}));
    let catalogue = read(&FakeRegistry::default(), &tree);
    assert_eq!(names(&catalogue), ["Jeu"]);
    assert_eq!(reason(&catalogue, Launcher::EpicGames), None);
}
