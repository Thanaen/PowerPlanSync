# Réveils du processeur au repos

Secteur documenté le 2 janvier 2027, sans changement de code. Il rassemble ce que mesure déjà la campagne
de ressources du 23 décembre 2026 et ce que le code réveille à intervalle fixe. Le nombre de réveils n'a
jamais été compté : il demande un Windows réel (#133).

## Méthode

Chiffres de la [campagne du 23 décembre](../../specs/001-app-power-profiles/evidence/performance/campagne-20261223/README.md) :
code de #106 (`9f49aed`), avant #120, machine de référence à 16 processeurs logiques, vingt règles,
204 à 214 processus. Chaque état est mesuré 30 minutes après 60 s de stabilisation, un relevé toutes
les 5 s :

```powershell
pwsh scripts/measure-overhead.ps1 -ProcessId <pid> -ExecutablePath target\release\power-plan-sync.exe `
  -WindowState hidden -OutputDirectory <dossier> -WarmupSeconds 60 -SampleIntervalMilliseconds 5000
```

Le CPU est la part de la machine entière (les 16 processeurs). Une seule exécution par état : la
dispersion donnée est celle des 361 relevés de 5 s d'une exécution, pas celle de plusieurs exécutions.
La colonne « sur un cœur » est calculée, pas mesurée : CPU de la machine × 16 processeurs × 10, en
millisecondes de CPU par seconde.

## Chiffres

| État | CPU moyen | p95 des relevés | Maximum d'un relevé | Soit, sur un cœur |
| --- | ---: | ---: | ---: | ---: |
| Notification seule | 0,027 % | 0,039 % | 0,078 % | 4,2 ms par seconde |
| Logiciel suivi ouvert | 0,027 % | 0,058 % | 0,078 % | 4,3 ms par seconde |
| Automatisation en pause | 0,0002 % | 0 % | 0,020 % | 0,03 ms par seconde |
| Fenêtre ouverte, processus de fenêtre | 0,081 % | 0,507 % | 0,646 % | 13 ms par seconde |
| Budget SC-004, fenêtre fermée | 0,1 % | — | — | 16 ms par seconde |

## Ce qui réveille le processus de suivi

- **Le sondage des processus**, une fois par seconde quand l'automatisation tourne (`next_poll` dans
  `src/runtime.rs`). C'est presque tout le CPU : en pause, sans sondage, il tombe de 0,027 % à 0,0002 %.
  #120 a depuis ramené un tour de suivi de 6,0 à 0,85 ms ([detection-jeux.md](detection-jeux.md)) ; la
  campagne n'a pas été refaite après.
- **L'écoute de réouverture**, qui attend son signal par tranches de 250 ms pour relire un drapeau
  d'arrêt (`OpenListener::start` dans `src/runtime.rs`). En mode réel, son thread redevient prêt quatre fois par
  seconde dans tous les états, pause comprise. Son coût en CPU se perd dans les 0,0002 % de la pause.
  Un tel réveil du thread ne fait pas toujours sortir un cœur de son état de repos : seule une trace
  le dira.

Le processus de fenêtre travaille aussi au repos : 0,3 à 1,2 s de CPU par minute. La cause n'a pas été
cherchée, et SC-004 ne fixe pas de budget pour lui.

## Décision

Pas de changement de code. Le budget de SC-004 est tenu avec une marge de 73 % avant même #120, et
aucun gain n'est mesurable sans compter les sorties de repos des cœurs. Changer l'écoute de réouverture sans chiffre avant
et après irait contre la méthode des chantiers.

## Pistes écartées pour l'instant

- Attendre le signal de réouverture et un événement d'arrêt ensemble, sans délai : supprimerait les
  quatre réveils par seconde de l'écoute. À faire si la trace de #133 montre que ce thread cause la plupart des sorties de repos en pause.
- Espacer le sondage des processus : allongerait l'activation d'autant (voir
  [bascule-plan.md](bascule-plan.md)), pour un CPU déjà sous le budget.

## Reste à faire sur un Windows réel

La checklist est dans #133. Les compteurs `Context Switches/sec` par thread donnent l'activité de chaque
thread, mais ils comptent aussi les fins de quantum et les passages d'un thread à l'autre. Les sorties de
repos se lisent dans une trace ETW (WPR, profil CPU, en administrateur), dans la vue
`CPU Usage (Precise)` de WPA : changements de contexte dont `PrevCState` n'est pas 0, groupés par
`NewThreadId`, à croiser avec la vue `CPU Idle States`. Ensuite, refaire la campagne de 30 minutes sur
le code d'après #120.
