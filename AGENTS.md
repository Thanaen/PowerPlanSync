# Instructions du projet

Lire `.specify/memory/constitution.md` avant tout travail produit. La conception canonique est
dans `.specify` et `specs` ; la fonctionnalité active est `specs/001-app-power-profiles`. Ne pas
créer un second plan produit ailleurs. `.specify/feature.json` est local et absent d'un clone
neuf : dans ce cas, définir `SPECIFY_FEATURE_DIRECTORY=specs/001-app-power-profiles` avant les
scripts spec-kit.

Utiliser les skills `speckit-*` de `.agents/skills` pour la conception et sa suite. Claude Code
ne liste pas ce dossier : y ouvrir le `SKILL.md` voulu. Ces skills, `.specify/scripts/` et
`.specify/templates/` sont générés par Spec Kit. Ne pas les modifier à la main : un fichier
modifié bloque ou manque la mise à jour suivante. Suivre l'ordre de `specs/001-app-power-profiles/tasks.md`.

Avant de pousser, passer `cargo fmt --check`, Clippy et les tests. Sous Linux, où une partie du
code n'est pas compilée, utiliser :

- `cargo clippy --locked --all-targets --target x86_64-pc-windows-msvc -- -D warnings`
- `cargo clippy --locked --all-targets --features screenshots -- -D warnings`
- `cargo test --locked --lib`

Après une modification du comportement ou de l'interface, suivre `.agents/skills/verify/SKILL.md`
sur un Windows réel. Sans Windows, noter ce contrôle « non exécuté » dans la PR.

Ne jamais lancer Battlefield pour les essais : utiliser l'exécutable témoin `demo_target`.
Sérialiser les essais qui changent le plan d'alimentation réel et restaurer le plan initial du PC
dans un bloc de nettoyage vérifié. Ne pas présenter une cible de mesure comme une valeur mesurée.

Les titres de commits et de PR suivent Conventional Commits avec un scope (`app`, `interface`,
`windows`, `docs`, `ci`…). La description d'une PR décrit le changement.
