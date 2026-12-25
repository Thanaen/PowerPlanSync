# Contrat de l'interface

Les maquettes de référence sont décrites dans [design/README.md](../design/README.md). Elles
suivent l'identité **Aiguillage**, propre à PowerPlanSync (D19). Ce contrat fixe les libellés, les
comportements et l'accessibilité. En cas d'écart, ce contrat et la spécification font foi.

Ce contrat décrit l'interface livrée par les phases 16 et 17 de [tasks.md](../tasks.md).

## Vocabulaire

- **Automatisation** désigne l'état global : active, en attente, en pause, suspendue,
  désactivée ou arrêtée.
- **Suivre** s'applique à un logiciel. Un logiciel suivi a son interrupteur activé. La liste
  s'intitule **Logiciels associés**. Le mot « règle » reste interne et n'apparaît pas à l'écran.
- Quand un nom de plan est le sujet d'une phrase, on écrit « le plan Haute performance ». Les noms
  de plan cités sont insécables. Les textes affichés à l'écran suivent la typographie française
  (espace insécable avant « : ; ? », espace fine dans les guillemets, apostrophe ’).

## Fenêtre principale

La fenêtre s'ouvre à 960 × 660 px. Sa barre de titre porte le nom de l'application, les onglets
**Logiciels**, **Réglages** et **Aide et limites**, puis **Commandes**. Il n'y a pas de barre
latérale. La barre d'état se termine par **Quitter**. Sous 840 px × la taille du texte, la fenêtre
est **étroite** : ce seuil unique remplace les deux précédents. Les onglets passent sous la barre de
titre et **Commandes** se réduit à son icône. La page **Logiciels** commence par **Plan
actif dans Windows**, la pastille et le nom du plan observé. Sous ce nom, un statut associe une
icône, un mot-clé en gras et une phrase, par exemple « Automatisation active · Battlefield 6 est
ouvert ». L'état ne repose jamais sur la couleur seule. Le mot-clé devient rouge, avec une croix,
seulement quand une erreur arrête l'automatisation. Une action qui échoue sans l'arrêter, ou une
entrée de démarrage qui lance une autre copie, n'a que son message.

Les actions sont **Ajouter un logiciel** (Ctrl+N) et **Mettre en pause** ou **Reprendre**
(Ctrl+Alt+P). Chaque surface n'a qu'une action principale. En pause, c'est **Reprendre**, placé
en premier. Un message qui porte des actions prend ce rôle ; un simple avertissement ne le prend
pas. Il n'y a pas d'interrupteur global permanent.

### Pastille de plan

Chaque plan a une pastille : un carré arrondi à sa couleur, avec l'initiale de son nom affiché.
Le nom du plan est toujours écrit à côté. Si deux plans ont la même initiale, leurs pastilles
prennent deux lettres. La pastille d'un logiciel non suivi est grise, en contour. La couleur vient de l'identité
Windows du plan, jamais de son nom (FR-001) : une couleur pour chacun des quatre plans fournis
par Windows, et deux teintes qui alternent pour tous les autres, y compris une copie.

### Schéma du trajet

Sous le statut, un schéma montre ce que PowerPlanSync fait et fera. Le plan de retour est la voie
principale, le plan d'un logiciel est une déviation. Il remplace la ligne qui donnait le plan de
retour.

| État | Étapes du schéma |
| --- | --- |
| Actif, plusieurs logiciels suivis ouverts | « Maintenant » et le logiciel qui décide ; « Ensuite, s'il est encore ouvert », le logiciel suivi ouvert suivant dans la liste et son plan ; « Quand tous seront fermés » et le plan de retour |
| Actif, un seul logiciel suivi ouvert | « Maintenant » et ce logiciel ; « Quand il sera fermé » et le plan de retour |
| En attente, plan de retour actif | « Maintenant », « Plan de retour » ; « À la prochaine ouverture », « Plan du logiciel suivi » |
| En attente, autre plan actif | « Maintenant », « Différent du plan de retour », sur une voie séparée à la couleur du plan actif ; « À la prochaine ouverture », « Plan du logiciel suivi » |
| Suspendu | « Avant », le logiciel et son plan ; « Maintenant », « Choisi dans Windows » ; « Aucun retour prévu » |
| En pause ou sur batterie | « Maintenant » et le plan actif, comme en attente, sans prochaine ouverture |
| Changement refusé | « Maintenant » sur la voie du plan observé : voie principale, déviation du logiciel ou voie séparée ; une croix rouge ferme la voie refusée |
| Trois secondes de grâce, changement en cours | Le schéma précédent reste affiché jusqu'à la décision confirmée |
| Tout autre état : contrôle indisponible, réglages illisibles, premier lancement, plan observé illisible, autre erreur bloquante, retour échoué en quittant, récupération, session inactive | Schéma masqué |

Le plan de retour affiché pendant un cycle est celui réservé à son début (FR-024). Une coupure
sépare deux plans qui se suivent. Entre le seuil étroit et 960 px, les stations se répartissent en
proportion de la largeur ; au-delà, la voie se prolonge et les étiquettes gardent leur place. Un nom
trop long est coupé par « … ». En fenêtre étroite, la voie devient verticale. Pour le
Narrateur, le schéma est une seule image dont le nom reprend toutes ses étapes, par exemple
« Maintenant : Battlefield 6, Haute performance. Ensuite, s'il est encore ouvert : Blender,
Performances optimales. Quand tous seront fermés : Utilisation normale. ». Il n'est pas un arrêt
de tabulation.

### Liste et messages

Chaque ligne de **Logiciels associés** présente son rang dans une station reliée à la suivante, le nom du logiciel, son chemin abrégé
au milieu (par exemple `C:\…\Blender 4.5\blender.exe`), le plan associé, l'interrupteur
**Suivre** et les actions **Monter**, **Descendre**, **Modifier** et **Supprimer**. Le chemin
complet est donné en infobulle et dans la description accessible. Un badge indique l'état du
logiciel : **Appliqué** (avec une coche), **Ouvert**, **Suspendu** ou **Refusé**. La phrase « Si plusieurs logiciels
suivis sont ouverts, le premier de la liste décide du plan. » explique les conflits. Une liste
longue défile sans réduire les contrôles ni tronquer leurs noms accessibles.

Supprimer un logiciel ne demande pas de confirmation. Un message sous la liste annonce
« Hollow Bloom a été retiré de la liste. » avec **Annuler** (Ctrl+Z). Un second retrait garde le
même message et change son texte.

Quand plus aucun logiciel n'est suivi, l'automatisation se désactive et « Pour commencer » revient.
Suivre de nouveau un logiciel ne la relance pas : il faut refaire l'étape 3. **Annuler** remet
l'automatisation telle qu'elle était avant le retrait.

La barre d'état reprend l'état de l'automatisation, le nombre de logiciels suivis (« 2 logiciels
suivis sur 3 », ou « Aucun logiciel associé »), la source d'alimentation et **Quitter** (Ctrl+Q). La palette de commandes (Ctrl+Maj+P, bouton
**Commandes**) propose « Domaine : verbe », par exemple « Logiciels : ajouter ». Ses entrées
sont, dans l'ordre : **Logiciels : ajouter** (Ctrl+N), **Logiciels : annuler le retrait**
(Ctrl+Z), **Logiciels : ouvrir**, **Automatisation : mettre en pause** ou **reprendre**
(Ctrl+Alt+P), **Réglages : ouvrir** (Ctrl+,), **Aide et limites : ouvrir** (F1) et
**PowerPlanSync : quitter** (Ctrl+Q). Chacune fait ce que fait son bouton ou son raccourci. Une
commande sans effet possible n'est pas listée : ajouter, annuler le retrait et la pause sans
contrôle, annuler le retrait sans retrait récent, ouvrir la page déjà affichée. La recherche
ignore la casse et les accents et place d'abord les entrées dont le domaine ou le verbe commence
par la saisie. Le champ garde le focus : ↑ et ↓ choisissent une entrée, annoncée avec son
raccourci et sa position (« Logiciels : ajouter, Ctrl+N, 1 sur 5 »), Entrée la lance, Échap ou
un clic hors de la palette la ferme, et le focus revient à ce qui l'avait ouverte. Tab ne sort
pas de la palette, qui ne s'ouvre pas par-dessus un dialogue. Tant que la palette ou un dialogue
est ouvert, les raccourcis de la fenêtre ne font rien. La palette ne voile pas la page.

## Premier lancement

La page **Logiciels** affiche « Pour commencer », avec trois stations numérotées sur une ligne,
chacune au-dessus de sa carte : **Ajouter un logiciel**, **Confirmer le plan de retour** (le plan
normal installé est proposé et doit être confirmé ; s'il manque, rien n'est présélectionné) et
**Activer l'automatisation**. En fenêtre étroite, les cartes s'empilent. Le statut dit
« Automatisation désactivée · rien ne change dans Windows avant l'étape 3 ».

L'étape 1 annonce les jeux détectés : « 6 jeux trouvés sur ce PC : », les trois premiers noms par
ordre alphabétique, puis « et 3 autres » ou « et 1 autre » s'il en reste. Pour un seul jeu, elle dit
« 1 jeu trouvé sur ce PC : ». Ses actions sont **Choisir parmi ces jeux**, qui ouvre l'ajout sur **Jeux
installés** (**Choisir ce jeu** s'il est seul), et **Ajouter un autre logiciel**, qui l'ouvre sur **Applications ouvertes**. Pendant la
recherche, l'étape affiche « Recherche des jeux installés… ». Sans jeu trouvé, elle garde un seul
bouton, **Ajouter un logiciel**.

L'étape 2 associe la liste des plans à un bouton **Confirmer**, qui valide le plan choisi. Le
bouton de l'étape 3 reste indisponible tant que les deux premières ne sont pas faites
(« Disponible après les étapes 1 et 2. »). Rien ne change dans Windows avant l'étape 3. Une fois
l'automatisation activée, le schéma et la liste « Logiciels associés » remplacent ces étapes.

## Ajouter ou modifier un logiciel

Le dialogue **Ajouter un logiciel** a deux onglets, **Jeux installés** (affiché d'abord) et
**Applications ouvertes**, et un bouton **Parcourir…**. Sa taille est fixe, 600 × 572 px, quel que
soit l'onglet. Si la fenêtre est plus basse, ou le texte agrandi, il se limite à la hauteur
disponible sous la barre de titre et son contenu défile ; le titre et le pied restent visibles. En fenêtre étroite, il occupe toute la largeur sous la barre de titre. **Plan
pendant l'exécution** est commun aux deux onglets. Chaque onglet garde sa sélection, et le bouton
principal n'ajoute que celle de l'onglet affiché. **Annuler** (Échap) ferme sans rien changer.

**Jeux installés** se filtre par **Filtrer les jeux**, suit l'ordre alphabétique et permet d'en
cocher plusieurs :

- chaque ligne donne le nom du jeu, son lanceur et le chemin abrégé du fichier à suivre ;
- un jeu dont le fichier est déjà suivi est coché, indisponible, avec « Déjà dans la liste ». Il en va
  de même d'un fichier choisi à la main dans son dossier, tant que le logiciel garde le nom du jeu ;
- si le lanceur déclare le fichier du jeu, il est proposé. S'il existe d'autres candidats, un bouton à
  son nom permet d'en changer ;
- sinon, si plusieurs fichiers sont plausibles, la ligne indique « Steam · 2 fichiers possibles » et un
  bouton **Choisir le fichier**. Sa liste présente les candidats, du plus au moins plausible, puis
  **Autre fichier…**, et l'aide « Dans le doute, prenez le premier. Si le jeu ouvre un autre
  fichier, PowerPlanSync l'indiquera sous la liste des logiciels. ». Le bouton prend ensuite le nom
  du fichier choisi. Rien n'est choisi d'avance ;
- si aucun fichier n'est plausible, la ligne indique « Steam · aucun fichier trouvé » et la liste ne
  contient que **Autre fichier…** ;
- la case et le choix du fichier sont deux arrêts de tabulation. Ouvrir la liste des fichiers ou
  choisir un fichier ne change pas la case.

Le pied du dialogue donne le compte, « 3 jeux choisis » ou « 1 jeu choisi », et le bouton principal
le reprend : **Ajouter 3 jeux** ou **Ajouter 1 jeu** (Entrée). Sans jeu coché, il dit **Ajouter**, est
indisponible, et le pied affiche « Choisissez au moins un jeu. ». Il est aussi indisponible tant
qu'un jeu coché n'a pas de fichier (« Choisissez le fichier de Baldur's Gate 3. »). S'il ne manque que le plan, le pied affiche
« Choisissez un plan. ». Les jeux s'ajoutent à la fin de **Logiciels associés**, dans
l'ordre de la liste, avec leur nom et le plan choisi. Ils sont tous enregistrés, ou aucun.

Pendant la recherche, l'onglet affiche « Recherche des jeux installés… ». Sans résultat, il affiche
« Aucun jeu trouvé » et « PowerPlanSync a cherché dans Steam, Epic Games, GOG, EA app, Ubisoft
Connect et Battle.net. Si votre jeu n'y est pas, choisissez son fichier. Vous pouvez aussi l'ouvrir,
puis le choisir dans les applications ouvertes. », avec **Parcourir…** et **Voir les applications
ouvertes** ; **Plan pendant l'exécution** est alors masqué et le clavier reste dans le dialogue. Un filtre sans résultat affiche « Aucun jeu ne correspond à ce filtre. ».

**Applications ouvertes** permet d'en choisir une seule, avec **Filtrer les applications ouvertes**
(« Aucune application ouverte ne correspond à ce filtre. »). L'onglet affiche ensuite le fichier
complet et **Nom affiché**. **Parcourir…** remplit ces mêmes champs avec le fichier choisi. Le
bouton principal est **Ajouter** (Entrée).

Le dialogue **Modifier** porte sur un seul logiciel : fichier, **Nom affiché** et **Plan pendant
l'exécution**, sans l'onglet **Jeux installés**. Son bouton principal est **Enregistrer**.

Le sélecteur ne propose que des chemins vérifiables. Un processus inaccessible apparaît
désactivé, avec « Fichier inaccessible · impossible à suivre », et n'est jamais enregistré par
approximation. Le message « Le même nom dans un autre dossier compte comme un autre logiciel. »
accompagne le chemin. Battlefield 6 n'est pas une règle intégrée qui prétend connaître son
exécutable. Un plan disparu de Windows est signalé sous son champ (« Ce plan n'existe plus dans
Windows. Choisissez-en un autre. ») et **Ajouter** reste indisponible. Un fichier déplacé
s'annonce par « Fichier introuvable » ; l'utilisateur choisit le nouveau fichier et garde le plan.
**Modifier** s'ouvre sans attendre la recherche du fichier : sur un partage réseau éteint, cette
annonce arrive quand Windows répond, sans déplacer le focus.

Si **Ajouter** ou **Enregistrer** échoue, que la règle soit refusée ou que la configuration ne
puisse pas être enregistrée, le dialogue reste ouvert, garde la saisie et affiche l'erreur en
tête. Rien n'est enregistré. L'erreur disparaît quand un jeu ou un fichier est choisi. L'utilisateur peut réessayer ou fermer par **Annuler**. La page
affiche le même message, qui reste visible après la fermeture du dialogue.

## États signalés dans la fenêtre

Les situations à signaler s'affichent dans un message intégré à la page, jamais
dans une boîte de dialogue bloquante :

- **Plan modifié dans Windows** : statut « Automatisation suspendue · plan choisi dans Windows »,
  badge **Suspendu**, action principale **Reprendre l'automatisation**. Une note sous le statut
  explique : « Le plan Économies d'énergie a été choisi dans Windows pendant le cycle.
  PowerPlanSync garde ce plan et ne reviendra pas au plan de retour quand le dernier logiciel suivi
  se fermera. Reprendre l'automatisation applique de nouveau le plan Haute performance, car
  Battlefield 6 est ouvert. ». La dernière phrase nomme le premier logiciel suivi encore ouvert. Elle
  est omise s'il n'y en a pas, ou si l'alimentation n'autorise aucun changement.
- **Autre fichier d'un jeu** (FR-030) : message sous la liste, qui ne déplace aucune ligne, titré
  « Un autre fichier de Baldur's Gate 3 s'est ouvert », texte « PowerPlanSync suit bg3.exe, pas
  bg3_dx11.exe. Le plan n'a pas changé. Si le jeu utilise bg3_dx11.exe, suivez ce fichier à la
  place. », actions **Garder bg3.exe** et **Remplacer par bg3_dx11.exe** (principale). **Ajouter un
  logiciel** devient secondaire tant que le message est affiché. Si **Reprendre**, **Reprendre
  l'automatisation** ou **Réessayer** est l'action principale de la page, il le reste et **Remplacer**
  devient secondaire. Le message paraît quand cet autre
  fichier est ouvert depuis dix secondes sans le fichier suivi : un programme intermédiaire ne le
  déclenche pas. « Le plan n'a pas changé. » est omis si un
  autre logiciel suivi a ouvert un cycle entre-temps.
  **Remplacer** change le fichier du logiciel et recalcule aussitôt. **Garder** fait taire ce
  fichier pour ce logiciel. Le message reste après la fermeture de cet autre
  fichier. Il disparaît si le fichier suivi s'ouvre, ou si le
  logiciel est modifié, retiré ou n'est plus suivi. Un seul message est affiché à la fois ; celui
  d'un retrait annulable passe devant. Fenêtre fermée, rien n'est notifié : le message attend la
  prochaine ouverture. En fenêtre étroite, les boutons passent sous le texte. Un nom de
  fichier long est raccourci au milieu dans les boutons. Le message occupe au plus 45 % de la hauteur
  de la fenêtre, puis défile.
- **Windows a refusé le changement de plan** : badge **Refusé**, actions **Réessayer** et
  **Ouvrir les options d'alimentation**, qui ouvre la liste des plans du Panneau de configuration.
  PowerPlanSync ne réessaie pas seul.
- **Automatisation bloquée pour une autre raison** : le message donne cette raison et **Réessayer**.
  Une autre erreur s'affiche à sa suite, jamais à sa place.
- **Le plan de retour n'est plus installé** : aucun cycle ne commence et le plan actif ne change
  pas. À l'ouverture d'un logiciel suivi, le message « Le plan de retour n’est plus disponible.
  Choisissez-en un autre dans Réglages, puis réessayez. » propose **Réessayer**. S'il disparaît
  pendant un cycle, son retour est déjà réservé : à la fermeture, le message demande de choisir un
  plan dans Windows.
- **Le retour au plan Utilisation normale a échoué** (en quittant) : actions **Réessayer**,
  **Ouvrir les options d'alimentation** et **Quitter quand même**. Toute autre commande, comme
  **Mettre en pause**, abandonne la demande de quitter : **Réessayer** ne ferme alors plus
  l'application.
- **Sur batterie** : « Automatisation en attente · sur batterie, aucun plan ne sera changé ».
- **Contrôle indisponible** (une autre session Windows gère déjà les plans) : message titré
  « Contrôle indisponible », texte « PowerPlanSync gère déjà les plans depuis une autre session
  Windows. Aucun plan n’a été modifié. Quittez-le dans cette autre session, puis réessayez. »,
  action **Réessayer**. La page garde le plan actif et indique « Automatisation en attente · une
  autre session gère les plans », sans actions ni liste. La barre d'état n'affiche pas le compte
  des logiciels, que cette instance ne lit pas. Si le verrou ne peut pas être lu, le message, sans titre, dit « PowerPlanSync
  ne peut pas vérifier si une autre session gère déjà les plans. Aucun plan n’a été modifié.
  Réessayez dans un instant. ». Dans ce cas, ou si le journal est illisible, le statut est
  « Automatisation en attente · contrôle indisponible ». Le plan actif et la source d'alimentation
  suivent Windows, ici comme en pause. Une seconde instance de la même session ne montre rien : elle
  ramène la fenêtre de la première et s'arrête.
- **Les réglages sont illisibles** : l'automatisation reste arrêtée. Actions **Ouvrir le dossier
  des données**, **Relire les réglages** et **Ouvrir le guide**, qui renvoie à la section
  « Réglages illisibles » du guide
  [docs/guide-utilisateur.md](../../../docs/guide-utilisateur.md).

## Réglages et notification

**Réglages** regroupe **Après fermeture** (**Plan de retour**, avec « Appliqué quand le dernier
logiciel suivi se ferme, même si un autre plan était actif avant son ouverture. »), **Conditions** (**Changer de plan
sur batterie**, **Démarrer avec Windows**), **Mises à jour** (**Mettre à jour automatiquement**) et
**Données** (**Ouvrir le dossier**). Les deux options de **Conditions** sont désactivées par défaut.
**Mettre à jour automatiquement** est activé. Son texte dit ce qui se passe : la recherche quotidienne,
une version prête qui attend la fermeture de la fenêtre et des logiciels suivis, une recherche qui n'a
pas abouti ou une version qui n'a pas pu s'installer. Aucune fenêtre ni notification ne s'ouvre pour
une mise à jour. Cette section n'existe pas dans une démonstration ni une construction locale. Si un cycle est en cours quand le plan de retour change, un message
indique : « À la fin du cycle en cours, PowerPlanSync reviendra au plan Utilisation normale,
choisi à son début. Le plan Économies d'énergie s'appliquera à partir du prochain cycle. »

Le menu natif de l'icône contient l'état (« Automatisation active · Battlefield 6 est ouvert »),
**Ouvrir PowerPlanSync**, **Mettre en pause** ou **Reprendre**, puis **Quitter PowerPlanSync**. Un
clic ouvre la fenêtre. L'infobulle donne le plan actif et sa raison. La forme et la couleur de
l'icône suivent l'état : le « P » de l'application sur fond marine pour un plan de logiciel
appliqué, une barre seule sur fond ardoise quand aucun ne l'est, un « P » interrompu sur fond ocre
pour une automatisation suspendue par un choix fait dans Windows, une croix sur fond rouge quand
une erreur arrête l'automatisation. Fermer la fenêtre
conserve l'icône et libère les ressources de la fenêtre : son processus s'arrête (D18). Au premier masquage, une notification
l'explique une seule fois : « PowerPlanSync reste ouvert ».

Les bascules normales ne génèrent pas de notifications à répétition. Les erreurs persistantes
et les cas demandant une action sont visibles dans la fenêtre et l'état de l'icône.

## Accessibilité

L'ordre de tabulation suit la lecture et le focus est un anneau visible de 2 px. Au clavier, la page,
le dialogue ou la liste défile sans animation jusqu'au contrôle ou à l'option atteints. Les listes,
menus et dialogues portent noms, rôles et états. Une ligne s'annonce par exemple « 1. Battlefield 6,
plan Haute performance, appliqué », avec le chemin complet en description. Tab atteint chaque
ligne avant ses contrôles ; ↑ et ↓ passent d'une ligne à l'autre, Origine et Fin à la première et
à la dernière. Les textes de la page sont lus, et les onglets de la barre de titre annoncent leur
raccourci. En démonstration, la barre de titre porte le badge « Démo », lu « Démonstration ». Le Narrateur annonce
une modification de statut sans déplacer le focus. Après **Monter** ou **Descendre**, il annonce
« Blender déplacé en position 1 sur 3. Plan actif dans Windows : Performances optimales. » (la seconde phrase
seulement si le plan actif change). Si le bouton utilisé devient indisponible, le focus passe au
bouton opposé de la même ligne. Fermer un dialogue rend le focus au bouton qui l'a ouvert.
Quand le bouton utilisé disparaît, le focus passe à la suite : **Activer l'automatisation** après
**Confirmer**, **Annuler** du message après **Supprimer**. Sinon la fenêtre le reprend, et Tab
repart du début : le focus ne se perd jamais. Échap
annule un dialogue et Entrée active son action principale. Fermée, une liste déroulante laisse
Entrée et Échap au dialogue qui la contient ; Espace, ↑ ou ↓ l'ouvre. Un dialogue invalide
explique le champ à corriger et conserve sa saisie.

Les thèmes suivent Windows, y compris les thèmes de contraste : les jetons sont alors remplacés par
les couleurs système et l'état reste porté par l'icône et le mot. Les parcours passent à 100 %,
150 % et 200 % de mise à l'échelle et avec texte agrandi. Une fenêtre étroite place les
onglets sous la barre de titre et défile plutôt que de serrer les contrôles. Le texte agrandi de
Windows grandit les textes, les contrôles qui les portent, les onglets et les seuils de mise en
page ; les icônes gardent leur taille. En thème de contraste, le schéma et les pastilles prennent
les couleurs système : les initiales, les étiquettes et la coupure entre deux plans suffisent à le
lire. Une fenêtre trop étroite pour eux masque les capuchons des
raccourcis, toujours annoncés.

## Mouvement

Le mouvement reste rare et court. Ses durées et ses poses sont celles de `src/interface/motion.rs`
(PRESS 140 ms, MENU 200 ms, DIALOG 250 ms, poses `slide_in` et `slide_over`, D15). Cinq
transitions seulement sont animées, plus un retour de contrôle décrit ensuite :

1. le message de retrait annulable et le message « autre fichier », qui entrent une seule fois en
   glissant de 4 px, seulement si l'événement vient d'arriver fenêtre ouverte ;
2. l'échange de deux lignes après **Monter** ou **Descendre** à la souris ;
3. l'ouverture au clic du dialogue **Ajouter un logiciel** ;
4. la coche d'une étape validée dans « Pour commencer » ;
5. la déviation qui s'ouvre dans le schéma, en DIALOG (250 ms) avec `ease_in_out`.

La cinquième joue seulement quand l'ouverture d'un logiciel suivi fait passer l'automatisation
d'en attente à active, page **Logiciels** affichée. Le nom du plan, les étiquettes et la suite
changent dès la première image ; seule la station avance sur la voie. Elle ne joue ni au lancement,
ni au retour sur la page, ni après une pause, une action sur la liste ou une touche, ni en fenêtre
étroite. Si l'état change pendant le trajet, le nouvel état s'affiche aussitôt. La fin d'un cycle et
le passage d'un logiciel à un autre ne sont pas animés.

Le retour de contrôle se limite à la pastille des interrupteurs : **Suivre** sur chaque ligne de
**Logiciels associés** et les interrupteurs de **Réglages**. Basculée au pointeur, la pastille
glisse vers sa nouvelle place en PRESS (140 ms) avec `ease_in_out`, sans rebond. Un second clic
pendant le glissement la renvoie depuis sa position du moment, sans saut. Basculé au clavier, par
un raccourci ou par la palette, l'interrupteur montre directement son état final. La piste change
de couleur sans transition. Le glissement ne déplace pas le focus et ne retarde pas l'état lu par
le Narrateur.

Une action au clavier n'est jamais animée. La palette, le menu de l'icône, les valeurs lues
(plan, statut, compteur) et la navigation ne le sont pas non plus. Les fermetures sont
instantanées. Quand le réglage Windows « Effets d'animation » est désactivé, l'interface affiche
directement l'état final.

## Limites à expliquer dans l'aide

La page **Aide et limites** explique comment le plan est choisi, que le choix fait dans Windows
reste prioritaire, ce qui se passe après un arrêt forcé et les limites du produit. Le produit
choisit des plans d'alimentation Windows existants. Le mode « Recommandé » des Paramètres peut
être un réglage distinct. Les libellés affichés viennent de la machine. Un arrêt forcé peut laisser
le dernier plan actif ; au lancement suivant, PowerPlanSync vérifie le plan actif et conserve un
plan choisi entre-temps. Aucun gain d'images par seconde, de température ou de consommation n'est
annoncé. La page se termine par **Voir les licences** et **Ouvrir le guide**. **Voir les licences**
montre dans l'Explorateur les notices livrées à côté de l'application, ou ouvre leur version en
ligne si elles manquent. **Ouvrir le guide** ouvre le guide utilisateur à son début.
