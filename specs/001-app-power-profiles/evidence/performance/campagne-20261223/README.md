# Campagne de ressources du 23 décembre 2026 (T039)

Tous les états de [quickstart.md](../../../quickstart.md), sur la même version : code de #106 (`9f49aed`),
binaire de `scripts/build-release.ps1`, SHA-256
`80DA76309DCF7C28FD97D5CC3E186F45FC6C2912781974381CFF28F8CBD67E0E`. C'est aussi celui du
[paquet essayé](../../prototype-results.md#paquet-et-corrections-du-23-décembre-2026-t044-t080-t103).

Machine de référence : Ryzen 7 9800X3D, 16 processeurs logiques, 32 Go, Windows 11 Pro build 26300. Mode
réel, données isolées, vingt règles de 16 `alternatives` chacune, tous les fichiers présents sur le disque.
204 à 214 processus Windows pendant les mesures. 60 s de stabilisation, puis 30 minutes, un relevé toutes
les 5 s, par `scripts/measure-overhead.ps1`. Un `demo_target.exe` est ouvert pendant chaque mesure, sauf en
pause. Il n'est suivi que dans l'état « Logiciel suivi ouvert ».

## Fenêtre fermée

Avant chaque mesure, un relevé confirme qu'aucun processus de fenêtre n'existe.

| État | CPU moyen machine | Mémoire privée max | Handles min et max |
| --- | ---: | ---: | ---: |
| [Notification seule](notification-seule.json) | 0,027 % | 4,0 Mio | 193 et 195 |
| [Logiciel suivi ouvert](logiciel-suivi-ouvert.json), plan appliqué | 0,027 % | 4,1 Mio | 193 et 197 |
| [Après cent ouvertures et fermetures](apres-cent-cycles.json) | 0,027 % | 4,1 Mio | 193 et 193 |
| [Automatisation en pause](pause.json) | 0,0002 % | 3,4 Mio | 193 et 195 |
| Budget SC-004 | 0,1 % | 40 Mio | — |

## Fenêtre ouverte au repos

| Processus | CPU moyen machine | Mémoire privée max | Handles min et max |
| --- | ---: | ---: | ---: |
| [Suivi](fenetre-ouverte-suivi.json) | 0,021 % | 4,1 Mio | 199 et 199 |
| [Fenêtre](fenetre-ouverte-fenetre.json) | 0,081 % | 93,9 Mio | 486 et 502 |
| Somme | 0,102 % | 98,0 Mio | — |
| Budget SC-004 | aucun pour la fenêtre | 100 Mio | — |

La somme de la mémoire additionne les deux maximums. La marge est de 2 Mio seulement. Le CPU de la fenêtre
est régulier, 0,3 à 1,2 s par minute pendant les 30 minutes : une fenêtre laissée ouverte travaille un peu,
même au repos. La cause n'a pas été cherchée. SC-004 ne fixe le plafond de 0,1 % que fenêtre fermée.

## Cent cycles de fenêtre (SC-007)

Cent ouvertures par l'icône, cent fermetures, dans le même processus de suivi que la mesure « Notification
seule ». Aucun processus de fenêtre ne reste.

| Comparaison avec la notification seule | Avant | Après | Limite d'écart |
| --- | ---: | ---: | ---: |
| Mémoire privée moyenne | 3,71 Mio | 3,79 Mio | 5 Mio |
| Mémoire privée maximale | 3,99 Mio | 4,10 Mio | 5 Mio |
| Handles, maximum | 195 | 193 | 10 |

## Non exécuté

- Trace ETW de l'absence de rendu fenêtre fermée. Le processus de fenêtre, seul à dessiner, n'existe plus à
  ce moment-là.
