# Bascule de plan d'alimentation

Chiffres de la campagne de cent cycles du 23 décembre 2026 sur un Windows 11 réel
([result.md](../../specs/001-app-power-profiles/evidence/windows-cycles/result.md#lancements-et-sorties-décalés-le-23-décembre-2026),
rapport [v1-100-cycles-20261223.json](../../specs/001-app-power-profiles/evidence/windows-cycles/v1-100-cycles-20261223.json)).
Binaire de #105 (`249b1bd`). Plan cible Haute performance, retour Utilisation normale.

## Méthode

```
pwsh scripts/verify-windows.ps1 -AllowPowerSwitch -Cycles 100
```

Cent cycles de l'exécutable témoin, actif au moins dix secondes. Les lancements sont décalés de 20 à
999 ms et les fins de témoin tombent de 17 à 996 ms dans la seconde de sondage. Le script change le
plan réel du PC et rétablit le plan initial à la fin. Les durées partent de la création ou
de la fin réelle du processus et s'arrêtent quand Windows confirme le nouveau plan.

## Résultats

| Mesure | Plus court | Médiane | p95 | Plus long | Budget SC-002 (p95) |
| --- | ---: | ---: | ---: | ---: | ---: |
| Activation | 91 ms | 590 ms | 1 039 ms | 1 120 ms | 2 000 ms |
| Retour | 3 212 ms | 3 724 ms | 4 171 ms | 4 221 ms | 5 000 ms |

Cent cycles sur cent réussissent. La campagne du 22 décembre donne les mêmes ordres de grandeur
(activation médiane 624 ms, p95 1 030 ms).

## Ce qui limite

- **Activation.** La liste des processus est lue une fois par seconde (D03 de
  [research.md](../../specs/001-app-power-profiles/research.md)). L'attente du prochain sondage, entre 0
  et 1 s, fait presque toute la durée : la médiane tombe au milieu de la seconde. Dans le cycle le plus rapide,
  écrire le plan et lire sa confirmation a pris au plus 91 ms, relevé du script compris (il lit le
  plan toutes les 50 ms). Ce chiffre ne borne que ce cycle : un autre peut avoir une écriture plus
  longue et une attente de sondage plus courte.
- **Retour.** La spécification impose trois secondes sans instance avant le retour (FR-007, scénario 3 de
  US1). S'y ajoutent l'attente du sondage qui voit la fin, puis l'écriture. 3 s de grâce, plus 0 à 1 s
  de sondage, donnent la plage mesurée de 3,2 à 4,2 s.

## Décision

Pas de changement de code. Les deux budgets de SC-002 sont tenus avec de la marge (961 ms et 829 ms au
p95). Le retour ne peut pas descendre sous les trois secondes voulues par FR-007. Seule l'activation
pourrait gagner un ordre de grandeur, et seulement en quittant le sondage.

## Pistes écartées

- **Sonder plus souvent.** Quatre lectures par seconde diviseraient environ par quatre l'attente de
  l'activation, mais coûteraient quatre fois plus de réveils et de processeur au repos, ce que
  [detection-jeux.md](detection-jeux.md) vient de réduire. Le gain ne serait pas d'un ordre de grandeur.
- **Événements de démarrage par ETW.** Ils supprimeraient l'attente, mais le fournisseur noyau des
  processus demande des droits d'administrateur, que l'application ne demande pas.
- **Événements WMI (`Win32_ProcessStartTrace`, `__InstanceCreationEvent`).** Le premier demande aussi
  des droits élevés ; le second sonde lui-même à intervalle fixe et ajoute COM, sans chemin fiable dans
  l'événement (D03).
