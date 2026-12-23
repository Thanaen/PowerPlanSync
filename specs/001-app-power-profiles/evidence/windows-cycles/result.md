# Cent cycles Windows sur l'application intégrée

Le 20 septembre 2026, `scripts/verify-windows.ps1` a exécuté 100 cycles réels.
Le témoin léger est resté actif au moins dix secondes par cycle. Aucun jeu n'a été lancé.
Le rapport brut est [v1-100-cycles.json](v1-100-cycles.json).

| Mesure | Résultat | Limite SC-002 |
|---|---:|---:|
| Cycles réussis | 100 sur 100 | 100 |
| Activation p95 depuis la création réelle | 1 007,464 ms | 2 000 ms |
| Retour p95 depuis la sortie réelle | 4 056,666 ms | 5 000 ms |

L'essai utilise le binaire copié dans `.audit/tested-v1`, SHA-256
`FC694AD160EE968CD99D53359ADD5DB8D18751631D0E7676BF62115B561C42DB`.
Il comprend le moteur intégré et les corrections de session jusqu'à `165f984`.
Les corrections suivantes de présentation et de libération des ressources après
un échec d'initialisation ne sont pas couvertes par ce hash.

Le plan cible était Utilisation normale et le retour était Haute performance,
également actif avant l'essai. Windows a confirmé ce plan final. L'application
fonctionnait avec les droits ordinaires du compte interactif, hors du bac à sable
de l'agent. La machine est Windows 11 25H2, build 26200, Ryzen 7 9800X3D,
16 processeurs logiques et 32 Go de mémoire.

Les phases de sortie varient naturellement entre les observations. Aucun
décalage de phase déterministe n'est imposé par ce script. Ce résultat valide les
cent transitions SC-002, pas cent parcours d'interface ni un gain de performances.

## Lancements décalés, le 22 décembre 2026

Les campagnes précédentes lançaient chaque témoin juste après la fin du cycle d'avant, donc presque
toujours au même instant de la seconde de sondage. `scripts/verify-windows.ps1` ajoute maintenant un
décalage au lancement. Les cent décalages vont de 20 à 999 ms.

**Limite.** Dans cette campagne, le décalage de la durée de vie annulait celui du lancement (617 + 383 =
1000). Les sorties sont donc toutes tombées au même instant de la seconde de sondage : les retours
ci-dessous ne représentent qu'une phase. Les cas de
[verify-behaviors](../behaviors/20261222-191505-bc53bc7c/result.json) montrent que le retour varie avec
elle, de 3 241 à 4 117 ms. Le script a été corrigé, puis la campagne
refaite le [23 décembre](#lancements-et-sorties-décalés-le-23-décembre-2026) (T040).

Plan cible Haute performance, retour Utilisation normale, également actif avant l'essai. Rapport :
[v1-100-cycles-20261222.json](v1-100-cycles-20261222.json). Même binaire que la
[campagne de ressources](../performance/campagne-20261222/README.md).

| Mesure | Résultat | Limite SC-002 |
|---|---:|---:|
| Cycles réussis | 100 sur 100 | 100 |
| Activation, médiane | 624 ms | |
| Activation p95 depuis la création réelle | 1 030 ms | 2 000 ms |
| Activation la plus longue | 1 130 ms | |
| Retour, médiane | 3 999 ms | |
| Retour p95 depuis la sortie réelle | 4 031 ms | 5 000 ms |
| Retour le plus long | 4 072 ms | |

L'activation varie de 91 à 1 130 ms, soit la seconde de sondage : les décalages la couvrent bien. Le retour
va de 3 753 à 4 072 ms, pour la seule phase mesurée.
Pendant la campagne, la mémoire privée de l'application passe de 3,1 à 3,3 Mio et ses handles de 204 à 201.

## Lancements et sorties décalés, le 23 décembre 2026

Même protocole, avec le script corrigé. Les fins de témoin tombent maintenant dans toute la seconde, de 17
à 996 ms, avec 51 ms au plus entre deux instants voisins. Rapport :
[v1-100-cycles-20261223.json](v1-100-cycles-20261223.json).

Binaire de #105 (`249b1bd`), SHA-256 `2340270762823577F646FDC4454C18EA79FBFE5D4EC22AC09401EF41B9065DC9`.
#106, fusionnée pendant la campagne, ne change pas la décision du plan pendant le suivi. Ses neuf cas de
[verify-behaviors](../behaviors/20261223-013510-c83a76d9/result.json) réussissent aussi ; les cent cycles n'ont
pas été refaits dessus.

| Mesure | Résultat | Limite SC-002 |
|---|---:|---:|
| Cycles réussis | 100 sur 100 | 100 |
| Activation, médiane | 590 ms | |
| Activation p95 depuis la création réelle | 1 039 ms | 2 000 ms |
| Activation la plus longue | 1 120 ms | |
| Retour le plus court | 3 212 ms | |
| Retour, médiane | 3 724 ms | |
| Retour p95 depuis la sortie réelle | 4 171 ms | 5 000 ms |
| Retour le plus long | 4 221 ms | |

La mémoire privée de l'application passe de 3,1 à 3,3 Mio, avec un maximum de 3,7 Mio, et ses handles de
202 à 201. Le plan initial, Utilisation normale, est rétabli.
