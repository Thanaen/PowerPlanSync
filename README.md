# PowerPlanSync

PowerPlanSync est un projet d'application Windows en Rust. Il associe un plan d'alimentation
à un logiciel et revient à un plan choisi lorsque ce logiciel se ferme.
Le premier scénario est Battlefield 6 avec Haute performance pendant le jeu et Utilisation normale après.

L'application, son moteur Rust et son interface française sont implémentés. La validation
Windows est en cours avec un petit exécutable témoin. Aucun essai ne lance Battlefield.
Les cases ouvertes du [plan de réalisation](specs/001-app-power-profiles/tasks.md)
identifient les essais restant à effectuer avant une distribution publique.

Le [guide utilisateur](docs/guide-utilisateur.md) décrit le fonctionnement actuel. La
[feuille de route](ROADMAP.md) suit les travaux restants.

## Installer et retirer

PowerPlanSync est livré en archive portable, sans programme d'installation ni service Windows.
Télécharger la [dernière version](https://github.com/Thanaen/PowerPlanSync/releases/latest),
extraire l'archive dans un dossier durable, puis ouvrir `power-plan-sync.exe`. L'application se met
ensuite à jour seule ; une option de **Réglages** l'arrête. Pour la retirer,
désactiver **Démarrer avec Windows**, choisir **Quitter**, puis supprimer le dossier extrait et,
au besoin, les données de `%LOCALAPPDATA%\PowerPlanSync`. Les étapes détaillées, dont la
vérification de l'empreinte de l'archive, sont dans
[« Ouvrir l'application »](docs/guide-utilisateur.md#ouvrir-lapplication) et
[« Retirer PowerPlanSync »](docs/guide-utilisateur.md#retirer-powerplansync).

## Utiliser l'application

Depuis une construction locale, lancer `target/release/power-plan-sync.exe`, puis suivre « Pour commencer » : **Ajouter un
logiciel** depuis **Jeux installés**, **Applications ouvertes** ou **Parcourir…** et choisir son
plan, **Confirmer le plan de retour**, puis **Activer l'automatisation**.
L'application utilise uniquement les plans déjà disponibles sur le PC.

Le premier logiciel suivi de la liste a priorité. Fermer la fenêtre conserve le suivi
dans la zone de notification. **Mettre en pause** et **Quitter** tentent le retour choisi.
Un changement manuel du plan dans Windows est conservé ; **Reprendre l'automatisation** relance
le suivi.
Le retour d'un cycle déjà commencé reste celui choisi au début de ce cycle.

Pour découvrir l'interface sans modifier Windows :

```powershell
.\target\release\power-plan-sync.exe --demo
```

Les réglages sont locaux dans `%LOCALAPPDATA%\PowerPlanSync`. La démonstration dispose
de données séparées. `--data-dir CHEMIN` choisit un autre dossier ; seul `--demo` simule
les changements. Le démarrage avec Windows est facultatif et disponible avec le dossier normal.

Les [résultats du prototype](specs/001-app-power-profiles/evidence/prototype-results.md)
contiennent les mesures, les captures et les vérifications encore ouvertes.

## Essayer les prototypes

Sur cette machine, les exécutables compilés sont dans `target/release/examples/`.

```powershell
.\target\release\examples\gpui_probe.exe
.\scripts\verify-prototypes.ps1
```

La sonde GPUI ouvre une fenêtre d'essai et ne change aucun réglage Windows.
La seconde commande vérifie les plans et les processus sans basculer de plan.
Pour une séance dédiée de bascules réelles avec restauration du plan initial :

```powershell
.\scripts\verify-prototypes.ps1 -AllowPowerSwitch -Cycles 3
```

La sonde choisit comme cible un autre plan existant, puis revient au plan actif au début du test.
Le témoin dort dix secondes. Les essais différencient son chemin, ses instances,
un fichier homonyme et un lanceur restant ouvert. Fermer la fenêtre de la sonde GPUI laisse son
icône active ; utiliser **Quitter la sonde** pour l'arrêter.

## Compiler

Installer Rust avec [rustup](https://rustup.rs/) et Visual Studio Build Tools avec la charge
de travail « Développement Desktop en C++ ». rustup ajoute `cargo` au PATH de l'utilisateur.
`rust-toolchain.toml` épingle la chaîne, rustup l'installe au premier appel dans le dépôt.

```powershell
cargo build --locked --release --bins --examples
```

`cargo run -- --demo` ouvre la démonstration. Les sondes restent des exemples séparés.

Pour publier, `scripts/build-release.ps1` construit `target/release/power-plan-sync.exe` sans les
chemins de la machine de construction, puis `scripts/package-portable.ps1` crée l'archive dans
`dist/`. Le paquet refuse un binaire qui contient encore le dossier du compte ou du dépôt.

Les contrôles du code sont `cargo test --locked --all-targets`, `cargo fmt --check` et
`cargo clippy --locked --all-targets -- -D warnings`. Le harnais
`scripts/verify-windows.ps1 -AllowPowerSwitch` vérifie cent cycles sur l'application réelle
et restaure le plan initial. Il exige PowerShell 7.5 ou plus récent et aucune instance
de PowerPlanSync déjà ouverte.

## Lire la conception

- [Spécification du produit](specs/001-app-power-profiles/spec.md).
- [Recherche, sources et décisions](specs/001-app-power-profiles/research.md).
- [Plan technique](specs/001-app-power-profiles/plan.md).
- [Tâches de réalisation](specs/001-app-power-profiles/tasks.md).
- [Parcours de validation Windows](specs/001-app-power-profiles/quickstart.md).
- [Constitution du projet](.specify/memory/constitution.md).

La conception suit GitHub spec-kit 1.4.5. Les skills officiels sont dans `.agents/skills` pour Codex
et dans `.claude/skills` pour Claude Code.
La fonctionnalité active est `specs/001-app-power-profiles`, enregistrée dans `.specify/feature.json`,
fichier local absent d'un clone neuf.

## Continuer avec Codex

Ouvrir ce projet et utiliser `$speckit-implement` pour poursuivre les tâches encore ouvertes.
Si la session ne recharge pas les nouveaux skills, rouvrir le projet. Les instructions installées
restent directement lisibles dans `.agents/skills/speckit-implement/SKILL.md`.

L'installation locale du CLI est dans `.tools/bin/specify.exe`, dossier exclu de Git.
Depuis un autre poste, installer la même version officielle avec uv.

```powershell
uv tool install specify-cli --from git+https://github.com/github/spec-kit.git@v1.4.5
specify version
```

Les modèles et skills présents suffisent à poursuivre le travail. Ne pas réinitialiser le dépôt
avec une option d'écrasement pour une simple reprise.

## Vérifier les prérequis documentaires

```powershell
.\.specify\scripts\powershell\check-prerequisites.ps1 -Json -RequireSpec -RequireTasks -IncludeTasks
```

Ce contrôle vérifie les documents disponibles. Il ne certifie ni le fonctionnement du futur
produit ni ses objectifs de performances.

## Licence

PowerPlanSync est distribué sous [licence MIT](LICENSE). Les composants tiers inclus dans
l'exécutable gardent leurs propres licences, recensées dans
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) avec leurs textes dans
[notices/THIRD_PARTY_LICENSES.txt](notices/THIRD_PARTY_LICENSES.txt). Le paquet portable livre
ces fichiers avec `LICENSE`.
