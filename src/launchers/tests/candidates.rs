use super::*;

/// Le jeu « Baldur's Gate 3 », dans le dossier `Jeu`, avec ce fichier déclaré.
fn game(tree: &TempTree, declared: &str) -> InstalledGame {
    let registry = gog_game(
        FakeRegistry::default(),
        "1",
        "Baldur's Gate 3",
        &tree.dir("Jeu"),
        declared,
    );
    read(&registry, tree).games.remove(0)
}

#[test]
fn candidates_follow_the_documented_order() {
    let tree = TempTree::new();
    let small = tree.sized("Jeu/outil.exe", 10);
    let large = tree.sized("Jeu/moteur.exe", 900);
    let initials = tree.sized("Jeu/bin/bg3_dx11.exe", 5);
    let contained = tree.sized("Jeu/bin/BaldursGate.exe", 4);
    let exact = tree.sized("Jeu/bin/BaldursGate3.exe", 3);
    let folder = tree.sized("Jeu/bin/jeu.EXE", 2);
    let shipping = tree.sized("Jeu/Projet/Binaries/Win64/Projet-Win64-Shipping.exe", 1);
    tree.sized("Jeu/lisezmoi.txt", 5_000);

    let found = game(&tree, "");
    assert_eq!(
        found.candidates,
        [
            &shipping, &exact, &folder, &contained, &initials, &large, &small
        ]
        .map(Clone::clone)
    );
    assert_eq!(found.declared, None);
    assert_eq!(found.proposed(), None, "plusieurs candidats : à choisir");

    let found = game(&tree, "outil.exe");
    assert_eq!(found.candidates[..2], [small.clone(), shipping]);
    assert_eq!(found.candidates.len(), 7);
    assert_eq!(found.proposed(), Some(small.as_path()));
}

#[test]
fn a_single_candidate_is_proposed_and_none_is_an_empty_list() {
    let tree = TempTree::new();
    assert!(game(&tree, "").candidates.is_empty());
    assert_eq!(game(&tree, "").proposed(), None);

    let only = tree.sized("Jeu/x.exe", 1);
    let found = game(&tree, "");
    assert_eq!(found.declared, None);
    assert_eq!(found.proposed(), Some(only.as_path()));
}

#[test]
fn a_declared_file_alone_is_proposed_even_deeper_than_the_search() {
    let tree = TempTree::new();
    let deep = tree.sized("Jeu/1/2/3/4/5/6/7/x.exe", 1);
    let found = game(&tree, "1/2/3/4/5/6/7/x.exe");
    assert_eq!(found.declared, Some(deep.clone()));
    assert_eq!(found.candidates, [deep]);
}

#[test]
fn a_declared_launcher_missing_file_or_script_counts_as_undeclared() {
    let tree = TempTree::new();
    tree.sized("Jeu/Launcher.exe", 1);
    tree.sized("Jeu/jeu.bat", 1);
    let only = tree.sized("Jeu/x.exe", 1);
    for declared in ["Launcher.exe", "absent.exe", "jeu.bat"] {
        let found = game(&tree, declared);
        assert_eq!(found.declared, None, "{declared}");
        assert_eq!(found.proposed(), Some(only.as_path()), "{declared}");
    }
}

#[test]
fn a_declared_file_written_another_way_is_listed_once() {
    let tree = TempTree::new();
    let exe = tree.sized("Jeu/bin/x.exe", 1);
    let found = game(&tree, "bin/../bin/x.exe");
    assert_eq!(found.declared.as_ref(), Some(&exe));
    assert_eq!(found.candidates, [exe]);
}

#[test]
fn programs_that_are_not_the_game_are_left_out() {
    let tree = TempTree::new();
    for excluded in [
        "UnityCrashHandler64.exe",
        "CrashReportClient-Win64-Shipping.exe",
        "crashpad_handler.exe",
        "BsSndRpt64.exe",
        "BlizzardError.exe",
        "Diablo IV Launcher.exe",
        "start_protected_game.exe",
        "UplayLaunch.exe",
        "setup.exe",
        "Install.exe",
        "GameInstaller.exe",
        "unins000.exe",
        "Uninstall.exe",
        "vc_redist.x64.exe",
        "UE4PrereqSetup_x64.exe",
        "DXSETUP.exe",
        "dotNetFx40_Full_x86_x64.exe",
        "UnrealCEFSubProcess.exe",
        "EasyAntiCheat_EOS_Setup.exe",
        "EAAntiCheat.GameService.exe",
        "BEService_x64.exe",
        "Jeu_BE.exe",
        "FortniteClient-Win64-Shipping_EAC.exe",
        "_CommonRedist/x/quelconque.exe",
        "EasyAntiCheat/quelconque.exe",
        "BattlEye/quelconque.exe",
        "__Installer/quelconque.exe",
    ] {
        tree.sized(&format!("Jeu/{excluded}"), 1);
    }
    let kept = ["CrashBandicoot.exe", "Jeu_DirectX12.exe", "adobe.exe"]
        .map(|name| tree.sized(&format!("Jeu/{name}"), 1));
    let mut found = game(&tree, "").candidates;
    found.sort();
    assert_eq!(found, kept);
}

#[test]
fn the_search_stops_after_six_levels() {
    let tree = TempTree::new();
    let sixth = tree.sized("Jeu/2/3/4/5/6/x.exe", 1);
    tree.sized("Jeu/2/3/4/5/6/7/y.exe", 1);
    assert_eq!(game(&tree, "").candidates, [sixth]);
}

#[test]
fn the_search_stops_at_the_entry_limit_nearest_folders_first() {
    let tree = TempTree::new();
    let near = tree.sized("Jeu/proche.exe", 1);
    tree.sized("Jeu/a/loin.exe", 1);
    let dir = tree.path("Jeu");
    let paths = |limit| {
        let mut paths: Vec<_> = crate::launchers::candidates::executables(&dir, limit)
            .into_iter()
            .map(|file| file.path)
            .collect();
        paths.sort();
        paths
    };
    assert_eq!(paths(3), [tree.path("Jeu/a/loin.exe"), near.clone()]);
    assert_eq!(paths(2), [near]);
}

#[test]
fn sixteen_candidates_are_kept() {
    let tree = TempTree::new();
    for i in 1..=20 {
        tree.sized(&format!("Jeu/{i:02}.exe"), i);
    }
    let found = game(&tree, "01.exe").candidates;
    assert_eq!(found.len(), MAX_CANDIDATES);
    assert_eq!(found[0], tree.path("Jeu/01.exe"));
    assert_eq!(found[1], tree.path("Jeu/20.exe"));
    assert_eq!(found[15], tree.path("Jeu/06.exe"));
}

#[cfg(windows)]
fn link_dir(target: &Path, link: &Path) {
    let status = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .args([link, target])
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success());
}
#[cfg(unix)]
fn link_dir(target: &Path, link: &Path) {
    std::os::unix::fs::symlink(target, link).unwrap();
}

#[test]
fn junctions_are_not_followed_inside_a_game() {
    let tree = TempTree::new();
    let inside = tree.sized("Jeu/x.exe", 1);
    tree.sized("Ailleurs/y.exe", 1);
    link_dir(&tree.path("Ailleurs"), &tree.path("Jeu/lien"));
    link_dir(&tree.path("Jeu"), &tree.path("Jeu/boucle"));
    assert_eq!(game(&tree, "").candidates, [inside]);
}
