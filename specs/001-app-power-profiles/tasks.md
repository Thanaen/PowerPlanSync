---
description: "Tâches de réalisation de PowerPlanSync issues de la conception spec-kit"
---

# Tasks: Associer un plan d'alimentation à un logiciel

**Input**: documents de `specs/001-app-power-profiles/`.

**Prerequisites**: `plan.md`, `spec.md`, `research.md`, `data-model.md` et `contracts/`.

**Tests**: exigés par FR-026 et la constitution pour les décisions sensibles.
Les tests de comportement précèdent la logique correspondante. Les contrôles UI et ressources
portent sur Windows réel, pas uniquement sur les tests automatisés.

**Organization**: fondations communes puis parcours indépendamment démontrables, dans l'ordre P1 puis P2.
Les phases 1 à 6 décrivent la version Slint ; leurs cases cochées reflètent ce code et ses preuves.
Les phases 7 à 14 migrent l'interface vers GPUI (D12 à D18 de `research.md`). La phase 13 place
la fenêtre dans un processus séparé (D17, D18). La phase 15 valide la livraison sur l'interface GPUI.
Les phases 16 et 17 appliquent l'identité Aiguillage (D19) et ajoutent les jeux installés (D20). Elles
précèdent les essais encore ouverts de la phase 15, malgré leur numéro.

## Format: `[ID] [P?] [Story] Description`

Chaque tâche porte un identifiant, un chemin cible et les exigences couvertes.
`[P]` indique des fichiers disjoints après les prérequis précisés plus bas.
Les mesures et essais qui changent le plan Windows ne s'exécutent jamais simultanément.

Une tâche remplacée garde son identifiant et sa case d'origine. Sa description est barrée et
suivie de « → remplacée par » et des tâches GPUI qui la reprennent. Une case cochée remplacée
reste la preuve historique de l'interface Slint. Une case vide remplacée ne s'exécute plus.

## Path Conventions

Les chemins sont relatifs à la racine du projet. La couche GPUI vit dans `src/interface/`, ses
ressources dans `assets/`. `ui/` et `src/ui.rs` ont disparu en T071. Les preuves restent sous le
dossier de cette spec.

## Phase 1: Setup et faisabilité

**Purpose**: vérifier les contraintes qui peuvent invalider le choix technique avant le produit complet.

- [x] T001 Vérifier Rust MSVC et le SDK Windows, épingler outils et dépendances stables compatibles dans `rust-toolchain.toml`, `Cargo.toml` et `Cargo.lock`, créer `src/main.rs`, `src/lib.rs` et `build.rs`, et consigner les versions dans `specs/001-app-power-profiles/evidence/toolchain.md`. Couvre FR-026.
- [x] T002 Construire `examples/windows_probe.rs` pour énumérer les plans, lire les noms, tester une bascule explicite avec restauration finale, lire les chemins et vérifier le verrou global sous compte standard. Mesurer aussi sortie réelle, observation, grâce et confirmation Windows avec sorties réparties entre les observations. Consigner les résultats dans `specs/001-app-power-profiles/evidence/windows-probe.md`. Couvre FR-001, FR-004, FR-010, FR-016, SC-002.
- [x] T003 [P] ~~Construire `examples/ui_probe.rs` avec les contrôles Slint standards, une notification et une fenêtre créée puis détruite à la demande. Documenter la version fournissant les API choisies et les obligations de distribution dans `specs/001-app-power-profiles/evidence/ui-probe.md`. Couvre FR-019, SC-007.~~ → remplacée par T047.
- [x] T004 ~~Vérifier le prototype avec clavier, Narrateur, arbre accessible, thèmes et échelles 100 à 200 %, puis enregistrer les premiers coûts CPU et mémoire dans `specs/001-app-power-profiles/evidence/prototype-results.md`. Couvre FR-019, SC-004, SC-005, SC-007.~~ → remplacée par T048.
- [x] T005 Créer `examples/demo_target.rs` et vérifier depuis `examples/windows_probe.rs` son chemin, ses instances multiples, un homonyme ailleurs et un lanceur témoin restant ouvert. Enregistrer les preuves dans `specs/001-app-power-profiles/evidence/fixture-feasibility.md`. Ne pas lancer Battlefield 6. Couvre FR-004, FR-023, SC-006.
- [x] T006 ~~Conclure les essais dans `specs/001-app-power-profiles/research.md` et ajuster `specs/001-app-power-profiles/plan.md` avant la suite. Comparer egui ou Win32 si Slint échoue. La compatibilité Battlefield reste non annoncée, sans bloquer la validation générique demandée. Couvre FR-026, SC-004, SC-005, SC-006.~~ → remplacée par T049.

**Checkpoint**: les choix Windows sont prouvés. Le choix d'interface est repris en Phase 7.
Les résultats inconnus restent marqués.

## Phase 2: Foundational

**Purpose**: établir les invariants et les adaptateurs communs.

- [x] T007 Définir les identités, états, observations et événements de `data-model.md` dans `src/domain.rs`, y compris `automation_enabled` distinct de `paused`, avec les contraintes de `data-model.md` sur `RuleId`, `AppRule.ExecutablePath` (un chemin, une seule règle), `ConfigurationV1.schema_version`, `ConfigurationV1.return_plan` (obligatoire avant activation), `ProcessInstance` et `Cycle`. Couvre FR-002, FR-004, FR-005, FR-006, FR-024, FR-025.
- [x] T008 [P] Écrire les scénarios de fichier interrompu, invalide, version future et erreur de journal dans `tests/storage_failures.rs`. Couvre FR-011, FR-017, FR-026.
- [x] T009 Implémenter stockage versionné, remplacement durable, sauvegarde et journal récupérable dans `src/storage.rs`. Couvre FR-011, FR-017.
- [x] T010 [P] Implémenter le catalogue et les appels Win32 bornés dans `src/windows/mod.rs` et `src/windows/power.rs`, avec gestion des allocations et codes d'erreur. Couvre FR-001, FR-010, FR-013, FR-022.
- [x] T011 [P] Implémenter snapshots cohérents, filtrage de session, chemins Windows normalisés, instances et erreurs d'accès dans `src/windows/processes.rs`. Couvre FR-004, FR-005, FR-023.
- [x] T012 [P] Implémenter le contrôle unique global et l'ouverture de fenêtre de la même session dans `src/windows/session.rs`, avec refus sûr si le verrou est inaccessible. Couvre FR-016. Le verrou `Global\PowerPlanSync.Controller` refuse toute seconde instance, y compris quand il est inaccessible, et le signal `Local\PowerPlanSync.Open.<session>.<SID>` rouvre la fenêtre de la même session.
- [x] T013 Intégrer le démarrage, le mode `--demo`, le dossier isolé, l'exécutable témoin et les diagnostics limités à 5 Mio dans `src/main.rs`, `src/runtime_power.rs`, `src/diagnostics.rs` et `examples/demo_target.rs`. Couvre FR-020, FR-021, FR-026.

**Checkpoint**: le mode demo ne modifie pas Windows. Les défauts d'adaptateur sont injectables.

## Phase 3: User Story 1 - Automatiser une session de jeu (Priority: P1)

**Goal**: prouver un cycle logiciel, plan cible et retour explicite depuis une interface minimale.

**Independent Test**: deux instances de `demo_target`, un homonyme ailleurs, et un retour différent du plan initial.

- [x] T014 [US1] Écrire les scénarios de début, dernière fermeture, réapparition, PID réutilisé et cible déjà active dans `tests/engine_scenarios.rs`. Couvre FR-004, FR-005, FR-007, FR-008, SC-003.
- [x] T015 [US1] Implémenter le décideur pur et la grâce monotone de trois secondes dans `src/engine.rs`. Couvre FR-005, FR-007, FR-008, FR-024.
- [x] T016 [US1] Implémenter dans `src/runtime.rs` et `src/coordinator.rs` la boucle d'une seconde, l'acquisition journalisée, une seule transaction en vol, la relecture avant et après écriture et l'arrêt du timer quand inutile. Couvre FR-008, FR-010, FR-011, FR-025, SC-002, SC-004.
- [x] T017 [P] [US1] ~~Créer l'éditeur minimal de fichier et plan dans `ui/rule-editor.slint`, avec validation et annulation. Couvre FR-002, FR-003, FR-025.~~ → remplacée par T059.
- [x] T018 [US1] ~~Relier retour confirmé, activation explicite, état réel, fenêtre et notification dans `src/ui.rs`, `ui/main.slint` et `ui/tray.slint`. Couvre FR-002, FR-008, FR-018, FR-024, FR-025.~~ → remplacée par T054, T055, T056, T058 et T060.
- [x] T019 [US1] Vérifier le cycle sur Windows avec le témoin, le nom homonyme et plusieurs instances dans `scripts/verify-behaviors.ps1` et `scripts/verify-windows.ps1` (un test Cargo changerait le plan de toute machine qui lance `cargo test`), mesurer les délais depuis création et sortie réelles jusqu'au GUID confirmé, puis conserver les résultats dans `specs/001-app-power-profiles/evidence/us1.md`. Couvre FR-004, FR-005, FR-008, FR-026, SC-002, SC-003.

**Checkpoint**: démonstration du besoin principal. Cette étape seule n'est pas une version distribuable.

## Phase 4: User Story 2 - Garder la maîtrise de Windows (Priority: P1)

**Goal**: respecter les modifications externes et récupérer les interruptions sans boucle de bascule.

**Independent Test**: modifier le plan hors application en jeu, fermer le jeu puis relancer le suivi.

- [x] T020 [US2] Écrire les tests de révocation externe, Reprendre, pause persistante et coupures de chaque phase du journal dans `tests/recovery_scenarios.rs`. Couvre FR-009, FR-010, FR-011, FR-012, FR-026, SC-003.
- [x] T021 [US2] Implémenter récupération et notifications de plan dans `src/coordinator.rs` et `src/windows/power.rs`, y compris le journal préparé sans confirmation. Couvre FR-009, FR-010, FR-011.
- [x] T022 [US2] Implémenter Pause, Reprendre, fermeture de fenêtre et sortie avec retour protégé dans `src/coordinator.rs` et `src/ui.rs`. Couvre FR-009, FR-012. Le coordinateur reste valable ; la partie `src/ui.rs` est reprise par T063.
- [x] T023 [US2] Implémenter états bloqués, disparition de plan, observations incertaines dix secondes et reprise explicite dans `src/engine.rs` et `src/coordinator.rs`. Couvre FR-013, FR-023.
- [x] T024 [US2] Intégrer source secteur, batterie et reprise de veille dans `src/windows/power.rs` et `src/coordinator.rs`. Couvre FR-014, FR-015.
- [x] T025 [US2] Intégrer déconnexion, changement de session et arrêt de Windows dans `src/windows/session.rs` et `src/coordinator.rs`, en distinguant verrouillage d'écran et perte de session active. Couvre FR-015, FR-016.
- [x] T026 [US2] ~~Présenter erreurs, choix de sortie malgré échec et explication des limites de récupération dans `ui/main.slint`, `ui/tray.slint` et `ui/strings-fr.slint`. Couvre FR-009, FR-012, FR-013, FR-018.~~ → remplacée par T062.
- [ ] T027 [US2] Exécuter la matrice de récupération, batterie, veille, sessions et erreurs du guide, puis consigner chaque résultat dans `specs/001-app-power-profiles/evidence/us2.md`. Couvre FR-009, FR-010, FR-011, FR-012, FR-013, FR-014, FR-015, FR-016, FR-017, FR-023, FR-026, SC-003. État du 2026-10-31 dans `evidence/us2.md` : batterie, veille et changement de session restent à exécuter sur un portable ou devant le PC. Avancement du 2026-12-22 : reprise après un choix manuel, pause puis relance, retour changé, plan absent, journal non inscriptible, journal illisible et version future vérifiés sur le vrai Windows. Restent batterie, veille et changement de session.

**Checkpoint**: les erreurs restent visibles et les écritures respectent la révocation observée.

## Phase 5: User Story 4 - Configurer et consulter sans expertise (Priority: P1)

**Goal**: rendre le parcours principal utilisable sans souris ni vocabulaire d'administration.

**Independent Test**: parcourir toute la configuration et les actions globales au clavier puis au Narrateur.

- [x] T028 [US4] ~~Construire l'état vide, le premier parcours et les libellés français dans `ui/main.slint`, `ui/rule-editor.slint` et `ui/strings-fr.slint`. Couvre FR-002, FR-018, FR-025, SC-001.~~ → remplacée par T060.
- [x] T029 [US4] ~~Ajouter le sélecteur d'application ouverte avec chemin vérifiable dans `src/ui.rs` et `ui/rule-editor.slint`. Couvre FR-003, FR-004, FR-023.~~ → remplacée par T059.
- [x] T030 [US4] ~~Implémenter noms accessibles, rôles, états, focus, raccourcis et annonces de statut dans `ui/main.slint`, `ui/rule-editor.slint` et `ui/tray.slint`. Couvre FR-019, SC-005.~~ → remplacée par T067.
- [x] T031 [US4] ~~Adapter thèmes Windows, contraste, mise à l'échelle, texte agrandi et défilement dans `ui/main.slint` et `ui/rule-editor.slint`. Couvre FR-019, SC-005.~~ → remplacée par T068.
- [x] T032 [US4] ~~Finaliser le cycle créer, fermer et rouvrir la fenêtre depuis la notification dans `src/ui.rs` et `ui/tray.slint`, avec explication du premier masquage. Couvre FR-012, FR-018, SC-007.~~ → remplacée par T054 et T055.
- [x] T033 [US4] Ajouter le démarrage facultatif à la connexion et son retrait exact dans `src/windows/startup.rs`, `src/windows/mod.rs`, `src/ui.rs` et `ui/main.slint`. Couvre FR-020. Les fichiers `src/windows/` restent valables ; l'interrupteur est repris par T065.
- [x] T034 [US4] ~~Vérifier clavier, Narrateur, contrastes, DPI, texte agrandi et activation puis désactivation du démarrage, et enregistrer captures et arbre accessible dans `specs/001-app-power-profiles/evidence/accessibility/`. Couvre FR-019, FR-020, FR-026, SC-005.~~ → remplacée par T070.

**Checkpoint**: le parcours principal est accessible sur la machine cible, sans se limiter à une capture visuelle.

## Phase 6: User Story 3 - Gérer plusieurs logiciels (Priority: P2)

**Goal**: rendre la priorité et les modifications de règles prévisibles.

**Independent Test**: deux logiciels avec des plans différents, ordre inversé puis fin du premier.

- [x] T035 [US3] Ajouter les scénarios de priorité, réordonnancement, désactivation et suppression active dans `tests/engine_scenarios.rs`. Couvre FR-003, FR-006, FR-007, FR-024.
- [x] T036 [US3] Compléter l'arbitrage ordonné et le recalcul immédiat des actions explicites dans `src/engine.rs`. Couvre FR-003, FR-006, FR-007.
- [x] T037 [US3] ~~Ajouter activation, modification, suppression, Monter et Descendre dans `ui/main.slint` et `src/ui.rs`, sans exiger de glisser-déposer. Couvre FR-003, FR-006, FR-019.~~ → remplacée par T064.
- [x] T038 [US3] Vérifier les transitions entre gagnants sans plan intermédiaire et les logiciels déplacés, puis conserver les preuves dans `specs/001-app-power-profiles/evidence/us3.md`. Couvre FR-003, FR-004, FR-006, FR-007, SC-003. État du 2026-10-31 : transitions entre gagnants vérifiées. Livré le 2026-12-22 : le choix du nouveau fichier d'un logiciel déplacé (US3, scénario 4) est couvert par des tests ; l'essai dans la vraie fenêtre revient à T080.

**Checkpoint**: toutes les règles sont testables séparément et ensemble.

## Phase 7: Faisabilité GPUI

**Purpose**: prouver GPUI sur Windows avant l'interface définitive, comme la constitution l'exige.
Voir D12 à D16 dans `research.md`. Ces tâches remplacent T003, T004 et T006 pour l'interface.

- [x] T046 Épingler dans `Cargo.toml` et `Cargo.lock` `gpui` `=0.3.9` (paquet `gpui-pre`), `gpui_platform` `=0.3.9` (paquet `gpui-pre-platform`), `tray-icon` 0.26 sans fonctionnalités par défaut, `image` 0.25 sans fonctionnalités par défaut (`ico`, `png`), `futures` 0.3, `raw-window-handle` 0.6 (`tray-icon`, `futures` et `raw-window-handle` sous `cfg(windows)`) et la fonctionnalité `screenshots` (`gpui/test-support`, `gpui_platform/test-support`, `gpui_wgpu` `=0.3.9` sous Linux), sans retirer Slint. Ajouter `components = ["rustfmt", "clippy"]` à `rust-toolchain.toml`. Vérifier `cargo fmt --check` et `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings` avec Rust 1.98.1, puis consigner versions et résultats dans `specs/001-app-power-profiles/evidence/toolchain.md`. Couvre FR-026.
- [x] T047 Construire `examples/gpui_probe.rs` : fenêtre à barre de titre dessinée, ouverte par `cx.open_window` et détruite par `remove_window`, bouton, interrupteur, liste et statut avec `Role` et `aria_label`, icône `tray-icon` avec menu `muda`, `cx.set_reduce_motion` relié à `SPI_GETCLIENTAREAANIMATION`, une animation `with_spring`, et sélection d'un `.exe` par `cx.prompt_for_paths` puis par `src/windows/file_dialog.rs`. Consigner les API confirmées, les manques et les licences publiées dans `specs/001-app-power-profiles/evidence/gpui-probe.md`. Couvre FR-019, SC-007.
- [ ] T048 Vérifier la sonde sur Windows réel : clavier, Narrateur, arbre UI Automation, annonce d'un statut sans déplacer le focus, thèmes clair, sombre et contrastés, échelles 100 %, 150 % et 200 %, texte agrandi, changement d'écran et « Effets d'animation » désactivé. Mesurer mémoire privée, handles et CPU fenêtre ouverte, fenêtre fermée et après cent cycles de fenêtre. Ajouter une section GPUI à `specs/001-app-power-profiles/evidence/prototype-results.md` et les captures dans `specs/001-app-power-profiles/evidence/accessibility/gpui/`. Couvre FR-019, SC-004, SC-005, SC-007. Avancement du 2026-10-31 : clavier, Narrateur, arbre UI Automation, annonces, thèmes, échelles et mesures faits (D17). Restent le changement d'écran (un seul écran sur la machine), « Effets d'animation » désactivé et le texte agrandi, non pris en charge par GPUI (T068). SC-004 est dépassé fenêtre fermée. Avancement du 2026-12-22 : « Effets d'animation » désactivé et « Taille du texte » à 200 % vérifiés sur l'application (`evidence/prototype-results.md`, `evidence/installed-games.md`). Reste le changement d'écran, avec un second écran.
- [x] T049 Conclure les essais GPUI dans `specs/001-app-power-profiles/research.md` (D12 à D16) et ajuster `specs/001-app-power-profiles/plan.md` et ce fichier : risques levés, contournements retenus, ou proposition explicite d'amendement de la spec si SC-004 ou SC-005 échoue. Couvre FR-026, SC-004, SC-005. La proposition est écrite dans D17. Le responsable produit a retenu l'option 1 le 2026-10-31 : la fenêtre passe dans un processus séparé (D18, phase 13). T049 est close par cette décision ; les restes de T048 (changement d'écran, « Effets d'animation », texte agrandi) passent à T068 et T070.

**Checkpoint**: GPUI est prouvé sur Windows, ou la décision revient au responsable produit avec les mesures.

## Phase 8: Fondations GPUI

**Purpose**: poser la couche `src/interface/` sur le coordinateur existant, sans changer le moteur.
L'interface GPUI s'ouvre avec l'option de développement `--gpui` jusqu'à T071.

- [x] T050 Écrire d'abord `tests/presentation.rs`, puis déplacer `UiDisplayModel`, `UiAction` et leurs types de `src/ui.rs` vers `src/presentation.rs` sans type graphique. Aligner statuts, badges, compteur « 2 logiciels suivis sur 3 », source d'alimentation et retour réservé sur `contracts/user-interface.md`, et créer `src/interface/mod.rs` avec la table de libellés `src/interface/strings.rs`. Couvre FR-018, FR-024.
- [x] T051 [P] Créer `src/interface/theme.rs` avec les jetons Bientôt GPUI (WorkTime One clair et sombre, IBM Plex Sans et Mono dans `assets/fonts/`), les écarts listés dans `design/README.md` « Écarts avec le design system », les couleurs `tray-*` et le remplacement par les couleurs système en contraste élevé, lu par `src/windows/preferences.rs`. Ne pas modifier le design system. Couvre FR-019.
- [x] T052 [P] Porter `theme::motion` de Bientôt dans `src/interface/motion.rs` (PRESS 140 ms, TOOLTIP 150 ms, MENU 200 ms, DIALOG 250 ms, `ease_out`, `ease_in_out`, `slide_in`, `slide_over`, `Entrance`, `OPAQUE_AT`, `POWERPLANSYNC_MOTION_SLOWDOWN` en debug). Lire « Effets d'animation » par `SPI_GETCLIENTAREAANIMATION` dans `src/windows/preferences.rs` et le relire à chaque `WM_SETTINGCHANGE` reçu par `src/windows/notifications.rs`. Une lecture échouée garde le mouvement. Couvre FR-019.
- [x] T053 Créer `src/interface/widgets.rs` et `src/interface/text_input.rs` : boutons principal, Tinted et désactivé, interrupteur, badge, liste déroulante de plans, message intégré, touches et anneau de focus de 2 px, chacun avec rôle, nom et état accessibles. Couvre FR-019. Le champ texte vient de Bientôt ; les pictogrammes Lucide sont dans `assets/icons/`. Le glissement de la pastille du Switch, d'abord renvoyé à T064 puis écarté par T069, est rétabli le 2026-11-01 au pointeur seulement (voir T069).
- [x] T054 Compléter `src/interface/mod.rs` et créer `src/interface/window.rs` : fenêtre créée à la demande et détruite à sa fermeture, barre de titre avec **Commandes**, barre latérale (**Logiciels**, **Réglages**, **Aide et limites**, **Quitter**), barre d'état, réduction aux icônes en fenêtre étroite et défilement. Couvre FR-012, FR-018, FR-019, SC-007. Les pages se branchent par `MainWindow::set_page_view` ; **Commandes** et **Quitter** sont émis en `ShellEvent` pour T056 et T067.
- [x] T055 [P] Créer `src/interface/tray.rs` avec `tray-icon` et `muda` : icônes selon l'état, dessinées à la taille des petites icônes de Windows plutôt que lues dans `assets/tray/`, infobulle avec plan et raison, menu (état, **Ouvrir PowerPlanSync**, **Mettre en pause** ou **Reprendre**, **Quitter PowerPlanSync**), clic qui ouvre la fenêtre et notification unique « PowerPlanSync reste ouvert » au premier masquage. Couvre FR-012, FR-018.
- [x] T056 Brancher l'application GPUI dans `src/runtime.rs`, `src/main.rs` et `src/app_args.rs` derrière `--gpui` : thread principal GPUI, coordinateur sur son thread, `ViewState` reçu par canal, commandes typées vers `Controller`, contrôle unique et ouverture dans la même session par `src/windows/session.rs`, vue « Contrôle indisponible » quand une autre session détient le contrôle (FR-016), options `--demo`, `--data-dir` et `--start-minimized` inchangées. Couvre FR-012, FR-016, FR-018. L'interface reçoit des `UiCommand` par canal et renvoie des `UiAction` ; les pages se branchent dans `src/interface/app.rs`. Restent pour leurs tâches : en-tête de la page et maquette `ecrans/Unavailable.png` de l'état « Contrôle indisponible » (T058), sélecteur sur thread STA (T059), messages propres aux autres erreurs sans contrôle et annonce d'un nouvel échec de **Réessayer** (T062), échec de sortie et **Réessayer** sans coordinateur (T063), palette (T067), refus d'accès venu d'une instance élevée de la même session, aujourd'hui lu comme une autre session (T070).
- [x] T057 [P] Ajouter `src/bin/screenshots.rs` (fonctionnalité `screenshots`), qui rend les états de démonstration hors écran sous Linux avec `gpui_wgpu`, en compilant les modules Windows sous `cfg(windows)`. Comparer aux captures de `design/ecrans/` dans `specs/001-app-power-profiles/evidence/gpui-screenshots/`. Si l'isolement coûte trop, consigner l'abandon dans `research.md` D16. Couvre FR-019. Le crate se compile sous Linux depuis que `windows` est une dépendance propre à Windows ; les tests portables y tournent (`cargo test --lib`). Captures et comparaison dans `evidence/gpui-screenshots/README.md`.

**Checkpoint**: `--gpui` ouvre la fenêtre vide du thème, l'icône et son menu fonctionnent, `--demo` n'écrit aucun plan.

## Phase 9: User Story 1 · interface GPUI (Priority: P1)

**Goal**: refaire en GPUI le premier parcours de la Phase 3.

**Independent Test**: avec `--demo --gpui`, suivre « Pour commencer », ajouter un logiciel, confirmer le retour, activer, simuler un lancement puis une fermeture.

- [x] T058 [US1] Construire la page **Logiciels** dans `src/interface/software_page.rs` : actions **Ajouter un logiciel** (Ctrl+N) et **Mettre en pause** ou **Reprendre**, **Plan actif dans Windows**, statut avec icône, mot-clé et phrase, ligne du plan de retour, liste **Logiciels associés** avec rang, nom, chemin abrégé au milieu avec le chemin complet en infobulle, plan, interrupteur **Suivre**, badge **Appliqué**, **Ouvert**, **Suspendu** ou **Refusé**, et la phrase sur le premier de la liste. Couvre FR-001, FR-006, FR-018, FR-024. La page remplace la vue provisoire de T056 et reçoit aussi « Contrôle indisponible » (maquette `ecrans/Unavailable.png`). **Mettre en pause** et **Reprendre** au clic, **Suivre**, **Monter** et **Descendre** envoient déjà leurs commandes ; Ctrl+N et Ctrl+Alt+P restent pour T059 et T063, **Ajouter**, **Modifier** et **Supprimer** pour T059 et T064.
- [x] T059 [P] [US1] Construire les dialogues **Ajouter un logiciel** et **Modifier** dans `src/interface/rule_dialog.rs` : **Parcourir…** ou **Application ouverte** avec filtre, fichier complet, **Nom affiché**, **Plan pendant l'exécution**, **Ajouter** ou **Enregistrer** (Entrée), **Annuler** (Échap), processus inaccessible désactivé avec « Fichier inaccessible · impossible à suivre », dialogue invalide qui explique le champ à corriger et conserve la saisie, message sur l'homonyme, plan disparu et « Fichier introuvable ». Couvre FR-002, FR-003, FR-004, FR-023. Le sélecteur de fichier s'ouvre sur son propre thread STA, un seul à la fois, sans fenêtre propriétaire ; la liste **Application ouverte** montre les processus inaccessibles désactivés après ceux qu'on peut choisir. Ctrl+N ouvre sans animation. Tab reste dans le dialogue et sa fermeture rend le focus à ce qui l'avait ouvert. Un plan disparu s'affiche « Plan indisponible », son ancien nom étant inconnu. Le fichier introuvable se constate à l'ouverture de **Modifier**.
- [x] T060 [P] [US1] Construire « Pour commencer » dans `src/interface/first_launch.rs` : trois étapes, bouton **Confirmer** du plan de retour, aucun plan présélectionné si le plan normal manque, **Activer l'automatisation** indisponible avant les étapes 1 et 2, aucun changement Windows avant l'étape 3. Couvre FR-002, FR-025.

**Checkpoint**: le parcours US1 fonctionne en `--gpui` comme en Slint.

## Phase 10: User Story 2 · interface GPUI (Priority: P1)

**Goal**: rendre visibles en GPUI les protections de la Phase 4.

**Independent Test**: avec `--demo --gpui`, provoquer chaque état signalé et vérifier ses actions.

- [x] T061 [US2] Écrire d'abord dans `tests/storage_failures.rs` la relecture des réglages (fichier encore illisible, fichier réparé, aucun plan changé), puis ajouter cette commande dans `src/domain.rs` et `src/coordinator.rs`. Couvre FR-017, FR-026.
- [x] T062 [US2] Afficher dans `src/interface/messages.rs` les messages intégrés du contrat, sans dialogue bloquant ni animation : plan modifié dans Windows (**Reprendre l'automatisation**), refus de Windows (**Réessayer**, **Ouvrir les options d'alimentation**), retour échoué en quittant (**Réessayer**, **Ouvrir les options d'alimentation**, **Quitter quand même**), batterie (« Automatisation en attente · sur batterie, aucun plan ne sera changé ») et réglages illisibles (**Ouvrir le dossier des données**, **Relire les réglages**, **Ouvrir le guide**). Couvre FR-009, FR-012, FR-013, FR-014, FR-017. **Ouvrir le guide** vise la section « Réglages illisibles » de `docs/guide-utilisateur.md`, écrite avec T072.
- [x] T063 [US2] Relier **Mettre en pause** ou **Reprendre** (Ctrl+Alt+P, **Reprendre** en premier en pause), **Quitter** de la barre latérale et de l'icône avec retour protégé, et la fermeture de fenêtre qui garde le suivi, dans `src/interface/software_page.rs`, `src/interface/window.rs` et `src/interface/tray.rs`. Couvre FR-009, FR-012, FR-025. Après un plan choisi dans Windows, la page et Ctrl+Alt+P gardent **Mettre en pause** (le message offre **Reprendre l'automatisation**) ; le menu de l'icône, sans ce message, propose **Reprendre**.

**Checkpoint**: chaque état de la page « États signalés » du contrat a sa capture GPUI.

## Phase 11: User Story 3 · interface GPUI (Priority: P2)

**Goal**: refaire en GPUI l'édition de la liste de la Phase 6.

**Independent Test**: avec `--demo --gpui`, réordonner deux logiciels, retirer puis annuler le retrait.

- [x] T064 [US3] Ajouter dans `src/interface/software_page.rs` **Suivre**, **Monter**, **Descendre**, **Modifier** et **Supprimer** sans confirmation, le message de retrait avec **Annuler** (Ctrl+Z) qui réenregistre la configuration précédente à la même position, le texte changé au second retrait, l'annonce « Blender déplacé en position 1 sur 3. », suivie de « Plan actif dans Windows : … » seulement si le plan actif change, et le focus passé au bouton opposé quand le bouton utilisé devient indisponible. Couvre FR-003, FR-006, FR-007, FR-019. Le message ne suit que les retraits faits fenêtre ouverte : rouvrir la fenêtre, **×** ou tout autre réglage enregistré rendent le retrait définitif. Étroit, **Annuler** passe sous le texte. Le glissement du message et l'échange de lignes restent pour T069.

## Phase 12: User Story 4 · interface GPUI (Priority: P1)

**Goal**: finir le parcours accessible en GPUI et le prouver sur Windows réel.

**Independent Test**: tout le parcours au clavier, puis au Narrateur, en thèmes contrastés et à 200 %.

- [x] T065 [US4] Construire **Réglages** dans `src/interface/settings_page.rs` (**Plan de retour**, **Changer de plan sur batterie**, **Démarrer avec Windows**, **Ouvrir le dossier**, message du retour réservé au cycle en cours) et **Aide et limites** dans `src/interface/help_page.rs`, avec **Voir les licences** et **Ouvrir le guide**. Couvre FR-002, FR-014, FR-020, FR-024. **Voir les licences** montre dans l'Explorateur `THIRD_PARTY_NOTICES.md` livré à côté de l'exécutable, ou ouvre sa version en ligne s'il manque ; **Ouvrir le guide** ouvre le guide en ligne à son début. Les deux restent des `UiAction` exécutées par le processus de suivi (D18).
- [x] T066 [US4] Construire la palette de commandes dans `src/interface/palette.rs` (Ctrl+Maj+P, bouton **Commandes**, entrées « Domaine : verbe ») sur le modèle de la palette de Bientôt. Couvre FR-019. La palette vit dans `MainWindow` ; ses entrées et les raccourcis Ctrl+, F1 et Ctrl+Q de la maquette passent par les mêmes `ShellEvent` que les boutons. Tests de vues `TestAppContext` dans `src/interface/palette/tests.rs`. Reste pour T070 : l'écoute au Narrateur sur Windows réel de l'entrée choisie, annoncée par une région active.
- [x] T067 [US4] Compléter dans `src/interface/` noms, rôles, états, descriptions, ordre de tabulation, raccourcis Ctrl+N, Ctrl+Z, Ctrl+Alt+P, Ctrl+Maj+P, Entrée et Échap, retour du focus au bouton d'ouverture d'un dialogue, annonce d'une ligne « 1. Battlefield 6, plan Haute performance, appliqué » et annonce d'un statut sans déplacer le focus, avec des tests de vues `HeadlessAppContext`. Couvre FR-019, SC-005. Avancement du 2026-10-31, vérifié sur Windows réel : le focus ne se perd plus quand son bouton disparaît (repli sur la fenêtre, **Activer l'automatisation** après **Confirmer**, **Annuler** après **Supprimer**), et le statut et les messages sont des régions actives que le Narrateur lit sans déplacer le focus. Le bandeau **Démonstration** de `ecrans/Demo.png`, absent de T058, est ajouté. Fait le 2026-11-01 : chaque ligne de **Logiciels associés** est atteinte par Tab avant ses contrôles et s'annonce avec son nom, le chemin en description et sa position ; ↑, ↓, Origine et Fin passent d'une ligne à l'autre. Les positions suivent AccessKit (D17) : comptées à partir de 0, la taille sur le conteneur, ce que la palette, la liste déroulante, **Application ouverte**, « Pour commencer » et la barre latérale font désormais ; dans **Application ouverte**, l'application choisie est le descendant actif de la liste qui garde le focus. Fermée, une liste déroulante laisse Entrée et Échap au dialogue. Les textes sans rôle (plan actif, plan de retour, barre d'état, descriptions des réglages, textes de l'aide, fichier choisi du dialogue) portent un identifiant, sans lequel GPUI les laisse hors de l'arbre accessible. Les entrées de la barre latérale annoncent Ctrl+, F1 et Ctrl+Q, et la barre de titre porte le badge « Démo », lu « Démonstration ». Tests de vues `TestAppContext` dans `src/interface/software_page/keyboard_tests.rs`, `src/interface/keyboard_tests.rs` et `src/interface/app.rs` : ordre de Tab, flèches, focus après un déplacement et un retrait, Entrée et Échap sur la liste des plans, retour du focus au bouton d'ouverture d'un dialogue, Ctrl+N, Ctrl+Alt+P et Ctrl+Z. Les fenêtres de test de GPUI ne produisent pas d'arbre AccessKit : rôles, noms, descriptions et positions s'écoutent au Narrateur en T070. Captures `demo*` et `keyboard-row*`.
- [x] T068 [US4] Adapter dans `src/interface/theme.rs` et `src/interface/window.rs` les thèmes Windows, le contraste avec couleurs système, l'échelle de 100 à 200 %, le texte agrandi et la fenêtre étroite. Couvre FR-019, SC-005. Fait le 2026-11-01 : le processus de fenêtre lit `text_scale_percent` au démarrage et à chaque `UiCommand::PreferencesChanged`, et la fenêtre en tire la taille du rem. Les styles de texte, les contrôles qui portent du texte, la barre latérale et le seuil de la fenêtre étroite sont en rems ; les icônes, les marges et les interrupteurs gardent leurs pixels. Les lignes de **Logiciels** passent sur plusieurs niveaux sous 840 px × la taille du texte, et les capuchons des raccourcis disparaissent sous 400 px × la taille du texte. Captures `text-*` et `contrast-*` dans `evidence/gpui-screenshots/`. Restent pour T070 : vérifier sur Windows réel que changer la taille du texte réémet bien `WM_SETTINGCHANGE` jusqu'à la fenêtre ouverte, et les parcours clavier et Narrateur avec texte agrandi.
- [ ] T069 [US4] Animer seulement les transitions du contrat (quatre à l'origine, la cinquième vient de T089) dans `src/interface/software_page.rs`, `src/interface/rule_dialog.rs` et `src/interface/first_launch.rs`, jamais au clavier, avec l'état final direct quand `reduce_motion` est actif, vérifié par un test de vue avec `set_reduce_motion` et `advance_clock`. Les juger dans l'application avec `POWERPLANSYNC_MOTION_SLOWDOWN=4`. Couvre FR-019. Avancement du 2026-11-01 : les quatre transitions sont en place et `src/interface/animation_tests.rs` vérifie chacune après la souris, après une touche et en mouvement réduit. Le message de retrait glisse, les lignes s'échangent, le dialogue **Ajouter un logiciel** entre au clic et la pastille rebondit. La liste déroulante ne glisse plus (écart dans `design/README.md`). Second avancement du 2026-11-01 : le contrat ajoute un retour de contrôle, le glissement de la pastille du Switch au pointeur, dans `src/interface/widgets.rs`. Il ne joue ni au clavier ni en mouvement réduit, et un second clic renvoie la pastille depuis sa position du moment ; `animation_tests.rs` le vérifie. Les captures `motion-*` de `evidence/gpui-screenshots/` montrent la première image et la mi-course. Reste le jugement au ressenti dans l'application réelle avec `POWERPLANSYNC_MOTION_SLOWDOWN=4`, qui revient à une personne.
- [ ] T070 [US4] Vérifier sur Windows réel clavier, Narrateur, contrastes, échelles 100 %, 150 % et 200 %, texte agrandi, « Effets d'animation » désactivé, réouverture depuis l'icône, refus « Contrôle indisponible » depuis une autre session et démarrage activé puis désactivé. Enregistrer captures et arbre UI Automation dans `specs/001-app-power-profiles/evidence/accessibility/gpui/`. Couvre FR-019, FR-020, FR-026, SC-005. Avancement du 2026-12-22 : clavier, Narrateur, contraste élevé, trois échelles, texte à 200 %, « Effets d'animation » désactivé, réouverture depuis l'icône et démarrage activé puis désactivé vérifiés (`evidence/installed-games.md` et `evidence/prototype-results.md`). Reste le refus depuis une autre session.

**Checkpoint**: le parcours GPUI est accessible sur la machine cible, sans se limiter à une capture.

## Phase 13: Fenêtre dans un processus séparé

**Purpose**: tenir SC-004 et SC-007 sans amendement (D17, option 1 retenue le 2026-10-31). Le processus de suivi garde le coordinateur, le contrôle unique, la fenêtre cachée des notifications et l'icône, sans initialiser GPUI. La fenêtre vit dans `power-plan-sync.exe --window`, qui s'arrête à sa fermeture. Conception dans D18 de `research.md`. Pendant cette phase, `--gpui` reste l'option de développement de l'interface GPUI ; à partir de T077, il lance le processus de suivi sans GPUI.

**Independent Test**: avec `--gpui --demo`, ouvrir et fermer la fenêtre depuis l'icône et par un second lancement : le processus de fenêtre apparaît puis disparaît. En vrai mode, avec un dossier neuf et 20 règles sur des exécutables absents, le processus de suivi reste sous 40 Mio fenêtre fermée.

- [x] T073 Mesurer un prototype du processus de suivi sans GPUI (coordinateur, fenêtre cachée des notifications, icône `tray-icon` sur une boucle de messages Win32), fenêtre fermée, avec 20 règles et environ 200 processus, par `scripts/measure-prototype.ps1`. Au-delà de 40 Mio, arrêter la phase et consigner. Résultat et correctif du prototype dans `specs/001-app-power-profiles/evidence/prototype-results.md`, section « Processus de suivi sans GPUI », et `specs/001-app-power-profiles/evidence/performance/tracker-20261031/`. Couvre SC-004. Fait le 2026-10-31 : 3,6 Mio, 0,029 % de CPU sur 60 s.
- [x] T074 Écrire d'abord les tests du protocole, puis `src/window_protocol.rs` : trame de longueur et JSON `{"version", "message"}`, `UiCommand` et `UiAction` sérialisables dans `src/presentation.rs`, refus d'une autre version, d'un message ou d'un champ inconnu, d'un champ manquant même facultatif, d'une trame tronquée ou de plus de 1 Mio. Couvre FR-026. Tests dans `src/window_protocol.rs`, constatés en échec sur les champs inconnus avant le contrôle du message relu.
- [x] T075 [P] Écrire d'abord les tests, puis créer dans `src/windows/window_channel.rs` les deux canaux nommés d'un processus de fenêtre : nom avec session, PID et compteur, une seule instance, `FILE_FLAG_FIRST_PIPE_INSTANCE`, `PIPE_REJECT_REMOTE_CLIENTS`, DACL du seul compte courant, extrémité cliente ouverte par le processus de suivi et transmise comme entrée et sortie standard. Extrémités non héritables. Tester qu'un second client par le nom est refusé, qu'un nom déjà pris n'est pas réutilisé, que la DACL n'accorde l'accès qu'au compte courant et que la fermeture de l'extrémité de la fenêtre termine la lecture du suivi. Couvre FR-016, FR-026. Six tests Windows dans `src/windows/window_channel.rs`, dont un client intrus connecté le premier, qui fait abandonner le canal ; sans `FILE_FLAG_FIRST_PIPE_INSTANCE`, celui du nom déjà pris échoue.
- [x] T076 Créer le processus de fenêtre `power-plan-sync.exe --window` dans `src/window_process.rs`, `src/app_args.rs` et `src/main.rs`, et le mode sans icône de `src/interface/app.rs` : extrémités reprises en propriété privée et handles standard remplacés par `NUL` au démarrage, commandes lues sur le canal d'entrée, actions écrites sur le canal de sortie, arrêt à la fermeture de la fenêtre, à la fin du canal de commandes et à une trame refusée. Sans canal, l'option s'arrête sans rien afficher. Vérifier par un essai qui lance le processus, attend `WindowOpened`, puis la fin du processus après `Quit`. Couvre FR-012, SC-007. Quatre essais dans `tests/window_process.rs`, avec une vraie fenêtre GPUI : sans canal (code 2), trame refusée (code 3), `WindowOpened` puis `Quit` (code 0), perte du canal de commandes (code 4). `src/interface/app.rs` reçoit `Host::WindowProcess` ; `--gpui` reste dans un seul processus jusqu'à T077.
- [x] T077 Faire de `src/tracker.rs` le processus de suivi de `--gpui` : boucle de messages Win32 du thread principal, icône `src/interface/tray.rs` sans GPUI, lancement du processus de fenêtre avec le dernier modèle, transmission des `UiCommand` et retour des `UiAction` au coordinateur de `src/runtime.rs`. Retirer de `src/runtime.rs` et `src/interface/app.rs` l'interface GPUI dans le même processus. Fermer les copies des extrémités clientes après le lancement. Mesurer fenêtre fermée (vrai mode, 20 règles) et ouverte (somme des deux processus) ; au-delà de 40 Mio ou de 100 Mio, arrêter la phase et revenir au responsable produit. Couvre FR-012, SC-004. Mesuré le 2026-10-31 (section « Deux processus » de `evidence/prototype-results.md`) : 3,2 Mio fenêtre fermée en vrai mode avec 20 règles, 95,1 Mio fenêtre ouverte en somme (`--demo`, 60 s), six réouvertures par un second lancement sans dérive ni processus de fenêtre restant. `scripts/measure-window-states.ps1` et `scripts/measure-window-reopen.ps1` suivent déjà le processus de fenêtre enfant.
- [x] T078 Rouvrir la fenêtre depuis l'icône, **Ouvrir PowerPlanSync**, une nouvelle erreur et un second lancement (FR-016) : un seul processus de fenêtre, `UiCommand::Open` s'il existe, demande reçue pendant une fermeture qui relance après la fin du canal, `AllowSetForegroundWindow` du processus de suivi (PID de l'enfant) et du second lancement (`ASFW_ANY`), notification « PowerPlanSync reste ouvert » au premier masquage seulement, et vue « Contrôle indisponible » ouverte par une instance sans contrôle. Couvre FR-012, FR-016. Vérifié le 2026-10-31 sur le binaire release, section « Réouverture » de `evidence/prototype-results.md` : second lancement avec la fenêtre recouverte par le Bloc-notes, puis fermée ; demande signalée de 0 à 30 ms après la fermeture, rouverte 6 fois sur 6 ; verrou global tenu par un autre processus. Clic sur l'icône et **Ouvrir PowerPlanSync** vérifiés aussi. Complété le 2026-11-01 (section « Réouverture sur erreur, notification et dialogues à travers les deux processus ») : fenêtre fermée, un enregistrement en échec (réglages rendus illisibles, puis **Mettre en pause** dans le menu de l'icône) lance un processus de fenêtre avec le message, trois fois sur trois. La bulle « PowerPlanSync reste ouvert » paraît au premier masquage et pas aux deux suivants (captures d'écran). Le premier plan de la fenêtre rouverte sur erreur n'est pas établi sans saisie réelle.
- [x] T079 Écrire d'abord les tests, puis gérer un processus de fenêtre perdu ou sans réponse dans `src/tracker.rs` : fin du canal et code de sortie, trame refusée, `WindowOpened` absent après 15 s au lancement ou 5 s après `Open`, dernier `Update` seul gardé en attente et 64 autres commandes au plus, `TerminateProcess`, une seule relance pour une demande `Open`, aucune relance d'elle-même, ligne du journal de diagnostic et notification de l'icône à la perte sauf lors d'un remplacement, fin de canal d'une instance déjà arrêtée ou remplacée ignorée, chaque ligne de la table d'états de `contracts/runtime.md` couverte par un test, arrêt de la fenêtre 2 s après `Quit` et arrêt du processus de fenêtre qui perd son canal. Couvre FR-012, FR-026. Tests dans `src/window_life.rs` (une ligne par ligne de la table, file des commandes), constatés en échec avant le code. Vérifié sur Windows réel (section « Fenêtre perdue ou sans réponse ») : fenêtre tuée, fenêtre suspendue qui ne répond plus à `Open`, processus de suivi tué, fin de canal d'une instance remplacée sans effet sur la suivante, **Quitter** avec une fenêtre suspendue arrêtée après 2 s. Le délai de lancement, la trame refusée venant de la fenêtre et la file pleine ne sont couverts que par les tests.
- [x] T080 Vérifier à travers les deux processus les dialogues **Ajouter un logiciel** et **Modifier**, **Parcourir…** (sélecteur de `src/windows/file_dialog.rs` au premier plan, autorisé par le processus de fenêtre), **Application ouverte**, les messages intégrés, **Quitter** et la démonstration `--demo` avec son bandeau. Les scripts `scripts/measure-window-states.ps1` et `scripts/measure-window-reopen.ps1`, script de référence de SC-007, suivent les deux processus depuis T077. Couvre FR-002, FR-012, FR-023. Avancement du 2026-10-31 (section « Dialogues, sélecteur de fichier et démonstration ») : **Parcourir…**, **Application ouverte**, **Ajouter** et le bandeau de démonstration vérifiés à travers les deux processus ; le processus de fenêtre cède le premier plan au processus de suivi avant chaque action. Restent **Modifier** et les messages intégrés autres que la démonstration. Avancement du 2026-11-01 (même section que T078) : **Modifier** (dialogue rempli, **Enregistrer**, **Annuler**) et les messages « Plan modifié dans Windows » (vrai mode, **Reprendre l'automatisation**), erreur bloquante (**Réessayer**), action refusée, réglages illisibles (**Relire les réglages**) et contrôle indisponible (**Réessayer**) vérifiés à travers les deux processus. Restent : un échec d'enregistrement depuis le dialogue, qui n'y est pas signalé (#51) ; les messages de refus de Windows, de retour échoué en quittant, d'arrêt du coordinateur et sur batterie, non provoqués sur cette machine ; **Ouvrir le dossier des données**, **Ouvrir le guide** et **Ouvrir les options d'alimentation**, non exécutés ; **Quitter** resté sans effet une fois (#52) ; choisir dans **Modifier** le nouveau fichier d'un logiciel déplacé, avec le sélecteur de Windows (US3, scénario 4). Avancement du 2026-12-22 : **Ouvrir le dossier des données**, **Ouvrir le guide**, le nouveau fichier d'un logiciel déplacé et le retour échoué en quittant vérifiés (`evidence/prototype-results.md`, `evidence/us2.md`, `evidence/us3.md`) ; #51 et #52 sont corrigés. Restent **Ouvrir les options d'alimentation**, le message sur batterie, et le refus de Windows et l'arrêt du coordinateur, couverts par les tests seulement. Fait le 2026-12-23 : **Ouvrir les options d'alimentation** ouvre la liste des plans. Le message sur batterie passe à T027, faute de batterie sur ce PC.
- [x] T081 Vérifier sur Windows réel, en binaire release : mémoire privée fenêtre fermée (processus de suivi) et ouverte (somme), cent cycles de fenêtre par `scripts/measure-window-reopen.ps1` sans processus de fenêtre restant ni dérive du processus de suivi au-delà de 5 Mio et 10 handles, temps d'ouverture (informatif), parcours clavier et Narrateur. Au-delà d'un budget, arrêter et revenir au responsable produit. Ajouter les résultats à `specs/001-app-power-profiles/evidence/prototype-results.md` et `specs/001-app-power-profiles/evidence/performance/`. Couvre FR-019, SC-004, SC-005, SC-007. Fait le 2026-10-31 (section « Vérification Windows du processus séparé ») : 3,6 Mio fenêtre fermée en vrai mode avec 20 règles, 95,1 Mio fenêtre ouverte en somme, cent cycles à 3,0 → 3,0 Mio et 203 → 200 handles sans processus de fenêtre restant, ouverture en 227 ms (médiane), Tab et Narrateur dans le processus de fenêtre. La campagne de 30 minutes reste à T039 et le parcours complet d'accessibilité à T070.

**Checkpoint**: fenêtre fermée, aucun code GPUI ne s'exécute ; SC-004 et SC-007 sont mesurés sur le binaire release.

## Phase 14: Retrait de Slint et documentation

**Purpose**: faire de GPUI l'unique interface, puis préparer la documentation livrée.

- [x] T071 Rendre GPUI, avec son processus de fenêtre (phase 13), l'interface par défaut et retirer Slint : supprimer `ui/`, `src/ui.rs`, `build.rs`, `slint` et `slint-build` de `Cargo.toml`, l'option `--gpui`, `examples/ui_probe.rs` et `examples/ui_candidate.rs`. Porter `examples/window_lifecycle.rs` vers le processus de fenêtre `--window` pour `scripts/verify-window-lifecycle.ps1`, ou le retirer si `scripts/measure-window-reopen.ps1` (T080) le remplace, retirer toute mention de Slint de `THIRD_PARTY_NOTICES.md` (section Slint et paragraphe des ressources intégrées) et de `docs/guide-utilisateur.md` (mention de **À propos**), régénérer `notices/THIRD_PARTY_LICENSES.txt`, mettre à jour la section prototype de `README.md` et retirer la boucle d'événements et l'icône de notification Slint de `src/runtime.rs`, mettre à jour les mentions Slint de `.agents/skills/verify/SKILL.md` et les fiches `.agents/skills/verify/features/*.md` avec les libellés de `contracts/user-interface.md`. Couvre FR-019, SC-007. Le responsable produit a décidé le 2026-11-01 de retirer Slint dès maintenant, avant T070 : rien ne justifiait de le garder. Fait le 2026-11-01 : `--gpui` est refusé comme toute option inconnue, après mise à jour des scripts qui le passaient ; aucune entrée de démarrage ne le porte, `src/windows/startup.rs` n'écrit que `--start-minimized`. `examples/window_lifecycle.rs` est retiré, car `scripts/measure-window-reopen.ps1` mesure les cent cycles du vrai processus de fenêtre (T081) ; `scripts/verify-window-lifecycle.ps1` reste le pilote de `gpui_probe --lifecycle`. Le champ `show_first_hide_explanation`, lu par Slint seul, disparaît du modèle d'affichage. `scripts/generate-third-party-notices.ps1` régénère l'inventaire de `THIRD_PARTY_NOTICES.md` et `notices/THIRD_PARTY_LICENSES.txt` ; l'inventaire couvre désormais le graphe GPUI (280 paquets), absent depuis T046.
- [x] T072 À la livraison de l'interface GPUI, avec T044, remplacer `docs/guide-utilisateur.md` par le texte de `specs/001-app-power-profiles/design/guide-gpui.md` : retirer l'encadré de brouillon, reprendre les chemins des notices du paquet et le numéro de version dans le titre, puis laisser dans `design/guide-gpui.md` un renvoi vers `docs/guide-utilisateur.md`. Couvre FR-018, FR-020. Fait le 2026-11-01, sans attendre T044 : depuis T071, le guide de `docs/` décrivait l'interface Slint retirée, et **Ouvrir le guide** visait une section « Réglages illisibles » qu'il n'avait pas. Les liens vers les notices suivent le paquet, où le guide devient `README.md`. Le numéro de version a quitté le titre le 2026-12-24 : `manifest.json` le porte, et rien ne le tenait à jour dans le guide.

**Checkpoint**: aucun fichier ni dépendance Slint ne reste, et les contrôles Cargo passent.

## Phase 15: Polish & Cross-Cutting Concerns

**Purpose**: produire les preuves qui autorisent une première livraison, sur le binaire GPUI
issu de T071.

- [x] T039 [P] Créer `scripts/measure-overhead.ps1`, exécuter le protocole CPU, mémoire et cent cycles de fenêtre, avec 20 règles de 16 `alternatives` chacune et `demo_target` ouvert, puis conserver données brutes et traces dans `specs/001-app-power-profiles/evidence/performance/`. Couvre FR-026, SC-004, SC-007. Avancement du 2026-12-22 : logiciel suivi ouvert et pause mesurés 30 minutes chacun (`evidence/performance/campagne-20261222/`). Restent la notification seule, la fenêtre ouverte et les cent cycles de fenêtre. Fait le 2026-12-23 : tous les états mesurés 30 minutes sur la version finale, budgets tenus (`evidence/performance/campagne-20261223/`). Trace ETW non exécutée : fenêtre fermée, le processus qui dessine n'existe plus.
- [x] T040 Créer `scripts/verify-windows.ps1` avec sauvegarde et restauration finale du plan de test, mesurer 100 cycles depuis création et sortie réelles avec offsets variés entre observations, puis reprendre tous les cas du guide dans `specs/001-app-power-profiles/evidence/validation/`. Couvre FR-010, FR-026, SC-002, SC-003. Avancement du 2026-12-22 : cent cycles à lancements décalés, activation p95 1 030 ms (`evidence/windows-cycles/result.md`), et cas du guide repris dans `evidence/validation/README.md`. Restent les cent cycles avec les sorties décalées aussi, le plan cible déjà actif et le redémarrage court, avec les scripts corrigés. Fait le 2026-12-23 : cent cycles avec lancements et sorties décalés, retour p95 4 171 ms, plan cible déjà actif et redémarrage court réussis.
- [x] T041 Vérifier le cycle de l'exécutable témoin avec son lanceur restant ouvert, plusieurs instances et un arrêt forcé, puis enregistrer activation, maintien, retour et coût dans `specs/001-app-power-profiles/evidence/fixture-validation.md`. Aucun lancement de Battlefield 6. Couvre FR-004, FR-022, FR-026, SC-006. Fait le 2026-12-22 : `evidence/fixture-validation.md`.
- [ ] T042 Faire essayer le parcours initial à cinq personnes non spécialistes et consigner temps et réussite anonymisés dans `specs/001-app-power-profiles/evidence/usability.md`. Couvre FR-018, SC-001.
- [x] T043 Auditer droits demandés, réseau absent (y compris par les dépendances GPUI), données collectées et rotation des diagnostics dans `src/windows/`, `src/interface/`, `src/diagnostics.rs` et `specs/001-app-power-profiles/evidence/privacy.md`. Couvre FR-020, FR-021, FR-022. Audit du 2026-11-01 sans violation ; les chemins de construction du binaire sont à retirer avec T044.
- [x] T044 Préparer le binaire release portable, les notices requises et le guide d'installation et retrait dans `README.md` et `THIRD_PARTY_NOTICES.md`, en vérifiant les licences publiées de `gpui-pre`, `tray-icon` et des polices (IBM Plex, puis Barlow depuis T083), et en résolvant la licence de distribution avant publication. Couvre FR-020, FR-022. Avancement du 2026-11-01 : licence de distribution résolue, PowerPlanSync est distribué sous licence MIT (`LICENSE`, `license = "MIT"` dans `Cargo.toml`), et `scripts/package-portable.ps1` livre `LICENSE` à la racine du paquet et le liste dans `manifest.json`. Les licences publiées sont vérifiées et compatibles : `gpui-pre` sous Apache-2.0, `tray-icon` sous MIT OR Apache-2.0, IBM Plex sous OFL 1.1, Lucide sous ISC et MIT, et le reste du graphe Windows sous des licences permissives, sans copyleft (`THIRD_PARTY_NOTICES.md`). Avancement du 2026-11-02 : `scripts/build-release.ps1` retire les chemins de construction relevés par T043, et `scripts/package-portable.ps1` refuse un binaire qui en contient encore. Restent le binaire release publié, construit ainsi sur Windows, le guide d'installation et de retrait (le guide utilisateur de T072 couvre l'ouverture et le retrait), et les mentions de copyright de `seahash`, `taffy` et `pulp-wasm-simd-flag`, publiés sous MIT seule sans fichier de licence dans leur paquet Cargo. Avancement du 2026-11-02 : leurs textes MIT, copiés des dépôts amont dans `notices/upstream/`, sont ajoutés par le générateur à `notices/THIRD_PARTY_LICENSES.txt` ; le texte amont de `seahash` n'a pas de ligne de copyright. Avancement du 2026-11-03 : le guide d'installation et de retrait est dans `docs/guide-utilisateur.md` (« Ouvrir l'application », « Retirer PowerPlanSync »), livré comme `README.md` du paquet, et résumé dans le `README.md` du dépôt. Reste le binaire release publié, construit sur Windows avec `scripts/build-release.ps1`. Fait le 2026-12-23 : binaire construit et assemblé sur Windows, archive vérifiée, programme extrait essayé (`evidence/prototype-results.md`). La publication reste une décision séparée.
- [ ] T045 Exécuter les contrôles Cargo et le guide complet sur les Windows cibles, ou dans la CI Windows pour ce qu'elle couvre, mettre à jour `specs/001-app-power-profiles/checklists/release.md`, puis relancer `speckit-analyze` et `speckit-converge`. Couvre FR-026 et SC-001 à SC-007. Avancement du 2026-12-23 : contrôles Cargo, guide et dernières passes faits sur le PC de référence (`checklists/release.md`). Reste Windows 11 24H2, avec les essais humains et matériels de la même liste.

## Phase 16: Identité Aiguillage

**Purpose**: donner à PowerPlanSync sa propre identité et montrer la suite du cycle (D19). Référence : `design/README.md` et `design/aiguillage/`. Le moteur ne change pas.

**Independent Test**: en `--demo`, l'état en attente, l'activation, le retour, la pause et le premier lancement correspondent aux maquettes, au clavier, en thèmes clair, sombre et contrasté, à 100 % et 200 %.

- [x] T082 Sonder le tracé du schéma avec `canvas` et `paint_path` de GPUI 0.3.9 dans `examples/gpui_probe.rs` : diagonales à 45° et traits de 10 px à 100 %, 150 % et 200 %, thèmes clair, sombre et contrasté, coût d'une image. Si le rendu ou le coût ne convient pas, arrêter la phase et consigner dans `research.md` (D19). Couvre FR-018, FR-019, SC-004.
- [x] T083 [US4] Remplacer dans `src/interface/theme.rs` et `assets/fonts/` les jetons et IBM Plex par ceux d'Aiguillage, avec Barlow et Barlow Semi Condensed (OFL 1.1). Calculer la couleur d'un plan depuis son GUID et son initiale depuis son nom, avec leurs tests dans `src/presentation.rs` : quatre plans de Windows, copie, trois plans personnalisés, deux initiales identiques. Remplacer la licence dans `assets/fonts/OFL.txt`, sa copie `notices/OFL-IBM-Plex.txt` de `scripts/package-portable.ps1` et la mention d'IBM Plex dans `THIRD_PARTY_NOTICES.md`. Couvre FR-001, FR-019.
- [x] T084 [US4] Refaire la barre de titre à onglets, la barre d'état avec **Quitter**, la fenêtre étroite (seuil unique de 840 px × la taille du texte) et la taille de 960 × 660 px dans `src/interface/window.rs` ; retirer la barre latérale. Adapter les tests clavier. Couvre FR-019, SC-005.
- [x] T085 [US1] Écrire d'abord les tests, puis calculer les étapes du schéma et son nom accessible dans `src/presentation.rs`, pour chaque ligne du tableau « Schéma du trajet » du contrat. Prévoir plusieurs logiciels ouverts, un logiciel suivi mais fermé, un refus depuis chaque voie, les trois secondes de grâce et un plan de retour changé pendant le cycle (FR-024). Couvre FR-018, FR-024.
- [x] T086 [US1] Tracer le schéma dans `src/interface/route.rs`, à l'horizontale et à la verticale, et l'intégrer à `src/interface/software_page.rs` avec les pastilles, les stations de la liste, le badge **Appliqué** et la note de l'état suspendu. Retirer la ligne du plan de retour. Faire ouvrir deux logiciels à `--demo` pour montrer l'étape « Ensuite ». Couvre FR-018, FR-019.
- [x] T087 [US4] Refaire « Pour commencer » en trois stations et trois cartes dans `src/interface/first_launch.rs`, et reprendre l'identité dans `src/interface/rule_dialog.rs`, `messages.rs`, `settings_page.rs`, `help_page.rs` et `palette.rs`. Corriger `RETURN_PLAN_HINT` dans `src/interface/strings.rs` : le plan de retour s'applique même si un autre plan était actif avant l'ouverture du logiciel. Couvre FR-002, FR-018, FR-025.
- [x] T088 [US4] Redessiner les quatre états de l'icône de notification dans `src/interface/tray.rs` d'après `design/aiguillage/icones/`. Créer l'icône de l'application, absente aujourd'hui : un `.ico` de 16 à 256 px dans `assets/icons/`, intégré à l'exécutable par une ressource Windows, ce qui demande un script de construction. Vérifier les icônes à 16, 20, 24 et 32 px sur barre des tâches claire et sombre. Couvre FR-018, FR-019. Livré le 2026-12-22 : dessin commun dans `src/interface/icon.rs`, planche contrôlée aux quatre tailles sur fond clair et sombre ; l’icône de la fenêtre et du fichier est relevée sur Windows réel.
- [x] T089 [US4] Animer l'ouverture de la déviation dans `src/interface/route.rs` avec `motion::Entrance` (DIALOG, `ease_in_out`), aux seules conditions du contrat. Tests dans `src/interface/animation_tests.rs` : ouverture d'un logiciel, puis lancement, retour sur la page, reprise après pause, clavier, fenêtre étroite, mouvement réduit et changement d'état en cours de trajet, sans animation. Couvre FR-019.
- [x] T090 Régénérer les captures de `evidence/gpui-screenshots/`, mettre à jour `docs/guide-utilisateur.md`, `quickstart.md`, `design/README.md` (écarts constatés) et le skill `.agents/skills/verify/` (`SKILL.md` et `features/`), qui décrivent l'interface précédente. Mesurer la mémoire privée fenêtre fermée et ouverte sur Windows réel ; au-delà de 40 ou 100 Mio, arrêter et revenir au responsable produit. Couvre FR-026, SC-004, SC-005. Livré le 2026-12-22 : 2,7 Mio fenêtre fermée et 95,4 Mio ouverte, sur 60 s en démonstration.

**Checkpoint**: l'interface suit Aiguillage et reste dans les budgets de SC-004.

## Phase 17: Jeux installés

**Purpose**: ajouter des jeux sans chercher leur fichier (D20), sans rien suivre à l'insu de l'utilisateur.

**Independent Test**: avec des dossiers et un registre fictifs, les six lanceurs sont lus, les fichiers classés et deux jeux ajoutés en une fois. Lancer ensuite `demo_target` copié sous le nom d'un autre candidat affiche le message sans changer de plan.

- [x] T091 Écrire d'abord les tests, puis lire Steam et Epic Games dans `src/launchers/`, avec racines et registre en paramètre. Choisir entre un lecteur VDF local et `keyvalues-parser`. Couvrir la bibliothèque sur un second disque, le jeu non installé, le jeu avec une mise à jour en attente (`StateFlags` 6), l'outil Steam, le contenu additionnel, l'entrée d'Epic qui n'est pas un jeu, le fichier tronqué et le lanceur absent. Couvre FR-020, FR-027. Livré le 2026-12-22 avec un lecteur VDF local : Steam n'utilise que des textes et des blocs, une dépendance n'apporterait rien.
- [x] T092 [P] Même démarche pour GOG, EA app, Ubisoft Connect et Battle.net dans `src/launchers/`, puis réunir les catalogues : ordre des lanceurs, jeu déclaré par deux lanceurs, deux jeux d'un même lanceur dans un dossier, dossier absent, EA app et jeu EA installé par Steam écartés. Accès réel au registre dans `src/windows/`, en lecture seule. Couvre FR-020, FR-027. Livré le 2026-12-22 dans `src/launchers/` et `src/windows/launchers.rs` ; EA app et Battle.net restent à vérifier sur un PC qui les a (T100).
- [x] T093 Écrire d'abord les tests, puis chercher et classer les fichiers candidats dans `src/launchers/` : limites de profondeur et de nombre, jonctions non suivies, programmes écartés, ordre de D20, un seul, plusieurs ou aucun candidat, fichier déclaré seul, avec d'autres candidats ou écarté comme lanceur. Couvre FR-004, FR-028. Livré le 2026-12-22 ; le dossier du jeu compte pour le premier des six niveaux.
- [x] T094 Ajouter `alternatives` à `AppRule` dans `src/domain.rs`, facultatif dans `config.json`, avec les règles de `data-model.md`. Tester la lecture d'un fichier existant, **Modifier**, **Remplacer** et **Garder**. Couvre FR-017, FR-030. Livré le 2026-12-22 ; plus de seize autres fichiers, un doublon ou un chemin invalide refusent la configuration sans la réécrire.
- [x] T095 Ajouter à `src/presentation.rs` et `src/window_protocol.rs` la demande et la réception de la liste, l'ajout de plusieurs jeux et les deux réponses au message « autre fichier » ; augmenter `VERSION`. Lire les lanceurs dans un thread temporaire de `src/runtime.rs` et libérer la liste à la fermeture de la fenêtre. Tester l'ajout enregistré en entier ou pas du tout, un diagnostic sans nom de jeu, une liste de plus de 1 Mio envoyée en plusieurs messages et une liste périmée refusée. Donner un catalogue fictif à `--demo` et aux captures, qui ne lisent aucun lanceur. Couvre FR-003, FR-021, FR-029. Livré le 2026-12-22 : la liste est dans `src/game_list.rs`, le message dans `src/other_file.rs`. La fenêtre reçoit la liste sans la montrer encore (T096, T097) ; le catalogue fictif sert à `--demo`, les captures de la liste viendront avec ses vues.
- [x] T096 [US4] Construire les onglets **Jeux installés** et **Applications ouvertes** dans `src/interface/rule_dialog.rs` : filtre, cases, **Choisir le fichier**, compte, recherche en cours, aucun jeu, filtre sans résultat, fenêtre étroite. Tests de vues au clavier. Couvre FR-003, FR-019, FR-028. Livré le 2026-12-22 : les onglets sont dans `src/interface/rule_dialog.rs`, la liste dans `src/interface/rule_dialog/games.rs`. Les réponses du sélecteur de fichier portent un numéro de demande (`VERSION` 7).
- [x] T097 [US4] Afficher les jeux trouvés dans l'étape 1 de `src/interface/first_launch.rs`. Couvre FR-018, FR-027, SC-001. Livré le 2026-12-22.
- [x] T098 Écrire d'abord les tests, puis observer les `alternatives` dans `src/windows/processes.rs` et `src/runtime.rs` : dix secondes sans le fichier suivi, programme intermédiaire, fichier déjà suivi par une autre règle, règle non suivie, observation incertaine sans effet sur la règle, sauf si le processus porte le nom du fichier suivi. Normaliser les chemins une seule fois par configuration. Aucun de ces cas ne change de plan. Couvre FR-004, FR-023, FR-030. Livré le 2026-12-22, avec un essai sur de vrais processus témoins et des plans simulés ; le message attend T099 et le coût avec 340 chemins reste à mesurer (T039).
- [x] T099 [US3] Afficher le message « autre fichier » dans `src/interface/messages.rs`, avec **Garder** et **Remplacer** et l'entrée de la transition 1. Le montrer dans les captures avec un état fictif. Couvre FR-019, FR-030. Livré le 2026-12-22 ; le message reste à voir avec de vrais processus (T100).
- [x] T100 Vérifier sur un Windows réel, sans lancer de jeu : liste comparée aux jeux réellement installés de chaque lanceur disponible, EA app et Battle.net en particulier, durée de la recherche, absence de connexion réseau, mémoire fenêtre ouverte et fermée, message « autre fichier » avec `demo_target`, clavier et Narrateur. Noter « non exécuté » pour un lanceur absent. Régénérer les captures de `evidence/gpui-screenshots/`. Ajouter le parcours au guide utilisateur, à `README.md` (qui cite **Application ouverte**), au skill `verify` et à `specs/001-app-power-profiles/quickstart.md`. Preuves dans `specs/001-app-power-profiles/evidence/installed-games.md`, sans nom de compte ni chemin personnel. Couvre FR-019, FR-026, FR-027, FR-030, SC-004. Fait le 2026-12-22 : Steam et GOG comparés, EA app, Ubisoft Connect et Battle.net absents de la machine, donc non exécutés, comme les jeux d'Epic Games.

**Checkpoint**: un jeu installé s'ajoute sans chercher son fichier, et aucun plan ne change à cause d'un fichier non suivi.

## Dependencies & Execution Order

### Phase Dependencies

T001 précède tous les prototypes. T002 et T003 peuvent avancer sur des fichiers distincts après
épinglage commun des dépendances. T004 dépend de T003. T005 dépend de T002. T006 examine leurs preuves.
Les preuves Windows de T002 et T005 autorisent T007 à T013 et le moteur T014 à T016.
T004 et T006 sont remplacées par T048 et T049, qui précèdent l'interface GPUI définitive.
Les tests T020 et la récupération T021 accompagnent la transaction de T016,
avant son intégration UI. T008 précède T009. T010 à T012 partagent les types de T007, mais leurs
fichiers sont disjoints. T013 les assemble. Toute modification de Cargo reste sérialisée.

Migration GPUI : T046 précède T047. T048 dépend de T047, T049 de T048. T049 autorise T051 à T057. T050 ne dépend pas du cadre graphique et a précédé T048.
T050 précède les pages. T051, T052 et T055 sont disjoints. T053 attend T051, T054 attend T053,
T056 attend T054, T055 et T012, qui fournit l'ouverture de la fenêtre dans la même session. T057 attend T056. Les phases 9 à 12 attendent T056. T061 précède T062.
T064 précède T069, qui anime aussi l'échange de lignes. T070 attend T058 à T069, T071 et T080. T071 attend T081 ; par décision du responsable produit du 2026-11-01, Slint est retiré avant T070, qui vérifie le binaire sans Slint.

Processus séparé (phase 13) : T073 a précédé la conception de D18 et autorise la phase. T074 et
T075 sont disjoints. T076 attend les deux. T077 attend T076. T078 et T079 attendent T077 et touchent tous deux
`src/tracker.rs` : ils restent séquentiels, T078 d'abord. T080 attend T078 et T079. T081 attend T080.
La phase 13 ne touche `src/interface/` que dans `app.rs` (T076, T077) et, pour la notification
de perte, `tray.rs` et `strings.rs` (T079). T065, T068 et T069 avancent en parallèle. T066 et T067
branchent aussi la palette et les raccourcis dans `app.rs` : ce fichier reste sérialisé entre ces
tâches et T076, T077, qui se rebasent sur la dernière version fusionnée. T070 vérifie la réouverture depuis l'icône et les dialogues sur le binaire de T080.
T039 à T045 portent sur le binaire des phases 16 et 17. T072 accompagne T044 à la livraison.

Aiguillage et jeux installés (phases 16 et 17) : T082 autorise T083 à T090. T083 précède T084 à
T088. T085 précède T086, T086 précède T089, T090 clôt la phase. T091 à T094 ne touchent pas
l'interface et peuvent avancer pendant la phase 16 ; T092 et T093 attendent les types de T091. T095
attend T091 à T094. T096 attend T087 et T095, T097 attend T096. T098 attend T094 et T095, T099 attend
T087 et T098. T100 clôt la phase 17. T069, T070 et les tâches ouvertes de T039 à T045 attendent T100 : ils
jugent l'interface livrée. T069 juge alors les cinq transitions du contrat.

### User Story Dependencies

US1 suit les fondations. US2 durcit le cycle US1 et le valide indépendamment avec erreurs injectées.
US4 finalise l'interface déjà minimale de US1. US3 vient ensuite car P2 et partage le moteur et l'UI.
Les phases ne sont pas parallélisées sur les mêmes fichiers. T039 à T045 suivent les parcours.
Dans la vague GPUI, US3 (T064) passe avant US4 (T065 à T070), car la vérification finale d'US4
couvre aussi la liste réordonnable. T019, T027 et T038 restent valables : ils vérifient le moteur
et Windows, pas l'interface, et peuvent s'exécuter avant ou pendant la migration.
Les mesures T039 et essais T040/T041 utilisent le même PC et restent sérialisés.

### Within Each User Story

Les scénarios de décision sont écrits avant le comportement correspondant et constatés en échec
pour la bonne raison. Les vérifications graphiques portent sur le binaire optimisé. Une correction
de comportement met à jour la spec avant le code si elle change le contrat.

### Parallel Opportunities

L'annotation `[P]` signifie une possibilité d'écriture disjointe, pas une autorisation de tests
Windows simultanés. Après T001, T002 et T003 sont séparables. Après T007, T008, T010, T011 et T012
peuvent avancer séparément. Après T050, T051, T052 et T055 sont séparables, puis T057 après T056.
Un responsable unique assemble ces fichiers et exécute les essais.

## Parallel Example: User Story 1

T017 peut préparer le dialogue à partir du contrat pendant T015 et T016.
T018 attend les trois. US2 reste séquentielle car moteur, coordinateur et intégration se recouvrent.
Pour US4, une revue d'accessibilité en lecture seule peut accompagner T033. Pour US3, la collecte
des scénarios de démonstration peut accompagner T037, puis T038 attend l'intégration.
En GPUI, T059 et T060 peuvent avancer en parallèle après T058, sur des fichiers distincts.

## Implementation Strategy

Le premier livrable de développement est la preuve de faisabilité, puis la démonstration US1.
Pour la migration, le premier livrable est la sonde GPUI vérifiée (T048), puis US1 en `--gpui`.
L'application Slint reste l'interface par défaut jusqu'à T071 ; chaque étape reste utilisable.
Une version utilisable au quotidien exige toutes les protections US2, l'accessibilité US4 et
les validations finales. Une case n'est cochée qu'avec son fichier et sa preuve disponibles.
Un résultat inaccessible ou non exécuté demeure un échec de validation pour la promesse concernée.

Ne pas publier le binaire, créer une tâche persistante ni changer les réglages personnels au titre
de cette conception. Ces tâches décrivent le futur produit. La livraison sera décidée séparément.

## Notes

Le plan suppose une UI française. Slint était le candidat initial ; GPUI le remplace par décision
produit du 2026-10-25 (D12). Un échec mesuré de GPUI revient au responsable produit avec une décision
écrite. Depuis D19, l'interface suit Aiguillage ; Bientôt GPUI n'est pas modifié depuis ce dépôt. L'absence de Rust dans l'environnement actuel est traitée par T001.
L'outil ne garantit ni une hausse des FPS, ni une restauration immédiate après sa fermeture forcée.

## Phase 18: Convergence

- [x] T101 Oublier la demande de **Quitter** dès qu'une autre commande est donnée, dans `src/runtime.rs` : après un retour échoué puis **Mettre en pause** ou un réglage enregistré, **Réessayer** ferme encore l'application et le message « Le retour a échoué » revient à tort per FR-012, FR-013 (contradicts)
- [x] T102 Quand l'automatisation est bloquée, afficher et signaler la raison du blocage plutôt qu'une erreur plus ancienne ou un avertissement de démarrage, dans `src/presentation.rs` per FR-013, FR-023 (partial)
- [x] T103 Ouvrir par **Ouvrir les options d'alimentation** la page de Windows où l'on choisit un plan, et non celle de la mise en veille, dans `src/runtime.rs` ; à confirmer sur un Windows réel avec T080 per FR-013 (partial). Essayé le 2026-12-23 : la liste des plans s'ouvre
- [x] T104 Après un plan choisi dans Windows, nommer dans le message le plan que **Reprendre l'automatisation** appliquera vraiment : premier logiciel suivi encore ouvert, rien sur batterie non autorisée, dans `src/presentation.rs` per FR-018 (partial)
- [x] T105 Au redémarrage sur un cycle interrompu, ne pas revenir au plan de retour sur une liste de processus incomplète : attendre une liste sûre au plus dix secondes, dans `src/coordinator.rs` et `src/engine.rs` per FR-011, FR-023 (partial)
- [x] T106 Garder la pause quand un plan est choisi dans Windows pendant un retour refusé, dans `src/coordinator.rs` : **Réessayer** passe aujourd'hui à « Suspendue » alors que la pause est enregistrée per FR-012 (partial)
- [x] T107 Pendant les trois secondes de grâce, annoncer le logiciel suivi qui prend le relais au lieu d'un retour, dans `src/presentation.rs` per FR-018 (partial)
- [x] T108 Remplacer « règle » par « logiciel » dans les messages visibles de `src/domain.rs` et `src/runtime.rs` per contracts/user-interface.md (partial)
- [x] T109 Reconnaître comme « Déjà dans la liste » un jeu suivi par un fichier choisi à la main dans son dossier, dans `src/game_list.rs` per FR-027, FR-028 (partial)

## Phase 19: Convergence

- [x] T110 Tenir à jour la source d'alimentation de la barre d'état quand l'automatisation est en pause, désactivée ou bloquée, dans `src/runtime.rs` per FR-018 (partial)
- [x] T111 Suivre le plan actif de Windows dans la fenêtre d'une instance sans contrôle, dans `src/runtime.rs` per FR-001, FR-018 (partial)
- [x] T112 Garder l'instance unique quand le journal de récupération est illisible, dans `src/runtime.rs` : un second lancement ouvre aujourd'hui une seconde application per FR-016 (contradicts)
- [x] T113 Laisser à **Reprendre** ou **Ajouter un logiciel** le rôle principal quand le message n'est qu'un avertissement sans action, dans `src/interface/software_page.rs` per contracts/user-interface.md (partial)
- [x] T114 Remplacer les apostrophes droites des textes affichés, dans `src/interface/strings.rs` per contracts/user-interface.md (partial)
- [x] T115 Accorder les documents au code : arrêt de l'automatisation sans logiciel suivi, ouverture de la fenêtre sur une erreur, contenu du journal et version de `tray-icon`, dans `specs/001-app-power-profiles/` et `docs/guide-utilisateur.md` per T045 (partial)

## Phase 20: Publication et mise à jour automatique

Demandé le 2026-12-24, voir D21 de `research.md`.

- [x] T116 Publier une version sur GitHub quand `version` change dans `Cargo.toml`, dans `.github/workflows/release.yml` et `scripts/changes.py` per FR-031
- [x] T117 Écrire `update.json` et un dossier `PowerPlanSync` sans version dans l'archive, dans `scripts/package-portable.ps1` per FR-031
- [x] T118 Lire l'annonce, vérifier le paquet, remplacer les fichiers et revenir en arrière, avec tests, dans `src/update.rs` per FR-031
- [x] T119 Télécharger par WinHTTP, calculer l'empreinte et extraire, dans `src/windows/update.rs` per FR-031
- [x] T120 Chercher chaque jour et installer sans interrompre un cycle, avec tests, dans `src/runtime.rs` per FR-031, FR-012
- [x] T121 Ajouter **Mettre à jour automatiquement** à **Réglages** et l'expliquer dans `docs/guide-utilisateur.md` per FR-031, FR-019
- [x] T122 Sur un Windows réel, mettre à jour une version installée vers une version publiée : réglages, pause et démarrage avec Windows conservés, puis retour arrière avec un exécutable qui s'arrête en erreur per FR-031. Fait le 2026-12-24 vers la version 0.1.0 publiée (`evidence/prototype-results.md`) ; le démarrage avec Windows est déduit du chemin inchangé, sans essai d'une entrée active
