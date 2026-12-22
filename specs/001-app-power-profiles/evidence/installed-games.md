# Jeux installés (T100)

Date : 22 décembre 2026. Windows 11, build 26300, Ryzen 7 9800X3D. L'essai n'a lancé aucun jeu et aucun
nom de jeu de ce PC n'est noté ici. Reste [ce qui n'est pas exécuté](#non-exécuté).

## Liste comparée aux jeux installés

`cargo test --release --locked --lib windows::launchers -- --ignored --nocapture` lit les lanceurs en
lecture seule et n'affiche que des nombres. La colonne « Attendu » vient d'une lecture séparée des
manifestes et du registre, en PowerShell.

| Lanceur | Attendu | Trouvé | Constat |
| --- | ---: | ---: | --- |
| Steam, deux bibliothèques | 7 | 7 | Huit manifestes, dont les redistribuables de Steam, écartés comme prévu. Cinq jeux ont un fichier proposé, deux demandent un choix. |
| GOG | 1 | 1 | Le jeu demande un choix de fichier. |
| Epic Games | 0 | 0 | Le lanceur est installé, sans dossier de manifestes. Non exécuté avec un jeu. |
| EA app, Ubisoft Connect, Battle.net | absents | absents | Non exécuté : ces lanceurs ne sont pas installés. |

La comparaison porte sur les nombres. Le fichier proposé n'a pas été comparé à celui que chaque jeu
ouvre vraiment, puisque l'essai n'en lance aucun.

## Durée de la recherche

Première lecture : 321 ms. Six lectures suivantes, fichiers en cache : de 79 à 85 ms. La première
lecture suit une compilation ; ce n'est pas une mesure disque froid après un redémarrage. Un jeu
ouvert par l'utilisateur tournait sur le PC pendant ces mesures.

## Réseau

`src/` n'utilise ni `std::net` ni une API réseau de Windows. L'exécutable de production ne contient
aucun des noms `ws2_32.dll`, `winhttp.dll`, `wininet.dll`, `urlmon.dll`, `WSAStartup` et
`getaddrinfo`.

Pendant une vraie recherche, jusqu'à l'affichage des huit jeux du PC, `Get-NetTCPConnection` et
`Get-NetUDPEndpoint` ont été lus 120 fois en 15 s pour les deux processus de l'application : aucune
connexion ni aucun port ouvert.

## Interface sur un Windows réel

Binaire release du correctif de la PR #95, `--demo`, données isolées, liste fictive de six jeux, échelle
125 %, thème sombre. Souris et clavier simulés par `SendInput`, arbre lu par UI Automation.

| Essai | Résultat |
| --- | --- |
| Souris : **Choisir parmi ces jeux**, deux cases, un fichier parmi deux, un plan, **Ajouter 2 jeux** | Réussi. Le pied demande le fichier, puis le plan, puis donne « 2 jeux choisis ». L'étape 1 devient « terminée » |
| Clavier seul : même parcours, puis **Confirmer** et **Activer l'automatisation** | Réussi. Le dialogue s'ouvre avec le focus dans **Filtrer les jeux** ; Espace coche, Espace ouvre une liste, ↓ et Entrée choisissent, Entrée valide |
| Réouverture du dialogue | Les deux jeux ajoutés sont cochés, indisponibles, avec « Déjà dans la liste » |
| Onglet **Applications ouvertes**, puis **Annuler** | Liste affichée ; le focus revient sur **Ajouter un logiciel** |
| Échelles 100, 150 et 200 %, thème clair, contraste élevé, changés pendant que l'application tourne | Lisibles, rien de coupé : [100 %](accessibility/gpui/aiguillage-scale-100.png), [150 %](accessibility/gpui/aiguillage-scale-150.png), [200 %](accessibility/gpui/aiguillage-scale-200.png), [clair](accessibility/gpui/aiguillage-theme-light.png), [contraste élevé](accessibility/gpui/aiguillage-theme-high-contrast.png) |
| « Taille du texte » de Windows à 200 %, à l'échelle 125 %, clavier seul | Textes et contrôles agrandis, rien de coupé. Chaque contrôle atteint par Tab est dans la fenêtre : [page](accessibility/gpui/texte-200-page.png), [dialogue](accessibility/gpui/texte-200-dialogue.png) |

**Défaut trouvé et corrigé (#99).** Avec un texte à 200 % ou dans une petite fenêtre, Tab donnait le focus
à des contrôles hors de la vue sans faire défiler la page.

**Défaut trouvé et corrigé (#95).** Une fenêtre ouverte derrière une autre, puis amenée au premier plan,
n'annonçait plus aucun contrôle : UI Automation gardait le focus sur la fenêtre.

**Narrateur.** Son récapitulatif donne « Ajouter un logiciel boîte de dialogue, Filtrer les jeux,
Modifier », puis « Jeux installés liste, Cendres du Nord case à cocher désactivé, GOG · C:\…\Cendres du
Nord\cendres.exe », « activé » après Espace, « Choisissez un plan. », et « Fichier d'Échos de Verre,
Choisir le fichier, zone de liste modifiable, réduit »
([capture](accessibility/gpui/jeux-narrator-recap.png)).

## Message « autre fichier »

Mode réel, données isolées, automatisation activée. Deux copies de `demo_target` dans un même dossier :
`Jeu.exe`, suivie avec le plan Haute performance, et `Jeu-DX12.exe`, déclarée comme autre fichier. Plan
initial et plan de retour : Utilisation normale. Le plan est lu par `powercfg`.

| Moment | **Garder Jeu.exe** | **Remplacer par Jeu-DX12.exe** |
| --- | --- | --- |
| 8 s après l'ouverture de `Jeu-DX12.exe` | Aucun message, plan inchangé | Aucun message, plan inchangé |
| 13 s | Message affiché, plan inchangé | Message affiché, plan inchangé |
| 3 s après la réponse | Message retiré, plan inchangé | Message retiré, Haute performance |
| 6 s après la fermeture | Plan inchangé | Utilisation normale |
| Configuration | `Jeu.exe` suivi, `Jeu-DX12.exe` n'est plus signalé | `Jeu-DX12.exe` suivi, `Jeu.exe` devient l'autre fichier |
| `Jeu-DX12.exe` rouvert, 13 s | Aucun message, plan inchangé | Haute performance, aucun message |

Plan initial relu à la fin des deux essais. [Capture du message](accessibility/gpui/autre-fichier-message.png) ;
son bandeau ocre vient de l'entrée de démarrage d'une autre copie, présente sur ce PC.

## Mémoire

Mémoire privée, relevés ponctuels pendant les essais ci-dessus, sauf la fenêtre fermée, mesurée par la
[campagne de T039](performance/campagne-20261222/README.md).

| État | Suivi | Fenêtre | Somme |
| --- | ---: | ---: | ---: |
| Dialogue ouvert sur la liste, première ouverture | 3,0 Mio | 95,9 Mio | 98,9 Mio |
| Dialogue rouvert après l'ajout de deux jeux | 2,9 Mio | 98,3 Mio | 101,2 Mio |
| **Modifier** ouvert, puis fermé | 2,9 Mio | 99,2 Mio | 102,1 Mio |
| Fenêtre fermée, 30 minutes, vingt règles | 4,1 Mio au plus | aucun processus | 4,1 Mio |
| Après une vraie recherche des jeux du PC, liste affichée | 10,3 Mio | 96,3 Mio | 106,6 Mio |

SC-004 fixe 100 Mio fenêtre ouverte **au repos**. Pendant l'usage des dialogues, ce seuil est dépassé de
1 à 7 Mio. La mesure au repos relève de T039.

## Captures

Les 106 captures de [gpui-screenshots](gpui-screenshots/) ont été régénérées et sont identiques, pixel par
pixel, à celles du dépôt.

## Non exécuté

- Jeux d'Epic Games, EA app, Ubisoft Connect et Battle.net : aucun jeu, ou lanceur absent.
- Comparaison du fichier proposé avec celui que chaque jeu ouvre vraiment : aucun jeu n'est lancé.
