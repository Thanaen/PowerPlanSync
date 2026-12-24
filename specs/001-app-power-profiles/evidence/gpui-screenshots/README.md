# Captures GPUI hors écran

Rendues sous Linux par `src/bin/screenshots.rs` (T057), à l'échelle 2, avec lavapipe. Sous
Debian ou Ubuntu, le build demande les en-têtes de fontconfig et le rendu un pilote Vulkan :

```sh
sudo apt-get install libfontconfig-dev mesa-vulkan-drivers
cargo run --features screenshots --bin screenshots -- specs/001-app-power-profiles/evidence/gpui-screenshots
```

Régénérées le 22 décembre 2026 avec l'identité Aiguillage (T090) et les jeux installés (T100), puis recompressées sans perte. Les
captures de l'interface précédente restent dans l'historique Git. Les pages **Réglages** et **Aide**
touchées par les mises à jour (T118) l'ont été de nouveau le 24 décembre ; les autres captures sont
identiques au pixel près. Les coins sont carrés : hors écran,
aucun compositeur ne les arrondit. `widgets-dark.png` et `widgets-light.png` montrent les composants
seuls.

## Comparaison aux maquettes

Les maquettes sont dans `design/aiguillage/`. Les écarts voulus sont dans `design/README.md`.

| Capture | Maquette | Constat |
| --- | --- | --- |
| `main-light.png`, `main-dark.png` | `actif.png`, `sombre.png` | Conforme : pastilles, schéma, stations de la liste, « Ensuite » pour Blender. |
| `main-narrow.png` | `etroit.png` | Conforme : onglets sous le titre, schéma vertical, actions l'une sous l'autre. |
| `minimum-wide.png` | aucune | 840 px, la plus petite largeur du schéma horizontal : le plan actif tient en entier, le plan de Blender se termine par des points de suspension. |
| `maximized.png` | aucune | 1 920 × 1 080 : la voie va jusqu'au bord, les stations gardent leur écart. |
| `long-names.png`, `long-names-narrow.png` | `noms-longs.png` | Conforme : chaque nom trop long est coupé, sans déplacer les contrôles. |
| `waiting.png`, `waiting-dark.png`, `waiting-narrow.png` | `attente.png` | Conforme : déviation grise, station « Maintenant » sur la voie principale. |
| `waiting-aside.png` | aucune | En attente avec un autre plan que le plan de retour : Windows est hors de la voie principale. |
| `external.png`, `external-light.png`, `external-narrow.png` | `suspendu.png` | Conforme : explication sous le statut, « Choisi dans Windows », aucun retour prévu. |
| `refused.png`, `refused-light.png`, `refused-narrow.png` | aucune | La déviation est barrée d'une croix ; le message propose **Réessayer** en dernier. |
| `quit-failed.png`, `quit-failed-narrow.png` | aucune | Le message remplace le schéma : aucune suite n'est certaine. |
| `paused.png`, `battery.png` | aucune | Pause : **Reprendre** en premier. Batterie : attente et badge **Ouvert**. |
| `first-launch*.png` | `premier-lancement.png` | Conforme : trois stations et trois cartes, l'étape du moment encadrée. Variantes : prêt, plan normal absent, logiciel non suivi, clair, étroit. |
| `removed*.png` | aucune | Message de retrait avec **Annuler** ; dernier logiciel retiré : « Pour commencer » revient. |
| `settings*.png` | `reglages.png` | Conforme. Variantes : réglage refusé, contrôle indisponible, réglages illisibles, étroit. **Mises à jour** est absente de la maquette ; `settings-idle.png` montre une version prête. |
| `add-games.png`, `add-games-light.png`, `add-games-narrow.png` | `ajouter-jeux.png`, `ajouter-etroit.png` | Conforme : onglets, cases, compte et plan commun. Étroit : le dialogue occupe la fenêtre. |
| `add-games-file.png` | `ajouter-fichier.png` | Conforme : le menu des fichiers s'ouvre sous son bouton. |
| `add-games-none.png`, `add-games-searching.png` | `ajouter-aucun-jeu.png` | Conforme. La recherche en cours n'a pas de maquette. |
| `add-rule*.png` | `ajouter-application.png` | Conforme : fichier complet et **Nom affiché** sous la liste. |
| `other-file.png`, `other-file-narrow.png` | `autre-fichier.png` | Conforme : message sous la liste, **Remplacer** en action principale. |
| `other-file-minimum.png` | aucune | 360 × 420, la plus petite fenêtre : le message défile et laisse sa place à la page. |
| `edit-rule.png` | aucune | Composition précédente avec les jetons d'Aiguillage. |
| `palette*.png`, `help*.png`, `unavailable-*.png` | aucune | Composition précédente, jetons d'Aiguillage. |
| `demo.png`, `demo-light.png` | aucune | Badge **Démo** à côté du nom, message **Démonstration** sous le schéma. |
| `keyboard-row.png`, `keyboard-row-light.png` | aucune | Ligne focalisée au clavier : anneau de 2 px dans la ligne. |

## Mouvement

`motion-*-000.png` est la première image d'une transition, `motion-*-050.png` la mi-course. L'image au
repos est la capture sans préfixe.

| Capture | Maquette | Constat |
| --- | --- | --- |
| `motion-route-*.png` | `mouvement.png` | Titre, étiquettes et suite changent à la première image ; la station part de la voie principale et a atteint la montée à mi-course. La barre d'état garde « en attente » : la capture ne met à jour que le modèle de la page. |
| `motion-reorder-*.png` | `mouvement.png` | Blender monte par-dessus Battlefield 6 ; numéros et badges déjà à jour. |
| `motion-removed-*.png` | aucune | Le message glisse de 4 px sous la liste. |
| `motion-add-rule-*.png` | `mouvement.png` | Rien à la première image, puis voile et carte presque en place. |
| `motion-first-launch-ready-*.png` | aucune | La pastille de l'étape 2 part de rien. |
| `motion-switch-*.png` | aucune | La piste a déjà sa couleur, la pastille glisse. |

## Texte agrandi et contraste élevé

Rendus avec `TextScale` et `HighContrast` posés comme le ferait le processus de fenêtre. Les couleurs
système sont celles des thèmes « Ciel nocturne » et « Désert » de Windows 11. Aucune maquette.

| Capture | Constat |
| --- | --- |
| `text-125.png`, `text-150.png`, `text-200.png` | 880 × 620 : sous 840 px × la taille du texte, la page prend la disposition étroite. Les icônes gardent leur taille. |
| `text-200-wide.png`, `text-200-narrow.png` | 1 280 × 720 et 420 × 760 à 200 % : la page défile. À 420 px, les onglets passent à la ligne, le nom du plan est plus petit et la barre d'état est coupée par des points de suspension. |
| `text-200-*.png` | Réglages, aide, « Pour commencer », messages, palette et dialogue à 200 %. |
| `contrast-*.png` | Le schéma et les pastilles prennent la couleur du texte ; l'état reste porté par l'icône, le mot et la lettre. |
