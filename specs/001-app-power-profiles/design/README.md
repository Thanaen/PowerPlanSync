# Maquettes de l'interface

L'identité de référence est **Aiguillage** (D19 de [research.md](../research.md)). Les libellés et
les comportements qui font foi sont dans
[contracts/user-interface.md](../contracts/user-interface.md). Les captures ci-dessous sont des
copies figées des maquettes, qui ont été relues sur le design, les textes, le rendu et le
mouvement. L'application suit Aiguillage depuis les phases 16 et 17 de [tasks.md](../tasks.md).
L'[interface
précédente](#interface-précédente) reste décrite plus bas pour l'historique.

## Aiguillage

Le plan de retour est la voie principale. Un logiciel suivi ouvre une déviation. Windows rejoint la
voie principale quand le dernier logiciel suivi se ferme.

| Écran | Capture |
| --- | --- |
| Design system | [icône, lignes, couleurs, typographie, composants, règles](aiguillage/design-system.png) |
| Page Logiciels | [cycle actif](aiguillage/actif.png), [thème sombre](aiguillage/sombre.png), [en attente](aiguillage/attente.png), [suspendu](aiguillage/suspendu.png), [noms longs](aiguillage/noms-longs.png), [fenêtre étroite](aiguillage/etroit.png) |
| Premier lancement | [Pour commencer](aiguillage/premier-lancement.png) |
| Ajouter un logiciel | [jeux installés](aiguillage/ajouter-jeux.png), [plusieurs fichiers possibles](aiguillage/ajouter-fichier.png), [aucun jeu trouvé](aiguillage/ajouter-aucun-jeu.png), [application ouverte](aiguillage/ajouter-application.png), [fenêtre étroite](aiguillage/ajouter-etroit.png) |
| Messages | [autre fichier d'un jeu](aiguillage/autre-fichier.png) |
| Réglages | [Réglages](aiguillage/reglages.png) |
| Mouvement | [transitions et images intermédiaires](aiguillage/mouvement.png) |

Les autres écrans (aide, palette, erreurs, modification) gardent la composition de l'interface
précédente et prennent les jetons d'Aiguillage.

L'ajout de jeux et le message « autre fichier » précisent les maquettes sur trois points. Le pied du
dialogue dit « Choisissez un plan. » quand il ne manque que le plan. Un nom de fichier long est
raccourci au milieu dans **Garder** et **Remplacer**. Choisir un fichier ne coche pas le jeu.

### Couleurs

| Rôle | Clair | Sombre |
| --- | --- | --- |
| Barre de titre | `#0F2A4A` | `#081424` |
| Fond | `#F1F4F7` | `#0D1C30` |
| Surface | `#FFFFFF` | `#14273F` |
| Texte, contrôle activé | `#0F2340` | `#EEF3F9` |
| Texte secondaire | `#4A5C76` | `#A9B9CD` |
| Contour des contrôles | `#7C8CA3` | `#7489A5` |
| Filet | `#D3DBE5` | `#294260` |
| Voie non empruntée | `#C9D2DE` | `#314863` |
| Survol, ligne choisie | `#E6EBF1` | `#1C334F` |
| Utilisation normale | `#1C5FC4` | `#6AA5FF` |
| Haute performance | `#CF1B5B` | `#FF6C9B` |
| Performances optimales | `#7439BF` | `#BB94FF` |
| Économies d'énergie | `#17794B` | `#4CC38A` |
| Personnalisé 1 | `#0B7180` | `#4FC7D6` |
| Personnalisé 2 | `#5E6A14` | `#B9C65A` |
| Suspendu | `#8A5200` | `#FFC163` |
| Erreur | `#B3261E` | `#FF9A8F` |

L'icône garde les mêmes couleurs dans les deux thèmes. Ses tracés sont dans
[aiguillage/icones](aiguillage/icones) : [application](aiguillage/icones/application.svg),
[application jusqu'à 24 px](aiguillage/icones/application-petite.svg), puis la zone de notification avec
[plan de logiciel appliqué](aiguillage/icones/applique.svg) (`#0F2A4A`),
[aucun plan de logiciel](aiguillage/icones/repos.svg) (`#51647E`),
[automatisation suspendue](aiguillage/icones/suspendu.svg) (`#FFB73D`) et
[action nécessaire](aiguillage/icones/action.svg) (`#B3261E`).

Les couleurs vives sont réservées aux plans, sauf l'ocre (suspension) et le rouge (erreur). Les
contrôles et le focus restent neutres.

### Typographie

Barlow et Barlow Semi Condensed, sous licence OFL 1.1. Tailles et interlignes en pixels à 100 %.

| Usage | Style |
| --- | --- |
| Plan actif | Barlow 700, 38/44 ; 30/36 en fenêtre étroite ; 28/44 pour un nom qui ne tient pas à côté des actions |
| Titre de dialogue | Barlow 700, 21/28 |
| Titre de section | Barlow 700, 18/24 |
| Nom d'un logiciel | Barlow 600, 16/21 |
| Statut, étape du schéma et message | Barlow 500 et 700, 15/20 |
| Bouton, onglet, champ et nom de plan | Barlow 500, 14/19 ; 600 pour un bouton et l'onglet choisi |
| Texte secondaire | Barlow 400, 14/19 |
| Chemin, repère du schéma et barre d'état | Barlow 400, 13/18 ; 500 pour l'état |
| Badge et capuchon de raccourci | Barlow Semi Condensed 600, 12/20 |

### Tracé

Traits de 10 px, à l'horizontale ou à 45° seulement, stations rondes. La partie déjà parcourue est
pleine, la suite est atténuée, une voie non empruntée est grise.

### Transitions ajoutées

| Transition | Recette |
| --- | --- |
| La déviation s'ouvre | La station parcourt la voie, la montée puis la déviation en DIALOG (250 ms), `ease_in_out`. Le titre, les étiquettes et la suite changent à la première image. Conditions dans la section Mouvement du contrat. |
| Message « autre fichier » | Même entrée que le retrait annulable : `slide_in(MENU, 4 px)`, une seule fois. |

Le dialogue d'ajout, l'échange de lignes, la coche et la pastille des interrupteurs gardent les
recettes de la section [Mouvement](#mouvement).

### Écarts avec les maquettes

- Le voile d'un dialogue s'arrête sous la barre de titre, qui garde ses boutons de fenêtre utilisables.
- Les flèches des capuchons **↑** et **↓** sont dessinées : Barlow ne les contient pas.
- La table OS/2 de Barlow Semi Condensed est modifiée. DirectWrite la rangeait sinon sous Barlow, en
  largeur réduite, que GPUI ne sait pas demander (voir `THIRD_PARTY_NOTICES.md`).
- Un nom de plan trop long se termine par des points de suspension dans le schéma, l'en-tête et la
  liste. Le nom complet reste dans le nom accessible.
- La dernière ligne visible du dialogue **Ajouter un logiciel** peut être coupée à 660 px de haut : elle
  signale que le corps défile. La phase 17 refait ce dialogue.
- L'infobulle de l'icône reprend la ligne d'état entière, comme la première ligne du menu.
- **Aide et limites** ne dépasse pas 680 px de large, pour garder des lignes lisibles.

## Interface précédente

Ces maquettes ont préparé la migration vers GPUI. Elles reprennent le design system
**Bientôt GPUI** (anciennement WorkTime GPUI) : thème WorkTime One clair et sombre, IBM Plex Sans et Mono, composants GPUI Kit.
Les originaux se trouvent sur la toile Claude Design « PowerPlanSync GPUI · maquettes »
(https://claude.ai/artifact/Lzw5kCJu484qb26Tk6V9ni, privée). Les captures ci-dessous en
sont des copies figées. Les libellés et les comportements qui font foi sont dans
[contracts/user-interface.md](../contracts/user-interface.md). Le guide utilisateur de cette interface est [docs/guide-utilisateur.md](../../../docs/guide-utilisateur.md).

Deux boucles de revue indépendantes ont validé ces maquettes. La première en quatre tours, avec
trois relecteurs : design, textes et captures. La seconde en trois tours, avec un quatrième
relecteur consacré au mouvement.

### Écrans

| Écran | Capture |
| --- | --- |
| Cycle actif | [Main](ecrans/Main.png), [thème clair](ecrans/MainLight.png), [fenêtre étroite](ecrans/Narrow.png) |
| Premier lancement | [Pour commencer](ecrans/FirstLaunch.png), [prêt](ecrans/FirstLaunchReady.png), [plan normal absent](ecrans/FirstLaunchMissing.png) |
| Ajouter ou modifier | [Ajouter](ecrans/AddRule.png), [plan invalide](ecrans/AddRuleInvalid.png), [fichier introuvable](ecrans/EditRule.png) |
| États | [en attente, retrait annulable](ecrans/Idle.png), [en pause](ecrans/Paused.png), [plan changé dans Windows](ecrans/External.png), [changement refusé](ecrans/Error.png), [sur batterie](ecrans/Battery.png), [retour échoué en quittant](ecrans/QuitFailed.png), [réglages illisibles](ecrans/ConfigError.png), [démonstration](ecrans/Demo.png), [contrôle indisponible](ecrans/Unavailable.png) |
| Réordonner | [Blender passe en tête](ecrans/Reorder.png) |
| Autres pages | [Réglages](ecrans/Settings.png), [Aide et limites](ecrans/Help.png), [palette de commandes](ecrans/Palette.png) |
| Clavier | [focus dans la liste](ecrans/Focus.png), [focus dans le dialogue](ecrans/FocusDialog.png) |
| Zone de notification | [icônes, menu, notification, infobulle](ecrans/Tray.png) |

### Mouvement

Le mouvement suit les skills d'Emil Kowalski (`animate`, `find-animation-opportunities`,
`review-animations`) et la section Mouvement du design system, qui décrit le module
`theme::motion` de Bientôt (dépôt WorkTime) : poses `slide_in` et `slide_over`, fermeture
instantanée, entrée seulement si l'événement arrive fenêtre ouverte. Les durées sont : PRESS 140 ms, TOOLTIP 150 ms,
MENU 200 ms et DIALOG 250 ms. Les courbes sont : `ease_out` = `cubic-bezier(0.23, 1, 0.32, 1)`
pour une entrée, et `ease_in_out` = `cubic-bezier(0.77, 0, 0.175, 1)` pour un déplacement.

| Transition | Recette | Étapes |
| --- | --- | --- |
| Retrait annulable | `slide_in(MENU, 4 px)` sous la liste, uniquement si le retrait vient d'être fait fenêtre ouverte. Un second retrait garde le message et change son texte. Annuler, Ctrl+Z et × sont instantanés. | [0 %](mouvement/Idle-000.png), [50 %](mouvement/Idle-050.png), [100 %](mouvement/Idle-100.png) |
| Monter ou Descendre à la souris | `with_spring` sans rebond, 0,2 s, sur la hauteur mesurée de l'autre ligne. La ligne qui descend part 40 ms plus tard. La ligne qui monte passe au-dessus avec une bordure `border` de 1 px, sans ombre, le temps du déplacement. Le numéro, le badge et le plan actif changent immédiatement. | [0 %](mouvement/Reorder-000.png), [50 %](mouvement/Reorder-050.png), [100 %](mouvement/Reorder-100.png) |
| Ouverture au clic du dialogue Ajouter un logiciel | Voile en fondu sur DIALOG, carte en `slide_over(DIALOG, 6 px)`, opaque dès 10 % de l'animation, comme le composant Dialog du design system. Ctrl+N ouvre sans animation. La fermeture est instantanée. | [0 %](mouvement/AddRule-000.png), [50 %](mouvement/AddRule-050.png), [100 %](mouvement/AddRule-100.png) |
| Étape validée dans « Pour commencer » | La pastille entre avec `with_spring` (bounce 0.2) en 250 ms. C'est un moment unique : ce rebond n'est pas un jeton. | [0 %](mouvement/FirstLaunchReady-000.png), [50 %](mouvement/FirstLaunchReady-050.png), [100 %](mouvement/FirstLaunchReady-100.png) |
| Interrupteur basculé au pointeur (retour de contrôle) | La pastille glisse de 12 px en PRESS (140 ms) avec `ease_in_out`, sans rebond. Un second clic pendant le glissement la renvoie depuis sa position du moment, en une durée proportionnelle au trajet. La piste change de couleur sans transition. Au clavier, par un raccourci ou par la palette, l'état final paraît directement. | [0 %](../evidence/gpui-screenshots/motion-switch-000.png), [50 %](../evidence/gpui-screenshots/motion-switch-050.png) |

Les messages Plan modifié dans Windows, Changement refusé et Retour échoué apparaissent sans
animation. Ces événements surviennent surtout fenêtre fermée, et animer leur hauteur forcerait
une mise en page à chaque image. Rien n'est animé au clavier. La palette, le menu de l'icône, les
valeurs lues et la navigation ne le sont pas non plus. `App::reduce_motion` suit le réglage Windows
« Effets d'animation » et affiche directement l'état final. Il faut vérifier chaque animation au
ressenti dans l'application réelle, avec les durées ralenties quatre fois.

Les ressorts gardent leurs paramètres (`SpringConfig` de GPUI), mais `motion::Entrance` les calcule
sur l'horloge de l'exécuteur : `with_spring` et `with_animation` lisent l'horloge murale, que les tests
de vue ne peuvent pas avancer. Pendant un échange, les deux lignes gardent leur ancien ordre jusqu'au
repos : la ligne qui monte est ainsi dessinée par-dessus l'autre.

### Écarts avec le design system

Le design system s'appelle désormais **Bientôt GPUI** et reflète le code de Bientôt. Il n'est donc
pas modifié depuis PowerPlanSync : les écarts ci-dessous restent propres à PowerPlanSync, dans son
thème, jusqu'à ce que Bientôt les adopte.

- anneau de focus de 2 px tracé à 1 px du contrôle, et `border-focused` à `#4560c4` dans le thème clair ;
- texte du bouton Tinted en `accent-on-active` dans le thème clair ;
- bouton Tinted désactivé : fond transparent, bordure `border`, texte `text-placeholder` ;
- `g-badge--error` (texte `#e8999c` dans le thème sombre) et badge accent en `accent-on-active` ;
- Switch éteint : pastille en `text-muted`, piste en `element-active` et bordure en `text-placeholder` ;
- glissement de la pastille du Switch, que le code de Bientôt ne fait pas, en PRESS (140 ms) avec `ease_in_out` au lieu de 120 ms, et seulement au pointeur ;
- liste déroulante ouverte sans `slide_over` : elle s'ouvre aussi au clavier ;
- boutons de fenêtre comme ceux de Windows : glyphes de 10 px, glyphe blanc sur le rouge de **Fermer** survolé (`#c42b1c` dans le thème sombre, HighlightText sur Highlight en contraste élevé) et glyphe de restauration quand la fenêtre est agrandie ;
- infobulles de la barre latérale étroite affichées sans le fondu `tooltip` de 150 ms : GPUI les montre au survol sans animation d'entrée.
- liste des applications ouvertes sans barre de défilement visible, que GPUI ne dessine pas : la troisième ligne coupée signale le défilement ;
- voile du dialogue posé sous la barre de titre, qui garde ses boutons de fenêtre utilisables.
- texte agrandi de Windows, que Bientôt ne traite pas : les styles de texte, les hauteurs des contrôles qui portent du texte (`button-*`, barre de titre, barre d'état, badge, capuchon), la barre latérale, les listes et colonnes de largeur fixe et les seuils de mise en page sont convertis en rems (16 px à 100 %), et la fenêtre pose le rem à 16 px × la taille du texte. Les icônes, les espacements et les interrupteurs gardent leurs pixels, comme dans les applications Windows. À 100 %, le rendu est identique au pixel près ;
- lignes de **Logiciels** sur plusieurs niveaux sous 840 px × la taille du texte, même barre latérale entière, et capuchons des raccourcis masqués sous 400 px × la taille du texte ;
- ligne de **Logiciels associés** focalisée au clavier : l'anneau de 2 px est tracé à l'intérieur de la ligne, dont le bord est celui de la liste, et suit ses coins arrondis ;

Les couleurs `tray-*` ont un sens propre à PowerPlanSync : bleu pour un plan de logiciel appliqué,
gris quand aucun ne l'est, orange pour une automatisation suspendue par un choix fait dans Windows, rouge quand une action est
nécessaire.

L'implémentation de l'icône (`src/interface/tray.rs`) s'écarte de la maquette `Tray.png` sur deux
points : les pictogrammes sont pleins, plus nets à 16 px que les traits de la maquette, et la seconde
ligne de l'infobulle reprend la ligne d'état entière (« Automatisation active · Battlefield 6 est
ouvert »), comme la première ligne du menu, pour nommer l'état de l'automatisation en pause ou
suspendue.

La page **Réglages** (`src/interface/settings_page.rs`) s'écarte de la maquette `Settings.png` sur
un point : la description de **Dossier des données** ne cite pas `%LOCALAPPDATA%\PowerPlanSync`,
faux quand `--data-dir` choisit un autre dossier. **Ouvrir le dossier** mène toujours au dossier
réellement utilisé.

La page **Aide et limites** (`src/interface/help_page.rs`) s'écarte de la maquette `Help.png` sur
trois points. La section **Limites** précise que les plans s'affichent sous leur nom dans Windows,
comme le demande le contrat. La section sur le choix fait dans Windows dit « conserve ce choix »
au lieu de « le garde », dont le pronom était ambigu. Le texte ne dépasse pas 680 px de large :
fenêtre agrandie, les lignes restent lisibles. Le numéro de version est celui de l'exécutable.

La palette de commandes (`src/interface/palette.rs`) suit `Palette.png`, sans le voile de la palette
de Bientôt : la maquette laisse la page lisible derrière elle. Elle ajoute deux entrées absentes de
la maquette, listées seulement quand elles servent : **Logiciels : annuler le retrait** après un
retrait et **Logiciels : ouvrir** hors de la page **Logiciels**.
