# Détection des jeux lancés

Chantier fait par [#120](https://github.com/Thanaen/PowerPlanSync/pull/120), le 25 décembre 2026, sur un
PC de développement en service : Windows 11 build 26300, 295 à 301 processus, version optimisée.

## Méthode

Les médianes viennent de mesures faites pour #120 sur ce PC. Le banc qui les a produites n'a pas été
versionné : aucune commande du dépôt ne les refait telles quelles. Le seul garde-fou versionné est le
test décrit plus bas, qui vérifie le résultat et non le temps.

## Limite trouvée

Le suivi lit la liste des processus une fois par seconde. Toolhelp (`CreateToolhelp32Snapshot`) relève
aussi chaque thread du PC à chaque appel, alors que le suivi n'utilise que les processus.

## Changement

Le suivi lit la liste de base de Windows (`SystemBasicProcessInformation`), disponible à partir de la
version 26100.4770. Microsoft la recommande aussi parce qu'elle évite de réveiller les processeurs au
repos. Sur une version plus ancienne, ou si la réponse n'a pas la forme attendue, il garde Toolhelp. La
lecture n'ouvre aucun processus et ne demande aucun droit de plus.

## Résultats

Médianes, même PC, même binaire optimisé avant et après :

| Mesure | Avant | Après |
| --- | ---: | ---: |
| Liste de 295 à 301 processus, appels espacés de 300 ms | 5,2 ms | 0,23 ms |
| Liste d'environ 565 processus, appels enchaînés | 4,2 ms | 0,13 ms |
| Tour de suivi, 20 logiciels, une fois par seconde | 6,0 ms | 0,85 ms |
| Tour de suivi, 100 logiciels | 6,6 ms | 1,1 à 1,5 ms |

La lecture est 22 fois plus rapide. En valeur absolue, le gain est d'environ 5 ms par seconde : le
budget processeur de SC-004 était déjà tenu.

## Pistes écartées

Aucune n'est consignée dans #120. La liste de base suffit : le tour de suivi restant (0,85 ms par
seconde) pèse peu face au budget processeur de SC-004, déjà tenu avant le changement.

## Garde-fou

Un test compare la nouvelle liste à Toolhelp (mêmes processus, mêmes noms) et fait grandir un tampon trop
petit. Sur un Windows plus ancien, il s'arrête sans rien vérifier.

## Reste à faire sur un Windows réel

- Refaire la campagne de trente minutes de SC-004 avec ce binaire (`scripts/measure-overhead.ps1`, voir
  [memoire-repos.md](memoire-repos.md) pour les paramètres).
- Essayer le repli Toolhelp sur un Windows 11 antérieur à 26100.4770.
