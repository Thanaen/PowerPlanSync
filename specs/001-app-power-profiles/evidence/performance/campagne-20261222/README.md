# Campagne de ressources du 22 décembre 2026 (T039)

Remplacée par la [campagne complète du 23 décembre](../campagne-20261223/README.md), sur la version suivante.

Machine de référence : Ryzen 7 9800X3D, 16 processeurs logiques, 32 Go, Windows 11 Pro build 26300. Mode
réel, données isolées, vingt règles de 16 `alternatives` chacune, tous les fichiers présents sur le disque.
235 à 248 processus Windows pendant les mesures. 60 s de stabilisation, puis 30 minutes, un relevé toutes
les 5 s, par `scripts/measure-overhead.ps1`.

Binaire release, SHA-256 `38E19BB7476E6EB8C33091D80B5AF5E09FCD4080AB688416440C0B3DF6747E4A`. Il
contient le comportement de #101, sans le texte affiché quand le plan de retour disparaît pendant un cycle.
Avant chaque mesure, un relevé confirme qu'aucun processus de fenêtre n'existe.

| État, fenêtre fermée | CPU moyen machine | Mémoire privée max | Handles min et max |
| --- | ---: | ---: | ---: |
| Logiciel suivi ouvert, plan appliqué | 0,031 % | 4,1 Mio | 193 et 197 |
| Automatisation en pause | 0,00005 % | 3,4 Mio | 193 et 195 |
| Budget SC-004 | 0,1 % | 40 Mio | — |

En pause, le temps processeur total des 30 minutes est de l'ordre de 16 ms : le suivi des processus est
bien arrêté.

## Non exécuté à ce jour

- Notification seule, automatisation active, sans logiciel suivi ouvert.
- Fenêtre ouverte au repos, suivi et fenêtre additionnés.
- Notification seule après cent ouvertures et fermetures de la fenêtre (SC-007).
- Trace ETW de l'absence de rendu fenêtre fermée. Le processus de fenêtre n'existe plus à ce moment-là.
