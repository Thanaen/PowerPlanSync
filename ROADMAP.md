# Feuille de route

Cette feuille de route pilote la routine qui termine le développement de PowerPlanSync,
puis assure sa maintenance. Seule la routine modifie ce fichier.
Elle ne remplace pas la conception : le plan produit reste dans
`specs/001-app-power-profiles/` et l'ordre des tâches dans `tasks.md`.

## Cap

Livrer une v1 portable pour Windows 11, avec une interface GPUI conforme à la conception
approuvée, validée sur un Windows réel avec l'exécutable témoin, puis la maintenir.

## Règles

- Ne jamais pousser sur `main`. Une seule PR de la routine à la fois, sur la branche
  `claude/project-thread-rmf7v6`, repartie de `main` après chaque merge, puis enchaîner
  l'élément suivant.
- Dépôt public (consigne du 26 octobre 2026) : titres de commits et de PR en Conventional
  Commits avec un scope (`app`, `interface`, `windows`, `docs`, `ci`, `site`, `build`…). La
  description d'une PR décrit directement le changement, sobrement. Aucune attribution : ni
  ligne « Requested by », ni marqueur, ni lien vers du contenu privé dans les PR, ni trailer
  dans les commits. Chaque PR porte `Closes #N` (ou `Part of #N`), est assignée à @Thanaen,
  avec label et jalon v1.
- Notes de version : toute PR `feat(app)`, `fix(app)`, `perf(app)`, `feat(interface)` ou `fix(interface)` ajoute
  `changes/<sujet>.md` avec une ligne `fr:` et une ligne `en:` (voir `changes/README.md`). Les
  notes de version excluent les commits du site.
- Valider en local avant chaque push : `cargo fmt --check`,
  `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`, puis
  sous Linux (`libfontconfig-dev`, `mesa-vulkan-drivers`)
  `cargo clippy --locked --all-targets --features screenshots -- -D warnings` et
  `cargo test --locked --lib`. Les tests propres à Windows tournent dans la CI Windows (#7). Les
  captures se rendent sous Linux avec `cargo run --features screenshots --bin screenshots`.
- Merger soi-même (squash, titre Conventional Commits) seulement si les trois conditions
  sont réunies : la dernière revue de `pullfrog[bot]` sur le SHA de tête est APPROVED,
  ou COMMENTED avec « No new issues found », toute la CI est verte, aucun conflit. Jamais si
  Clément a demandé des changements ou écrit d'attendre. Si le budget GitHub Actions est
  épuisé, un agent relecteur dédié et la validation locale les remplacent.
- PR Dependabot (mensuelles) : menées au vert puis mergées avec la même règle, une par une.
- Performance : un jour sur deux (jours pairs), le premier élément neuf est un chantier perf sur
  un secteur de la section « Passages performance », mesuré avant et après, documenté dans
  `docs/perf/`. Un gain sous 20 % ne justifie pas de changer le code.
- Autonomie : la routine tranche les choix réversibles (design, libellés, priorités, règles de
  la routine) et ne laisse à Clément que ce qui exige son PC ou son compte.
- Interface : chaque décision de design ou de libellé passe par Designer
  (`design:design-critique`), UX Writer (`design:ux-copy`) et Screenshot reviewer, jusqu'à leur
  accord. La référence visuelle est l'identité « Aiguillage » (tâches T082 à T100 de
  `tasks.md`). Chaque changement d'UI met à jour les captures et les maquettes dans le même cycle.
- Issues, labels (`bug`, `enhancement`, `documentation`, `performance`), jalon et epics se
  mettent à jour en temps réel.
- Ne jamais lancer Battlefield. Ne jamais toucher aux PR des autres fils.
- Rythme : deux passages par jour, à 8 h 47 et 20 h 47, heure de Paris, soit la moitié de
  l'intensité des routines voisines (consigne du 21 décembre 2026). Seul Clément change ce rythme.

## Priorités

### 1. Bugs ouverts

- [x] Réglages illisibles : l'instance garde le contrôle unique et rouvre sa fenêtre au second lancement (#32, [#41](https://github.com/Thanaen/PowerPlanSync/pull/41)).
- [x] Fenêtre : une fermeture demandée juste après l'ouverture reste ignorée une vingtaine de secondes (#59, [#84](https://github.com/Thanaen/PowerPlanSync/pull/84)).

### 2. Fonctionnalités

- [ ] Migrer l'interface de Slint vers GPUI (#5). La conception est synchronisée
      ([#4](https://github.com/Thanaen/PowerPlanSync/pull/4)). La migration est planifiée
      ([#10](https://github.com/Thanaen/PowerPlanSync/pull/10)). La routine enchaîne les tâches
      T046 à T072 dans l'ordre de `tasks.md`. T048 et T070 se font sur un Windows réel.
- [ ] Adopter l'identité « Aiguillage » et l'ajout des jeux installés : tâches T082 à T099
      faites (#85, #86, [#89](https://github.com/Thanaen/PowerPlanSync/pull/89),
      [#92](https://github.com/Thanaen/PowerPlanSync/pull/92)) ; reste T100 sur un Windows réel.
- [x] Notes de version par PR et mises à jour Dependabot mensuelles ([#78](https://github.com/Thanaen/PowerPlanSync/pull/78)).
- [ ] Passer à `windows` 0.101 quand GPUI le permet (#97).
- [x] Ajouter une CI Windows : formatage, Clippy, tests ([#11](https://github.com/Thanaen/PowerPlanSync/pull/11)).

### 3. Tâches qui attendent Clément

- [x] Relire et merger la synchronisation de la conception GPUI ([#4](https://github.com/Thanaen/PowerPlanSync/pull/4)).
- [x] Budget GitHub Actions rétabli le 26 octobre 2026 : Pullfrog et la CI tournent de nouveau.
- [x] Jalon v1 créé.
- [ ] Valider la v1 sur un Windows réel (#6).
- [x] Choisir la licence : MIT ([#60](https://github.com/Thanaen/PowerPlanSync/pull/60)).
- [ ] Préparer la livraison (#8).

### 4. Passages performance

Un secteur par chantier, mesuré avant et après ; résultats dans `docs/perf/`.

- [ ] Démarrage
- [ ] Ouverture de la fenêtre : 234,5 ms en médiane au 31 octobre ; banc et ventilation à faire sur un Windows réel (#125, [docs/perf/ouverture-fenetre.md](docs/perf/ouverture-fenetre.md)).
- [x] Détection des jeux lancés : liste des processus 22 fois plus rapide, tour de suivi de 6,0 à 0,85 ms ([docs/perf/detection-jeux.md](docs/perf/detection-jeux.md), [#120](https://github.com/Thanaen/PowerPlanSync/pull/120)) ; campagne SC-004 à refaire sur Windows réel.
- [x] Bascule de plan d'alimentation : activation 590 ms en médiane, retour 3 724 ms, limités par le sondage d'une seconde et la grâce de trois secondes ; code inchangé ([docs/perf/bascule-plan.md](docs/perf/bascule-plan.md), [#128](https://github.com/Thanaen/PowerPlanSync/pull/128)).
- [ ] Mémoire au repos : suivi à 4 Mio, fenêtre ouverte à 98 Mio sur 100 ; répartition à mesurer sur un Windows réel (#108, [docs/perf/memoire-repos.md](docs/perf/memoire-repos.md)).
- [ ] Réveils du processeur au repos : suivi à 0,027 % de la machine, 0,0002 % en pause ; réveils à compter sur un Windows réel (#133, [docs/perf/reveils-repos.md](docs/perf/reveils-repos.md)).
- [x] Taille de l'exe : 15,1 Mo, LTO au mieux −14,9 %, profil inchangé ([docs/perf/taille-exe.md](docs/perf/taille-exe.md), [#100](https://github.com/Thanaen/PowerPlanSync/pull/100)).

## Journal

| Date | PR | Résultat |
| --- | --- | --- |
| 2026-10-25 | [#9](https://github.com/Thanaen/PowerPlanSync/pull/9) | Feuille de route créée, issues #5 à #8 ouvertes. |
| 2026-10-25 | [#4](https://github.com/Thanaen/PowerPlanSync/pull/4) | Conception GPUI synchronisée (fil de la refonte GPUI). |
| 2026-10-25 | [#11](https://github.com/Thanaen/PowerPlanSync/pull/11) | CI Windows ajoutée ; règles de merge et d'autonomie mises à jour. |
| 2026-10-25 | [#10](https://github.com/Thanaen/PowerPlanSync/pull/10) | Migration GPUI planifiée (fil de la refonte GPUI). |
| 2026-10-25 | [#12](https://github.com/Thanaen/PowerPlanSync/pull/12) | T046 : dépendances GPUI épinglées. |
| 2026-10-26 | [#13](https://github.com/Thanaen/PowerPlanSync/pull/13) | T047 : sonde GPUI, compilée ; essais réels en T048. |
| 2026-10-26 | [#14](https://github.com/Thanaen/PowerPlanSync/pull/14) | T050 : présentation sans type graphique, libellés du contrat, tests. |
| 2026-10-26 | [#15](https://github.com/Thanaen/PowerPlanSync/pull/15) | T052 : jetons de mouvement et réglage « Effets d'animation ». |
| 2026-10-26 | [#16](https://github.com/Thanaen/PowerPlanSync/pull/16) | T051 : thème WorkTime One, écarts, couleurs de l'icône et contraste élevé, polices IBM Plex. |
| 2026-10-26 | [#17](https://github.com/Thanaen/PowerPlanSync/pull/17) | T055 : icône de notification, infobulle, menu natif et notification du premier masquage. |
| 2026-10-26 | [#18](https://github.com/Thanaen/PowerPlanSync/pull/18) | T053 : boutons, Switch, badges, liste de plans, messages, touches, champ texte et pictogrammes Lucide. |
| 2026-10-26 | [#19](https://github.com/Thanaen/PowerPlanSync/pull/19) | T054 : fenêtre GPUI, barre de titre, barre latérale, barre d'état et fenêtre étroite. |
| 2026-10-26 | [#20](https://github.com/Thanaen/PowerPlanSync/pull/20) | T056 : interface GPUI derrière `--gpui`, vue « Contrôle indisponible » ; T012 constatée terminée. |
| 2026-10-27 | [#21](https://github.com/Thanaen/PowerPlanSync/pull/21) | T057 : crate compilable sous Linux, binaire `screenshots` et captures comparées aux maquettes. |
| 2026-10-28 | [#22](https://github.com/Thanaen/PowerPlanSync/pull/22) | T058 : page **Logiciels** (en-tête, actions, liste) et maquette `Unavailable.png`. |
| 2026-10-28 | [#23](https://github.com/Thanaen/PowerPlanSync/pull/23) | T059 : dialogues **Ajouter un logiciel** et **Modifier**, Ctrl+N, sélecteur de fichier sur thread STA. |
| 2026-10-29 | [#24](https://github.com/Thanaen/PowerPlanSync/pull/24) | T060 : « Pour commencer » en trois étapes, aucun changement Windows avant l'activation. |
| 2026-10-29 | [#25](https://github.com/Thanaen/PowerPlanSync/pull/25) | T061 : commande **Relire les réglages**, sans changement de plan ni réécriture du fichier. |
| 2026-10-30 | [#26](https://github.com/Thanaen/PowerPlanSync/pull/26) | T062 : messages intégrés (plan choisi dans Windows, refus, retour échoué en quittant, réglages illisibles), sans dialogue. |
| 2026-10-30 | [#27](https://github.com/Thanaen/PowerPlanSync/pull/27) | T063 : Ctrl+Alt+P suit le bouton **Mettre en pause** ou **Reprendre**, menu de l'icône grisé sans contrôle. |
| 2026-10-31 | [#28](https://github.com/Thanaen/PowerPlanSync/pull/28) | T064 : **Supprimer** sans confirmation avec **Annuler** (Ctrl+Z), annonce des déplacements, focus passé à la flèche opposée. |
| 2026-10-31 | [#41](https://github.com/Thanaen/PowerPlanSync/pull/41) | #32 : des réglages illisibles gardent le contrôle unique et l'écoute d'ouverture ; la relecture les reprend sans les relâcher. |
| 2026-11-01 | [#43](https://github.com/Thanaen/PowerPlanSync/pull/43) | T065 (début) : page **Réglages** GPUI, plan de retour enregistré dès son choix, réglage refusé expliqué sur la page, aucune valeur non lue montrée sans contrôle. |
| 2026-11-01 | [#45](https://github.com/Thanaen/PowerPlanSync/pull/45) | T065 (fin) : page **Aide et limites**, **Voir les licences** et **Ouvrir le guide** (autre fil). |
| 2026-11-01 | [#46](https://github.com/Thanaen/PowerPlanSync/pull/46) | T066 : palette de commandes (autre fil). |
| 2026-11-01 | [#47](https://github.com/Thanaen/PowerPlanSync/pull/47) | T068 : texte agrandi, contraste et échelles (autre fil). |
| 2026-11-01 | [#49](https://github.com/Thanaen/PowerPlanSync/pull/49) | T069 : les quatre transitions du contrat ; reste le jugement au ressenti sur Windows réel (autre fil). |
| 2026-11-01 | [#50](https://github.com/Thanaen/PowerPlanSync/pull/50) | T043 : audit des droits, du réseau et des données (autre fil). |
| 2026-11-01 | [#53](https://github.com/Thanaen/PowerPlanSync/pull/53) | T078 et T080 : réouverture sur erreur et **Modifier** à travers les deux processus (autre fil). |
| 2026-11-01 | [#54](https://github.com/Thanaen/PowerPlanSync/pull/54) | Un enregistrement en échec s'explique dans le dialogue (autre fil). |
| 2026-11-01 | [#55](https://github.com/Thanaen/PowerPlanSync/pull/55) | Le processus de suivi s'arrête sans dépendre de `WM_QUIT` (#52, autre fil). |
| 2026-11-01 | [#56](https://github.com/Thanaen/PowerPlanSync/pull/56) | T067 : accessibilité complète de l'interface GPUI (autre fil). |
| 2026-11-01 | [#57](https://github.com/Thanaen/PowerPlanSync/pull/57) | Glissement de la pastille des interrupteurs au pointeur (autre fil). |
| 2026-11-01 | [#58](https://github.com/Thanaen/PowerPlanSync/pull/58) | T071 : GPUI devient l'interface par défaut, Slint est retiré (autre fil). |
| 2026-11-01 | [#60](https://github.com/Thanaen/PowerPlanSync/pull/60) | Licence MIT ; dépendances compatibles (autre fil). |
| 2026-11-01 | [#61](https://github.com/Thanaen/PowerPlanSync/pull/61) | « Application ouverte » liste chaque logiciel une seule fois (autre fil). |
| 2026-11-01 | [#62](https://github.com/Thanaen/PowerPlanSync/pull/62) | Test du signal de réouverture isolé d'une instance lancée (autre fil). |
| 2026-11-01 | [#63](https://github.com/Thanaen/PowerPlanSync/pull/63) | T072 : le guide GPUI remplace le guide Slint de `docs/`, avec la section « Réglages illisibles » visée par **Ouvrir le guide**. |
| 2026-11-02 | [#64](https://github.com/Thanaen/PowerPlanSync/pull/64) | T044 (partie) : binaire release construit sans les chemins de la machine de construction, paquet qui refuse un binaire qui en contient encore. |
| 2026-11-02 | [#65](https://github.com/Thanaen/PowerPlanSync/pull/65) | T044 (partie) : textes MIT amont de `pulp-wasm-simd-flag`, `seahash` et `taffy` ajoutés aux notices. |
| 2026-11-03 | [#66](https://github.com/Thanaen/PowerPlanSync/pull/66) | T044 (partie) : guide d'installation et de retrait du paquet portable ; le `README.md` du dépôt ne le dit plus en pause ni privé. |
| 2026-11-03 | [#67](https://github.com/Thanaen/PowerPlanSync/pull/67) | Après un retour échoué, le logiciel dont le plan reste actif porte « Appliqué » au lieu de « Ouvert » ou d'aucune pastille. |
| 2026-11-04 | [#68](https://github.com/Thanaen/PowerPlanSync/pull/68) | Les refus de « Démarrer avec Windows » (dossier personnalisé, démonstration) nomment l'option telle qu'elle s'affiche. |
| 2026-11-04 | [#69](https://github.com/Thanaen/PowerPlanSync/pull/69) | Les messages de vérification et d'échec du démarrage nomment « Démarrer avec Windows » et disent comment rétablir l'accord avec Windows. |
| 2026-11-05 | [#70](https://github.com/Thanaen/PowerPlanSync/pull/70) | Captures étroites de Réglages avec un refus et sans contrôle. |
| 2026-11-05 | [#71](https://github.com/Thanaen/PowerPlanSync/pull/71) | Un chemin `\\?\UNC\` raccourci garde son serveur et son partage. |
| 2026-11-06 | [#72](https://github.com/Thanaen/PowerPlanSync/pull/72) | Tests de Bientôt restants : entrée au-dessus du contenu avant l'opacité, courbe linéaire, `Entering::apply`. |
| 2026-12-21 | [#73](https://github.com/Thanaen/PowerPlanSync/pull/73) | Spec Kit 1.4.5 (autre fil). |
| 2026-12-21 | [#74](https://github.com/Thanaen/PowerPlanSync/pull/74) | Instructions des agents et skill `verify` (autre fil). |
| 2026-12-21 | [#75](https://github.com/Thanaen/PowerPlanSync/pull/75) | Intégration Claude de Spec Kit (autre fil). |
| 2026-12-21 | [#76](https://github.com/Thanaen/PowerPlanSync/pull/76) | Conception de l'identité « Aiguillage » et de l'ajout des jeux installés, tâches T082 à T100 (autre fil). |
| 2026-12-22 | [#78](https://github.com/Thanaen/PowerPlanSync/pull/78) | Fichiers `changes/` exigés par la CI, assemblage des notes de version, Dependabot mensuel ; règles alignées sur la routine. |
| 2026-12-22 | [#84](https://github.com/Thanaen/PowerPlanSync/pull/84) | Une fermeture demandée juste après l'ouverture est prise en compte (#59, autre fil). |
| 2026-12-22 | [#87](https://github.com/Thanaen/PowerPlanSync/pull/87) | Lecture des jeux installés des lanceurs (autre fil). |
| 2026-12-22 | [#88](https://github.com/Thanaen/PowerPlanSync/pull/88) | Préparation de l'ajout des jeux installés (autre fil). |
| 2026-12-22 | [#89](https://github.com/Thanaen/PowerPlanSync/pull/89) | Identité « Aiguillage » et schéma du trajet (autre fil). |
| 2026-12-22 | [#90](https://github.com/Thanaen/PowerPlanSync/pull/90) | Icône de PowerPlanSync (autre fil). |
| 2026-12-22 | [#91](https://github.com/Thanaen/PowerPlanSync/pull/91) | Onglets et nom du plan lisibles à 200 % (autre fil). |
| 2026-12-22 | [#92](https://github.com/Thanaen/PowerPlanSync/pull/92) | Choix parmi les jeux installés (autre fil). |
| 2026-12-22 | [#93](https://github.com/Thanaen/PowerPlanSync/pull/93) | Guide de l'ajout de jeux et premiers contrôles (autre fil). |
| 2026-12-22 | [#94](https://github.com/Thanaen/PowerPlanSync/pull/94) | Test : un logiciel déplacé garde son plan (autre fil). |
| 2026-12-22 | [#95](https://github.com/Thanaen/PowerPlanSync/pull/95) | Contrôles annoncés d'une fenêtre ouverte derrière une autre (autre fil). |
| 2026-12-22 | [#96](https://github.com/Thanaen/PowerPlanSync/pull/96) | Rouge réservé à une automatisation arrêtée (autre fil). |
| 2026-12-22 | [#82](https://github.com/Thanaen/PowerPlanSync/pull/82) | Dependabot : anyhow 1.0.105. |
| 2026-12-22 | [#83](https://github.com/Thanaen/PowerPlanSync/pull/83) | Dependabot : serde 1.0.230. |
| 2026-12-22 | [#81](https://github.com/Thanaen/PowerPlanSync/pull/81) | Dependabot : serde_json 1.0.157. |
| 2026-12-22 | [#80](https://github.com/Thanaen/PowerPlanSync/pull/80) | Dependabot : tray-icon 0.28, gestionnaire de menu passé dans un `Arc`. |
| 2026-12-22 | [#79](https://github.com/Thanaen/PowerPlanSync/pull/79) | Dependabot : `windows` 0.101 fermée, migration de code suivie dans #97. |
| 2026-12-22 | [#99](https://github.com/Thanaen/PowerPlanSync/pull/99) | Défilement jusqu'au contrôle atteint au clavier (autre fil). |
| 2026-12-22 | [#101](https://github.com/Thanaen/PowerPlanSync/pull/101) | Aucun cycle sans plan de retour installé (autre fil). |
| 2026-12-22 | [#102](https://github.com/Thanaen/PowerPlanSync/pull/102) | Notices régénérées, paquet refusé si elles sont périmées (autre fil). |
| 2026-12-22 | [#103](https://github.com/Thanaen/PowerPlanSync/pull/103) | Cent cycles décalés et essais réels du 22 décembre (autre fil). |
| 2026-12-22 | [#104](https://github.com/Thanaen/PowerPlanSync/pull/104) | Conception accordée au code, écarts restants listés (autre fil). |
| 2026-12-22 | [#105](https://github.com/Thanaen/PowerPlanSync/pull/105) | Écarts entre la conception et le code corrigés (autre fil). |
| 2026-12-23 | [#106](https://github.com/Thanaen/PowerPlanSync/pull/106) | Alimentation à jour en pause, une seule instance (autre fil). |
| 2026-12-23 | [#107](https://github.com/Thanaen/PowerPlanSync/pull/107) | Campagne finale et paquet du 23 décembre consignés (autre fil). |
| 2026-12-23 | [#100](https://github.com/Thanaen/PowerPlanSync/pull/100) | Taille de l'exe : banc Windows en CI ; LTO fat −14,9 %, sous le seuil de 20 %, profil inchangé. |
| 2026-12-24 | [#109](https://github.com/Thanaen/PowerPlanSync/pull/109) | Mémoire au repos : chiffres de la campagne du 23 décembre, répartition de la fenêtre demandée (#108). |
| 2026-12-24 | [#110](https://github.com/Thanaen/PowerPlanSync/pull/110) | Identifiants du PC retirés des preuves (autre fil). |
| 2026-12-24 | [#111](https://github.com/Thanaen/PowerPlanSync/pull/111) | Version publiée quand son numéro change (autre fil). |
| 2026-12-24 | [#112](https://github.com/Thanaen/PowerPlanSync/pull/112) | Mise à jour automatique de l'application (autre fil). |
| 2026-12-24 | [#113](https://github.com/Thanaen/PowerPlanSync/pull/113) | Version 0.1.0 et mise à jour réelle consignées (autre fil). |
| 2026-12-24 | [#114](https://github.com/Thanaen/PowerPlanSync/pull/114) | Méthode de la mémoire au repos corrigée (relevés toutes les 5 s, 60 s de chauffe, fenêtre mesurée par `-WindowState open`). |
| 2026-12-25 | [#115](https://github.com/Thanaen/PowerPlanSync/pull/115) | Informations de débogage locales allégées (autre fil). |
| 2026-12-25 | [#116](https://github.com/Thanaen/PowerPlanSync/pull/116) | CI : vérification et tests en parallèle (autre fil). |
| 2026-12-25 | [#117](https://github.com/Thanaen/PowerPlanSync/pull/117) | CI : pas de compilation pour une PR de documentation (autre fil). |
| 2026-12-25 | [#118](https://github.com/Thanaen/PowerPlanSync/pull/118) | Tests sans valeur retirés, tests lents accélérés (autre fil). |
| 2026-12-25 | [#119](https://github.com/Thanaen/PowerPlanSync/pull/119) | Captures rendues bien plus vite (autre fil). |
| 2026-12-25 | [#120](https://github.com/Thanaen/PowerPlanSync/pull/120) | Détection des jeux : liste des processus sans les threads, 5,2 → 0,23 ms (autre fil). |
| 2026-12-25 | [#121](https://github.com/Thanaen/PowerPlanSync/pull/121) | Fichiers suivis non rouverts à chaque modification (autre fil). |
| 2026-12-25 | [#122](https://github.com/Thanaen/PowerPlanSync/pull/122) | Démarrage sans attendre un partage réseau muet (autre fil). |
| 2026-12-25 | [#123](https://github.com/Thanaen/PowerPlanSync/pull/123) | Modifier s'ouvre sans attendre un partage réseau muet (autre fil). |
| 2026-12-25 | [#124](https://github.com/Thanaen/PowerPlanSync/pull/124) | Secteur « Détection des jeux lancés » documenté d'après #120. |
| 2026-12-26 | [#126](https://github.com/Thanaen/PowerPlanSync/pull/126) | Ouverture de la fenêtre : 234,5 ms en médiane (31 octobre), code inchangé, ventilation demandée (#125). |
| 2027-01-02 | [#128](https://github.com/Thanaen/PowerPlanSync/pull/128) | Bascule de plan : activation 590 ms, retour 3 724 ms en médiane ; budgets SC-002 tenus, code inchangé (#127). |
| 2027-01-02 | [#130](https://github.com/Thanaen/PowerPlanSync/pull/130) | Dependabot : actions/upload-artifact 7 dans le workflow Mesures. |
| 2027-01-02 | [#131](https://github.com/Thanaen/PowerPlanSync/pull/131) | Dependabot : tray-icon 0.29, avis de licences régénérés. |
| 2027-01-02 | [#132](https://github.com/Thanaen/PowerPlanSync/pull/132) | Précision sur la borne de 91 ms dans bascule-plan.md, journal à jour. |
| 2027-01-02 | [#134](https://github.com/Thanaen/PowerPlanSync/pull/134) | Réveils du processeur au repos documentés, comptage demandé (#133), code inchangé. |
