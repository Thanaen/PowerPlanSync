# Premier lot de faisabilité

Date : 20 septembre 2026. Code intégré sur `main` dans `114ae26` puis `9fc0ff4`.
Cette livraison contient des sondes et des adaptateurs. Elle ne contient pas encore le moteur
de règles, la configuration persistante ni le journal de récupération du produit.

## Vérifications exécutées

- Build release des trois exemples, formatage, Clippy sans avertissement et quatre tests Rust réussis.
- Énumération des plans, détection du témoin, instances multiples, homonyme et lanceur restant ouvert.
- Trois cycles réels Haute performance puis Utilisation normale. Réglage initial restauré.
- Refus d'un second contrôleur dans un autre processus du même compte.
- Inspection native de l'interface, saisie, Tabulation, case activée avec Espace et sélection de plan avec les flèches puis Entrée.
- Captures à facteurs Slint 1, 1,5 et 2, sans changer les paramètres d'affichage Windows.
- Masquage de la fenêtre avec maintien du processus, puis mesure au repos dans les deux états.

Les quatre tests Rust couvrent les conversions d'identité et les comparaisons de noms/chemins.
Ils ne remplacent pas les futurs tests du moteur et de récupération. La racine a réexécuté les
contrôles dans le worktree de construction après son transfert, puis vérifié l'identité des
sources avec le checkout principal. Les sorties sont dans [validation/](validation/).

Les premiers écrans débordaient horizontalement. Le titre, la largeur du contenu et les boutons
ont été corrigés, puis vérifiés dans Windows. La hauteur initiale est passée à 520 unités.
Voir [avant correction](accessibility/prototype-v1-before.png),
[écran corrigé](accessibility/prototype-v3-normal.png) et [arbre accessible](accessibility/prototype-v3-tree.txt).

## Première mesure de consommation

Machine Ryzen 7 9800X3D, 16 processeurs logiques, Windows 11 25H2 build 26200.9457.
Mesure de 60 secondes par état, échantillon chaque seconde, CPU normalisé sur toute la machine.
L'interface est seule ; aucun moteur de surveillance n'existe encore dans ce processus.

| État | CPU moyen total machine | Mémoire privée maximale | Working set maximal |
| --- | --- | --- | --- |
| Fenêtre ouverte | 0,0469 % | 5,406 Mio | 26,500 Mio |
| Fenêtre détruite, icône active | 0,0000 % mesuré | 3,691 Mio | 25,230 Mio |

Les données et rapports sont dans [performance/prototype-window/](performance/prototype-window/)
et [performance/prototype-tray/](performance/prototype-tray/).
Zéro mesuré est un résultat arrondi sur cette minute, pas une garantie d'absence de travail.
Les campagnes de trente minutes, vingt règles et cent cycles de fenêtre restent à faire sur le produit.

## Critères encore ouverts

- Narrateur, annonces de statut et focus accessible. Le focus visuel se déplace, mais le pilote
  d'inspection continue à signaler le champ de saisie. Le défaut peut provenir de l'extracteur
  ou de l'intégration accessible. Aucun succès Narrateur n'est déclaré.
- Thème clair, thème à contraste élevé, texte agrandi et changement d'écran/DPI Windows réel.
- Réouverture par le menu de l'icône. Le pilote n'expose pas la barre des tâches dans cette session.
  Le masquage a été exercé ; la réouverture par l'utilisateur reste à vérifier.
- Mesures prolongées, ETW, sessions multiples et reprise de veille.

Les captures [100 %](accessibility/prototype-scale-100.png),
[150 %](accessibility/prototype-scale-150.png) et [200 %](accessibility/prototype-scale-200.png)
prouvent le rendu à ces facteurs propres au processus, pas le passage entre écrans Windows.
Tous les processus créés pour les essais ont été arrêtés.

## Décision

Les appels Windows et la détection du témoin sont faisables sur cette machine sans élévation.
Slint reste le candidat retenu. Son accessibilité complète n'est pas encore validée.
T001, T002, T003 et T005 sont terminées. T004 et T006 restent ouvertes ; le passage au moteur
complet n'est pas déclaré acquis. Les réserves ne sont pas effacées pour annoncer une version distribuable.

Binaires inspectés et exécutés, SHA-256 :

```text
ui_probe.exe       98FA45B0DD0AC07457C6D0690547A476C4499041F2A599D9C3B0B4FD70181EDC
windows_probe.exe  07A88A5107CAA9F9571FA20AEE65948FEAC6179252A36BB3A38764B6CA82BA08
demo_target.exe    DD74F02F001D2FDACD727174EED5D8F7703037B4CC8F30CD0905C0E6C860438C
```

## Sonde GPUI sur Windows réel (T048)

Date : 31 octobre 2026. Machine de référence : Ryzen 7 9800X3D, 16 processeurs logiques, 32 Go,
GeForce RTX 3080 et Radeon intégrée, Windows 11 Pro 26H2 build 26300.9711, un seul écran
2560 × 1440 réglé à 125 %. Binaires release compilés sur la machine avec Rust 1.98.1 et MSVC :

```text
gpui_probe.exe       CDFBC9D6956C70CD05F13E9377EC42D9B17BEAE15C281AB3B2DC79E2806F61B9 (sonde finale ; les essais d'accessibilité précèdent les modes de fermeture)
power-plan-sync.exe  mesuré : voir app-gpui-window-states.json (champ sha256)
```

Aucun plan Windows n'a été modifié : la sonde n'en touche aucun et l'application tournait en
`--demo` avec un dossier isolé. Le plan actif a été relu identique après chaque mesure.
Battlefield n'a pas été lancé. Les preuves sont dans [accessibility/gpui/](accessibility/gpui/)
et [performance/gpui-20261031/](performance/gpui-20261031/).
Les mesures de coût portent sur l'application de `main`. Les captures et journaux `app-*` viennent
de l'application avec les correctifs d'interface du même jour (focus, régions actives et bandeau
de démonstration), livrés séparément.

### Méthode

Le pilotage n'utilise pas le plugin Computer Use de Codex, absent de cette session. Il passe par
des scripts du dépôt, en lecture d'UI Automation, et par `agent-desktop` pour les captures :
`scripts/uia-inspect.ps1` (arbre et capture), `uia-events.ps1` (régions actives, notifications,
changements de nom et de focus), `uia-focus.ps1`, `uia-act.ps1`, `send-keys.ps1` (touches par
`SendInput`), `windows-appearance.ps1` et `display-scale.ps1` (thème, contraste et échelle,
rétablis dans un bloc `finally`). Ce que le Narrateur a réellement prononcé est lu dans sa
fenêtre **Récapitulatif de la reconnaissance vocale** (Insert + Alt + X), pas déduit de l'arbre.

### Accessibilité

| Contrôle | Résultat | Preuve |
| --- | --- | --- |
| Arbre UI Automation | Rôles et noms publiés ; l'interrupteur est un bouton à bascule (« Suivre, Bouton, activé ») | `probe-tree-after-fix.txt` |
| Position dans une liste | **Défaut corrigé** : la sonde passait `index + 1` et le Narrateur aurait dit « 2 sur ? » pour le premier élément. AccessKit compte à partir de 0 et lit la taille sur le conteneur. Après correction, le Narrateur dit « 2. Blender, 2 sur 3, sélectionné » | `probe-tree-before-fix.txt`, `probe-narrator-recap-positions.png` |
| Clavier | Tab et Maj+Tab parcourent boutons, interrupteur et éléments de liste | idem |
| Statut sans déplacer le focus | **Échec sans contournement** : un `Role::Status` sans région active ne lève qu'un `NameChanged`, que le Narrateur ne lit pas | `probe-events-status-without-live.txt` |
| Contournement 1 : région active | Le crochet `a11y_synthetic_children` pose `Live::Polite` sur le nœud ; AccessKit lève alors `LiveRegionChanged`. L'application l'utilise pour ses annonces | journaux d'événements de l'application |
| Contournement 2 : notification UIA | Un fournisseur UIA minimal dont l'hôte est le HWND lève `UiaRaiseNotificationEvent` ; le Narrateur a dit « Annonce de test 3 » et « Annonce de test 4 » sans déplacement du focus. Levée sur le seul fournisseur hôte de `UiaHostProviderFromHwnd`, la notification n'atteint aucun client | `probe-events-uia-notification.txt`, `probe-narrator-recap-notifications.png` |
| Échelles 100, 150 et 200 % | Changement d'échelle de l'écran pendant l'exécution : la sonde et l'application se redessinent nettes, sans débordement | `probe-scale-*.png`, `app-scale-*.png` |
| Thèmes clair, sombre et contraste élevé | Bascule pendant l'exécution, suivie par l'application ; le contraste élevé remplace les jetons par les couleurs système. La sonde a des couleurs fixes et ne sert pas à ce contrôle | `app-theme-*.png` |
| Texte agrandi | **Non pris en charge** : ni GPUI ni `src/interface/` ne lisent la taille du texte de Windows, que l'interface Slint appliquait (`text_scale_percent`). À traiter en T068 | recherche dans les sources |
| Changement d'écran | **Non exécuté** : un seul écran sur la machine | — |
| « Effets d'animation » désactivé | **Non exécuté** sur la sonde, qui lit le réglage au démarrage seulement | — |

### Coût

Mesure par `scripts/measure-prototype.ps1` : échantillon chaque seconde, CPU normalisé sur les 16
processeurs logiques, mémoire privée `PrivateMemorySize64`. Dix secondes de stabilisation avant
chaque état. Une minute par état, donc pas la campagne de trente minutes de SC-004 (T039).

| Processus et état | CPU moyen machine | Mémoire privée max | Handles | Threads |
| --- | ---: | ---: | ---: | ---: |
| Sonde, jamais de fenêtre (`--tray-only`, 30 s) | 0,0065 % | 59,7 Mio | 454 | 44 |
| Application `--gpui --demo`, fenêtre ouverte | 0,0906 % | 92,5 Mio | 654 | — |
| Application `--gpui --demo`, fenêtre fermée | 0,0178 % | **91,1 Mio** | 649 | 64 |
| Rappel : application Slint, fenêtre fermée, 20 règles (20 sept.) | 0,0277 % | 3,1 Mio | 189 | — |

SC-004 fixe 100 Mio fenêtre ouverte et **40 Mio fenêtre fermée**. Fenêtre ouverte, l'application
GPUI tient le budget avec 7,5 Mio de marge. Fenêtre fermée, elle le dépasse de 51 Mio : fermer
la fenêtre ne libère presque rien. La sonde sans aucune fenêtre occupe déjà 59,7 Mio. Le coût
vient donc de l'initialisation de GPUI (rendu DirectX, polices, exécuteurs), pas des vues de
PowerPlanSync. Les pilotes graphiques comptent dans la mémoire privée ; une machine sans carte
dédiée donnerait un autre chiffre, non mesuré ici.

### Cent cycles de fenêtre et réouvertures

`scripts/verify-window-lifecycle.ps1 -ExecutablePath gpui_probe.exe -Arguments --lifecycle` suit le
protocole de la sonde Slint : une ouverture d'échauffement, 100 cycles entre deux marqueurs,
101 ouvertures et 101 fermetures comptées. Le marqueur de départ est relevé sans fenêtre, 200 ms
avant la première ouverture. Les premiers essais le relevaient pendant cette ouverture et
donnaient à tort une baisse de mémoire.

| Fermeture des 100 fenêtres | Mémoire privée, marqueur de départ → fin | Handles | Preuve |
| --- | --- | --- | --- |
| `remove_window()` | 112,3 → 135,4 Mio (+23,2) | 544 → 632 (+88) | `probe-lifecycle-remove-window.json` |
| `WM_CLOSE`, comme le × de la barre de titre | **+1 312 Mio** | **+887** | `probe-lifecycle-wm-close-raw.json` |
| `WM_CLOSE` refusé par `on_window_should_close`, puis `remove_window()` | +24,1 Mio | +88 | `probe-lifecycle-wm-close-guarded.json` |

Avec `remove_window()`, la courbe échantillonnée chaque seconde (`probe-lifecycle-run2-curve.csv`)
montre un palier atteint au premier cycle, puis des handles stables pendant les 100 cycles. Les
deux cas dépassent le seuil du protocole Slint (5 Mio, 10 handles). **Fermée par `WM_CLOSE`,
une fenêtre GPUI 0.3.9 garde son rendu** : environ 13 Mio de mémoire privée par fermeture dans la
sonde. Les compteurs « GPU Process Memory » de l'application montrent 12,6 Mo de mémoire GPU
dédiée en plus à chaque ouverture, jamais rendus. Refuser la fermeture native et appeler
`remove_window()` supprime cette fuite.

L'application de `main` se ferme par `WM_CLOSE` (× dessiné, Alt+F4). `scripts/measure-window-reopen.ps1`
l'ouvre et la ferme six fois dans le même processus, sans `--demo` et avec un dossier neuf
(automatisation désactivée, aucun plan changé) :

| Fenêtre fermée après l'ouverture n° | 1 | 2 | 3 | 4 | 5 | 6 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| `main` | 90,8 Mio | 116,0 | 141,3 | 165,9 | 193,0 | 219,1 |
| avec `on_window_should_close` | 90,7 Mio | 97,5 | 97,3 | 98,1 | 97,3 | 97,4 |

La PR #30 (commit `8db9a95`) applique ce contournement à `MainWindow` ; la seconde ligne du
tableau vient de ce binaire. Sans elle, `main` fuit toujours à chaque fermeture.
Aucune boucle de rendu ne reste après la fermeture : le CPU fenêtre fermée est le plus bas mesuré.

### Conclusion

GPUI fonctionne sur Windows réel pour la fenêtre, l'icône, le clavier, l'échelle, les thèmes et
le Narrateur, avec des contournements documentés pour les annonces et pour la fuite à la
fermeture. SC-004 échoue fenêtre fermée, même sans fuite. La décision revient au responsable produit : voir D17 dans [research.md](../research.md).
Décision du 2026-10-31 : option 1, la fenêtre dans un processus séparé. Voir la section suivante
et D18.

## Processus de suivi sans GPUI (T073)

Date : 31 octobre 2026, même machine de référence que la section précédente. La question de T073
est de faisabilité : un processus de suivi sans GPUI tient-il les 40 Mio de SC-004 fenêtre fermée ?

Le prototype est le correctif [prototype.patch](performance/tracker-20261031/prototype.patch),
appliqué au commit `107ffbf` et non fusionné. Il ajoute `src/tracker.rs` : l'icône `tray-icon` de
`src/interface/tray.rs` sur une boucle de messages Win32 du thread principal, sans aucune fenêtre
GPUI. Le coordinateur, son thread et la fenêtre cachée des notifications sont ceux de
`src/runtime.rs`. La variable `POWERPLANSYNC_TRACKER_PROBE` choisit ce chemin avec `--gpui`. Le
binaire release est le même que celui de l'interface GPUI : GPUI est lié, mais pas initialisé.

Conditions de SC-004 : vrai mode, pas `--demo`, car la démonstration ne relève pas les processus.
Dossier de données neuf avec la configuration de 20 règles de la mesure Slint du 20 septembre.
Ses exécutables témoins `TARGET-01.EXE` à `TARGET-20.EXE` ne tournaient pas : aucune bascule
n'était possible. 225 processus sur la machine. Automatisation active, relevé chaque seconde.
Lancement `--gpui --start-minimized --data-dir <dossier>`, 10 s de stabilisation, puis
`scripts/measure-prototype.ps1` pendant 60 s. La fenêtre `tray_icon_app` du processus confirme
l'icône. Le plan Haute performance a été rétabli puis relu dans un bloc `finally`.

| Processus et état | CPU moyen machine | Mémoire privée max | Working set max | Handles | Threads |
| --- | ---: | ---: | ---: | ---: | ---: |
| Prototype de suivi, icône seule, 20 règles | 0,0291 % | **3,6 Mio** | 16,7 Mio | 201 → 200 | 6 |
| Rappel : GPUI dans le même processus, fenêtre fermée (`--demo`) | 0,0178 % | 91,1 Mio | — | 649 | 64 |
| Rappel : application Slint, fenêtre fermée, 20 règles (20 sept.) | 0,0277 % | 3,1 Mio | — | 189 | — |

Données : [tracker-live-20-rules.json](performance/tracker-20261031/tracker-live-20-rules.json) et
[tracker-live-20-rules-samples.csv](performance/tracker-20261031/tracker-live-20-rules-samples.csv).

**Conclusion.** Le prototype du processus de suivi sans GPUI occupe 3,6 Mio, soit 36 Mio de marge
sous SC-004. Le CPU du relevé (0,029 % sur 60 s) est proche de celui de la version Slint (0,028 %,
sur une autre durée). La faisabilité de l'option 1 de D17 est
établie ; D18 en décrit la conception. Ce n'est pas la mesure de 30 minutes de SC-004 (T039), ni
une mesure fenêtre ouverte, qui exige le processus de fenêtre (T077, T081).

## Deux processus : suivi sans GPUI et fenêtre `--window` (T077)

Date : 31 octobre 2026, même machine. Binaire release de la PR de T077 (SHA-256 `D130110D…`, champ
`sha256` des fichiers). `--gpui` lance désormais le processus de suivi sans GPUI, qui ouvre la
fenêtre dans `power-plan-sync.exe --window`. Données dans
[performance/split-20261031/](performance/split-20261031/). Aucun plan Windows n'a changé ; le plan
Haute performance a été relu, puis rétabli dans un bloc `finally` après les essais en vrai mode.

| Mesure | Méthode | Résultat | Budget |
| --- | --- | ---: | ---: |
| Suivi, fenêtre jamais ouverte, vrai mode, 20 règles, 60 s | `measure-prototype.ps1` | **3,2 Mio**, 0,018 % de CPU, 202 handles | 40 Mio |
| Suivi, fenêtre fermée, `--demo`, 60 s | `measure-window-states.ps1` | 2,9 Mio, 195 handles, aucun processus de fenêtre | 40 Mio |
| Fenêtre ouverte, `--demo`, 60 s : suivi | idem, mesuré en même temps | 3,1 Mio | — |
| Fenêtre ouverte, `--demo`, 60 s : processus de fenêtre | idem | 92,1 Mio, 0,095 % de CPU | — |
| Fenêtre ouverte : somme des maxima | idem | **95,1 Mio** | 100 Mio |
| Six fermetures et réouvertures par un second lancement, vrai mode, dossier neuf | `measure-window-reopen.ps1` | 3,0 → 3,0 Mio, 203 → 204 handles, zéro processus de fenêtre après chaque fermeture | 5 Mio, 10 handles |

La somme des maxima est une borne supérieure du maximum de la somme. Fenêtre ouverte, la marge
est de 4,9 Mio : le processus de fenêtre seul coûte presque autant que GPUI dans un seul processus
(92,5 Mio). Ce n'est pas la campagne de 30 minutes de SC-004, ni les cent cycles de SC-007 (T081).

**Quitter** dans la barre latérale du processus de fenêtre arrête aussi le processus de suivi
(code 0) ; aucun processus ne reste.

### Réouverture (T078)

Binaire release de la PR de T078, vrai mode, dossier neuf (automatisation désactivée, aucun plan
changé ; plan Haute performance relu et rétabli dans un bloc `finally`). Le premier plan est lu par
`GetForegroundWindow`.

| Essai | Résultat |
| --- | --- |
| Fenêtre ouverte, second lancement | Un seul processus de fenêtre, le même ; il garde le premier plan |
| Fenêtre recouverte par le Bloc-notes, second lancement | La fenêtre revient au premier plan (`AllowSetForegroundWindow(ASFW_ANY)` du second lancement, puis du PID de la fenêtre par le processus de suivi) |
| Fenêtre fermée, second lancement | Un nouveau processus de fenêtre, au premier plan |
| Signal d'ouverture 0 à 30 ms après `WindowPattern.Close` | **Défaut trouvé puis corrigé** : à 0 ms, le processus de fenêtre qui s'arrêtait traitait encore `Open`, répondait `WindowOpened`, puis quittait, et aucune fenêtre ne restait. Un processus de fenêtre qui se ferme ignore désormais toute commande ; le processus de suivi relance. Après correction : 6 fois sur 6, une nouvelle fenêtre |
| Verrou `Global\PowerPlanSync.Controller` tenu par un autre processus | Le processus de suivi reste en lecture seule et ouvre le processus de fenêtre avec « Contrôle indisponible » (arbre UI Automation) |
| Clic sur l'icône | Départ réduit, puis message de rappel de `tray-icon` (`WM_LBUTTONUP`) posté à sa fenêtre `tray_icon_app` : un processus de fenêtre s'ouvre |
| **Ouvrir PowerPlanSync** dans le menu | Menu ouvert par `WM_RBUTTONUP`, élément lu dans le vrai menu (`MN_GETHMENU`, identifiant 1001), puis `WM_COMMAND` : un processus de fenêtre s'ouvre |
| Menu de l'icône ouvert, puis second lancement | **Défaut trouvé par la revue, puis corrigé** : le réveil par message de thread était perdu dans la boucle modale du menu. Avant correction, aucune fenêtre, ni pendant le menu ni après ; après, la fenêtre s'ouvre pendant le menu |
| Nouvelle erreur, fenêtre fermée | **Non exécuté** : aucun moyen de provoquer une erreur bloquante fenêtre fermée sur cette machine. Une règle visant un plan absent n'est pas suivie et ne produit pas d'erreur |
| Notification « PowerPlanSync reste ouvert » au premier masquage seulement | **Non exécuté** : aucun essai ne lit la notification |

### Fenêtre perdue ou sans réponse (T079)

Binaire release de la PR de T079, vrai mode, dossier neuf (aucun plan changé ; plan Haute
performance rétabli et relu dans un bloc `finally`). La table d'états de `contracts/runtime.md`
vit dans `src/window_life.rs`, testée ligne par ligne. Le journal est `activity.log`, ligne
`fenêtre`.

| Essai | Résultat |
| --- | --- |
| Processus de fenêtre tué (`Stop-Process -Force`) | Le suivi continue, aucun processus de fenêtre ne reste ; journal : « processus de fenêtre arrêté de façon inattendue » ; un second lancement rouvre une nouvelle fenêtre |
| Processus de fenêtre suspendu (`NtSuspendProcess`), puis second lancement | Remplacé après 5,3 s par un nouveau processus de fenêtre ; l'ancien est arrêté ; journal : « processus de fenêtre sans réponse, arrêté » |
| Processus de suivi tué | Le processus de fenêtre s'arrête de lui-même (fin du canal de commandes) |
| Instance déjà remplacée | Dans l'essai de la fenêtre suspendue, la fin de canal de l'ancienne instance, tuée, arrive après le lancement de la nouvelle : la nouvelle fenêtre reste ouverte et sert à l'essai suivant |
| **Quitter PowerPlanSync** (`WM_COMMAND` 1003 du menu), fenêtre qui répond | Les deux processus s'arrêtent en 0,15 s |
| **Quitter PowerPlanSync**, fenêtre suspendue | Le processus de fenêtre est arrêté après le délai de 2 s ; le suivi s'arrête en 2,04 s |
| Fenêtre fermée, `--demo`, 30 s | Suivi : 2,9 Mio, 0 % de CPU, 199 → 199 handles ; la minuterie des délais n'est armée que pendant une attente de réponse |
| Délai de lancement de 15 s, trame refusée venant de la fenêtre, file de 64 commandes pleine | **Non exécutés sur Windows réel** : couverts par les tests de `src/window_life.rs` |
| Notification de perte par l'icône | **Non exécuté** : aucun essai ne lit la notification |

### Dialogues, sélecteur de fichier et démonstration (T080)

Binaire release de la PR de T080, `--gpui --demo`, dossier isolé, pilotage par UI Automation
(`scripts/uia-act.ps1`, `uia-inspect.ps1`) et `send-keys.ps1`. Aucun plan Windows n'a changé.

| Essai | Résultat |
| --- | --- |
| **Ajouter un logiciel**, segment **Parcourir…** | Le sélecteur « Choisir un logiciel » (`#32770`) s'ouvre dans le processus de suivi, au premier plan. Ce premier plan ne prouve pas l'autorisation : sans saisie réelle depuis plus de 200 s, Windows le laisse à tout processus. Le processus de fenêtre appelle désormais `AllowSetForegroundWindow` pour le processus de suivi, serveur de son canal, avant chaque action |
| Segment **Application ouverte** | `ChooseRunningApplication`, puis `RunningApps` en retour : la liste « Applications ouvertes » montre le logiciel témoin simulé |
| Choix d'une application, plan, **Ajouter** | `SelectRunningApplication`, puis `EditorExecutable` en retour (**Nom affiché** rempli) ; `AddRule` enregistre une règle dans `simulation/config.json` ; `FinishEditorSave` ferme le dialogue ; l'étape 1 de « Pour commencer » est « terminée » |
| Bandeau **Démonstration** | Présent dans le processus de fenêtre (`StatusBar` « Démonstration. Les logiciels et les changements de plan sont simulés… ») |
| **Quitter** de la barre latérale | Les deux processus s'arrêtent (T077) |
| **Modifier**, messages intégrés autres que la démonstration | **Non exécutés** ici : même chemin de commandes et d'actions que les essais ci-dessus |

## Vérification Windows du processus séparé (T081)

Date : 31 octobre 2026, machine de référence. Binaire release du code de T080, SHA-256
`9B097FF1D96C90EB298D9F334FE202F56CAE64D14717AE7FAE521A5FCED23591`. Aucun plan Windows n'a changé ;
le plan Haute performance a été relu, puis rétabli dans un bloc `finally` après chaque essai en
vrai mode. Battlefield n'a pas été lancé. Données dans
[performance/split-20261031/](performance/split-20261031/).

| Critère | Méthode | Mesure | Budget |
| --- | --- | ---: | ---: |
| SC-004, fenêtre fermée, vrai mode, 20 règles, 211 processus | `measure-prototype.ps1`, 10 s de stabilisation, 60 s | **3,6 Mio**, 0,028 % de CPU | 40 Mio, 0,1 % |
| SC-004, fenêtre fermée, `--demo` | `measure-window-states.ps1`, 60 s | 2,8 Mio, 0 % de CPU, 197 → 195 handles, aucun processus de fenêtre | 40 Mio |
| SC-004, fenêtre ouverte, `--demo` | idem, deux processus mesurés en même temps | suivi 3,1 + fenêtre 92,0 = **95,1 Mio** (somme des maxima) | 100 Mio |
| SC-007, cent cycles | `measure-window-reopen.ps1 -Opens 100 -SettleSeconds 3`, vrai mode, dossier neuf, réouverture par un second lancement | suivi 3,0 → 3,0 Mio (2,9 à 3,1), 203 → 200 handles (200 à 204), **zéro** processus de fenêtre après chaque fermeture | 5 Mio, 10 handles |
| Temps d'ouverture (informatif) | signal de réouverture, puis interrogation UI Automation toutes les 20 ms, 10 essais | médiane 227 ms, maximum 247 ms | aucun |

**Clavier.** Dans le processus de fenêtre, Tab parcourt dans l'ordre la fenêtre, **Logiciels**,
**Réglages**, **Aide et limites**, **Quitter**, **Ajouter un logiciel**, **Plan de retour** et
**Confirmer** (`scripts/uia-focus.ps1` après chaque touche).

**Narrateur.** Lancé pendant l'essai, ses fenêtres d'accueil fermées, focus sur **Logiciels**, puis
Tab, Tab, Tab et Maj+Tab. Son récapitulatif (Insert + Alt + X) montre : « PowerPlanSync région,
Navigation tabulation, Logiciels tab item, 1 sur 3, sélectionné, Réglages tab item, 2 sur 3, Aide et
limites tab item, 3 sur 3, Quitter, Bouton, Navigation tabulation, Aide et limites tab item, 3 sur
3 ». Capture : [split-narrator-recap.png](accessibility/gpui/split-narrator-recap.png). Le
Narrateur a été arrêté ensuite ; aucun réglage d'affichage n'a été modifié.

**Conclusion.** Avec la fenêtre dans son propre processus, SC-004 est tenu fenêtre fermée avec
36 Mio de marge, et fenêtre ouverte avec 4,9 Mio de marge, sur mesures de 60 s. Les cent cycles de
SC-007 ne laissent aucun processus de fenêtre ni dérive. La campagne de 30 minutes de SC-004
(T039) n'a pas été exécutée, ni le parcours complet au Narrateur et en contraste élevé (T070).


## Réouverture sur erreur, notification et dialogues à travers les deux processus (T078, T080)

Date : 1er novembre 2026, machine de référence (AMD Ryzen 7 9800X3D, Windows 11 Professionnel,
build 26300). Binaire release de `caf54ff` (`cargo build --locked --release --bins --examples`),
SHA-256 `FBD75C158DC2F8FE84671EA178FC85F6522C58F194D1227DD60434C8CFB6F10A`. Une seule instance à
la fois, sauf l'incident décrit plus bas. `--gpui --demo` avec un dossier de données isolé, sauf
l'essai « Plan modifié dans Windows », en vrai mode. Plan initial : Haute performance, relu avant
et après ; rétabli et vérifié dans un bloc `finally`. Battlefield n'a pas été lancé.

Pilotage : UI Automation (`scripts/uia-act.ps1`, `uia-inspect.ps1`), touche Espace par
`send-keys.ps1` après vérification que le processus de fenêtre a le premier plan. L'icône est
pilotée par `scripts/tray-act.ps1` : `-Action Click` poste le clic gauche à la fenêtre
`tray_icon_app` (message 6002) ; `-Item` ouvre le vrai menu, lit l'identifiant de l'élément par
`MN_GETHMENU`, ferme le menu, puis envoie `WM_COMMAND`. Le journal est
`simulation/activity.log`.

### Réouverture et notification (T078)

| Essai | Résultat |
| --- | --- |
| Nouvelle erreur, fenêtre fermée | `simulation/config.json` rendu illisible, puis **Mettre en pause** dans le menu de l'icône (identifiant 1002). L'enregistrement échoue (`erreur Storage("expected value at line 1 column 1")`) et un processus de fenêtre se lance dans la même seconde que la ligne `erreur` du journal. Message « La configuration ou le journal ne peut pas être lu ou enregistré… » avec **Réessayer**. Fenêtre en état normal, à l'écran. Trois fois sur trois (essai principal et deux rejeux) |
| Premier plan de cette fenêtre | **Non établi** : `msrdc` (fenêtre WSLg) gardait le premier plan. Sans saisie réelle, Windows peut refuser le premier plan à tout processus (voir T080 du 31 octobre). La fenêtre a obtenu le premier plan au premier contrôle activé par UI Automation |
| Erreur au démarrage avec `--start-minimized` | Réglages illisibles : la fenêtre s'ouvre malgré l'option |
| Notification au premier masquage | Fermeture par `WindowPattern.Close`, captures de l'angle de l'écran à 0,7, 2 et 3,5 s. À 2 s, la bulle « PowerPlanSync reste ouvert », source `power-plan-sync.exe` ([capture](window-lifecycle/split-20261101/hidden-notice.png)). Au même moment, l'Explorateur crée l'émetteur `NotifyIconGeneratedAumid_…` dans `wpndatabase.db` (lecture limitée aux émetteurs récents). La bulle n'est pas gardée dans l'historique. UI Automation ne voit pas la bulle |
| Masquages suivants | Réouverture par un clic sur l'icône, puis par **Ouvrir PowerPlanSync**, chaque fois suivie d'une fermeture : aucune bulle sur les captures |

La source affichée est `power-plan-sync.exe` : l'exécutable n'a pas de ressource de version
(`FileDescription` vide), que Windows utiliserait comme nom.

### Modifier et messages intégrés (T080)

| Essai | Résultat |
| --- | --- |
| **Modifier Témoin** | Dialogue « Modifier Témoin » dans le processus de fenêtre, rempli : chemin, **Nom affiché** « Témoin », **Plan pendant l'exécution** « Haute performance (simulation) », **Annuler**, **Enregistrer** |
| Choix d'un autre plan, **Enregistrer** | `UpdateRule` vers le processus de suivi ; `config.json` passe au plan 1, `config.backup.json` est écrit ; `FinishEditorSave` ferme le dialogue ; la ligne devient « plan Équilibré (simulation) ». La liste du sélecteur ne s'ouvre pas par `ExpandCollapsePattern`. Elle s'ouvre par la touche Espace, puis `SelectionItemPattern.Select` choisit l'élément |
| **Modifier**, enregistrement en échec | Fichier rendu illisible avant **Enregistrer** : le dialogue reste ouvert, sans message. L'erreur n'apparaît que dans la page, presque cachée sous le dialogue. **Défaut ouvert : #51**. **Annuler** ferme le dialogue |
| Message d'erreur bloquante | Après les échecs ci-dessus : « La configuration ou le journal ne peut pas être lu ou enregistré… », **Réessayer**. Fichier rétabli, puis **Réessayer** : message retiré, « Automatisation en attente » |
| Message d'une action refusée | **Démarrer avec Windows** dans **Réglages** : « Le démarrage Windows est désactivé en démonstration. », affiché dans **Réglages** et **Logiciels**. La bascule reste désactivée et aucune entrée `Run` n'est créée |
| Réglages illisibles | Au démarrage : « Les réglages sont illisibles… », **Ouvrir le dossier des données**, **Relire les réglages**, **Ouvrir le guide** ; fichier inchangé. Fichier rétabli, puis **Relire les réglages** : contrôle repris, règle affichée |
| Contrôle indisponible | `demo.lock` tenu par un autre processus : « Cette démonstration est déjà ouverte dans ce dossier. », **Réessayer**. Verrou libéré, puis **Réessayer** : contrôle repris. Le statut dit « une autre session gère les plans », texte du vrai mode. Le verrou global du vrai mode a été vérifié le 31 octobre |
| Plan modifié dans Windows, vrai mode | Règle pour `demo_target.exe` vers Utilisation normale. Le témoin passe le plan à Utilisation normale en moins d'une seconde. `powercfg /setactive` Économie d'énergie, puis message « Plan modifié dans Windows. Le plan Économie d'énergie a été choisi dans Windows pendant le cycle… » et statut « Automatisation suspendue, plan choisi dans Windows » ; le plan reste celui choisi. **Reprendre l'automatisation** : retour à Utilisation normale en 0,2 s, message retiré. Témoin arrêté : retour à Haute performance. **Quitter PowerPlanSync** (menu) : code 0, aucun processus restant |
| Refus de Windows, retour échoué en quittant, arrêt du coordinateur, sur batterie | **Non exécutés** : la démonstration n'échoue jamais un changement de plan. Provoquer un refus en vrai mode demanderait d'altérer les plans de la machine. Le coordinateur démarre toujours ici, et ce PC n'a pas de batterie. Couverts par les tests de `tests/presentation.rs` et `src/interface/messages.rs` |
| **Ouvrir le dossier des données**, **Ouvrir le guide**, **Ouvrir les options d'alimentation** | **Non exécutés** : ils ouvrent l'Explorateur, le navigateur ou les Paramètres de l'utilisateur |

### Incident : Quitter sans effet (#52)

Une fois, **Quitter PowerPlanSync** (menu, fenêtre ouverte, après la suite d'essais ci-dessus) n'a
rien arrêté. Le processus de fenêtre est resté ouvert avec l'état d'avant, et aucune ligne n'a été
ajoutée au journal. Ensuite, un second **Quitter**, **Mettre en pause** du menu et de la fenêtre
sont restés sans effet ; le menu s'ouvrait encore. Les threads attendaient tous, sans CPU. Le
lancement suivant, fait avant de le constater, a tourné en même temps que lui pendant deux minutes,
avant `Stop-Process`. Non reproduit : deux rejeux complets de la même suite et six autres arrêts
par le menu, dont un en vrai mode, ont quitté en moins de 5 s.

**Cause.** Le processus de suivi s'arrêtait par `PostQuitMessage`, puis ignorait tout événement.
Or `UiCommand::Quit` peut être traité pendant la boucle modale du menu de l'icône, qui distribue
`WM_WAKE`, et cette boucle perd `WM_QUIT`. Un essai sur une fenêtre et un menu propres au test le
montre : `PostQuitMessage` appelé pendant `TrackPopupMenu` laisse le menu ouvert, et la boucle
principale ne reçoit jamais `WM_QUIT`. Il ne reste alors qu'un processus qui ouvre son menu et ne
fait plus rien. Le déclencheur de l'incident n'est pas établi : rejoué contre une fausse icône,
`tray-act.ps1` ferme le menu avant d'envoyer `WM_COMMAND`, 3 fois sur 3.

**Correction.** L'arrêt ne passe plus par `WM_QUIT`. La boucle principale s'arrête dès que le suivi
est fini. `EndMenu` ferme un menu ouvert, et une minuterie réveille la boucle principale après une
boucle modale. Deux tests de `src/tracker.rs` simulent une boucle imbriquée qui perd `WM_QUIT`,
ouverte par un message posté ou par un message envoyé d'un autre thread. Le premier échoue avant
la correction, le second sans la minuterie ; les deux passent après. Essai réel, binaires release avant et après la correction, `--gpui --demo` avec un
dossier isolé, fenêtre ouverte, sous le verrou des essais. Le menu est ouvert par `WM_RBUTTONUP`,
puis `WM_COMMAND` **Quitter PowerPlanSync** est posté sans fermer le menu :

| Binaire | Résultat |
| --- | --- |
| Avant | Processus de suivi et de fenêtre encore là après 5 s, menu ouvert. Après Échap, un second **Quitter** par `tray-act.ps1` reste sans effet : les symptômes de l'incident. Arrêtés par `Stop-Process` |
| Après | 3 fois sur 3 : arrêt en moins de 5 s, menu fermé, aucun processus de fenêtre restant |
| Après, menu fermé avant `WM_COMMAND` | 2 fois sur 2 : arrêt en moins de 5 s |

Plan initial relu avant et après chaque série, inchangé.

`cargo test --locked --all-targets` passe (fenêtres GPUI réelles comprises), lancé pendant la
session, sous le même verrou.

## Consommation avec l'identité Aiguillage (T090)

Date : 22 décembre 2026, machine de référence. Binaire release du commit de T088, SHA-256
`804317F06FD7DAD07C25DCBAFFBD55DF3DC766D19C043DC57A5E0B9E277070AB`, échelle 125 %, thème sombre.
`scripts/measure-window-states.ps1 -DurationSeconds 60`, `--demo`, dossier neuf, 10 s de
stabilisation. Le plan Windows était identique avant et après. Données dans
[performance/aiguillage-20261222/](performance/aiguillage-20261222/).

| État | Mesure | Rappel du 31 octobre | Budget |
| --- | ---: | ---: | ---: |
| Fenêtre fermée | **2,7 Mio**, 0 % de CPU, 190 → 188 handles, aucun processus de fenêtre | 2,8 Mio | 40 Mio |
| Fenêtre ouverte, suivi + fenêtre | 2,9 + 92,5 = **95,4 Mio** (somme des maxima) | 95,1 Mio | 100 Mio |
| Fenêtre ouverte, CPU du processus de fenêtre | 0,0995 % en moyenne | 0,071 et 0,095 % | aucun (0,1 % pour le suivi) |

Le CPU de la fenêtre n'est pas régulier : 0,92 s des 0,97 s relevées tombent entre la 32ᵉ et la 48ᵉ
seconde, et le reste du temps il est nul ou presque. Une fenêtre au repos ne redessine donc pas. La
cause de cette rafale n'a pas été relevée ; un pointeur passé sur la fenêtre en donnerait une semblable.

**Limites.** Mesure de 60 s sur « Pour commencer », sans les vingt règles : la campagne de 30 minutes
de SC-004 (T039) reste à faire. Autre relevé ponctuel du même jour, page **Logiciels** remplie :
93,1 Mio pour la fenêtre et 3,0 Mio pour le suivi, soit 96,1 Mio.

## Contrôles réels du 22 décembre 2026 (T048, T070, T080)

Machine de référence, données isolées, application pilotée par UI Automation et `SendInput`. Chaque
réglage de Windows a été rétabli et relu après l'essai. Les autres contrôles du jour sont dans
[installed-games.md](installed-games.md), [us2.md](us2.md) et [us3.md](us3.md).

| Essai | Résultat |
| --- | --- |
| « Effets d'animation » désactivé | Ouverture du dialogue **Ajouter un logiciel** à la souris, binaire debug, mouvement ralenti huit fois, une capture toutes les 170 ms environ. Effets activés, l'image change jusqu'à 700 ms. Effets désactivés, la capture à 172 ms est déjà l'image finale |
| Réouverture depuis l'icône | Fenêtre fermée, puis clic simulé sur l'icône : la fenêtre se rouvre, quatre fois sur quatre. Elle reste derrière la fenêtre active, car un clic simulé ne donne pas le droit au premier plan. L'essai a révélé un défaut du focus dans ce cas, corrigé par #95 |
| **Démarrer avec Windows** | Activé, puis désactivé dans **Réglages** : l'entrée `Run` apparaît avec `--start-minimized`, puis disparaît. L'entrée de l'utilisateur, retirée pour l'essai, est rétablie à l'identique |
| **Démarrer avec Windows** avec `--data-dir` | Refusé avec un message, aucune entrée créée |
| **Ouvrir le dossier des données** | L'Explorateur s'ouvre sur le dossier de l'essai |
| **Ouvrir le guide** | Le guide s'ouvre dans le navigateur |
| **Ouvrir les options d'alimentation** | Vu dans le message de retour échoué, pas activé ce jour-là. Essayé le 23 décembre, ci-dessous |

## Paquet et corrections du 23 décembre 2026 (T044, T080, T103)

`scripts/build-release.ps1` puis `scripts/package-portable.ps1`, sur `9f49aed`. Le script d'assemblage a
contrôlé les notices et l'absence de chemin de construction. Archive de 5 993 002 octets, SHA-256
`73184198799f31db6b84c04c0d4e783a16caf198a8babb2742f4be18b665b062`. Après extraction, les sept fichiers du
manifeste ont l'empreinte annoncée. L'archive n'est pas publiée.

Le programme extrait de l'archive a été essayé en mode réel, avec le témoin et des données isolées. Le plan
initial, Utilisation normale, a été relu après chaque essai.

| Essai | Résultat |
| --- | --- |
| **Ouvrir les options d'alimentation** (T103) | Dans le message de retour échoué en quittant, Entrée ouvre « Options d'alimentation » du Panneau de configuration : les quatre plans du PC y sont, le plan actif coché |
| Retour échoué, puis **Mettre en pause**, puis **Réessayer** (T101) | Un dossier occupe la place de `recovery.json`. **Quitter** laisse l'application ouverte avec le message. Après la pause et la remise du journal, **Réessayer** rétablit le plan de retour et l'application reste ouverte, en pause |
| Arrêt forcé, relance avec le témoin toujours ouvert (T105) | Pendant 14 s, relevé toutes les 100 ms : le plan cible ne change jamais. Le retour suit la fermeture du témoin |
| Journal illisible, second lancement (T112) | Le second processus se termine et la fenêtre du premier revient. Le journal reste identique |
| Plan changé dans Windows, sans contrôle (T111) | La fenêtre ouverte affiche le nouveau plan |

T110 n'est couvert que par les tests : ce PC fixe n'a pas de batterie. T113 aussi, car la pause efface
l'avertissement de démarrage de l'essai.

## Mise à jour réelle du 24 décembre 2026 (T122)

La version 0.1.0 est publiée depuis `d1bc4d2` par le workflow **Publication**. L'archive téléchargée sans
compte pèse 6 042 209 octets et son SHA-256 est celui annoncé :
`da024bf4a3979ef8acf64c3421a6b74b469045f0178cb19a953ab1590168fde6`.

L'essai part d'un paquet 0.0.9 construit localement avec le même code, dossier d'installation et données
isolés, automatisation en pause. Il se met à jour vers la version publiée, par le réseau.

| Essai | Résultat |
| --- | --- |
| Recherche et téléchargement | Paquet prêt une minute environ après le lancement |
| Témoin suivi ouvert, en pause | 45 s après la préparation, la version 0.0.9 tourne toujours, avec le même PID |
| Témoin fermé | Version 0.1.0 installée et lancée 15 s plus tard (relecture toutes les 30 s) |
| Après l'installation | Ancien processus terminé ; fichiers `.old` et paquet téléchargé retirés dans la minute ; règle, pause et automatisation conservées |
| Nouvelle version qui s'arrête en erreur | La version 0.0.9 revient, avec le même exécutable, et repart. `update.json` refuse 0.1.0, le journal donne la cause, et rien n'est retenté 75 s plus tard |

L'entrée de démarrage avec Windows, relue avant et après, n'a pas changé ; elle visait une autre copie. Le
chemin de l'exécutable reste le même après une mise à jour. Le plan actif n'a pas changé.

**Limites.** Pour le retour arrière, une variante locale de la version 0.0.9 passe une option inconnue au
premier lancement de la version publiée, qui s'arrête alors en erreur. Le reste du code est celui publié.
Une entrée de démarrage active qui vise la copie mise à jour n'a pas été essayée : sa conservation se
déduit du chemin inchangé.
