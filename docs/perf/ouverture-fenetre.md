# Ouverture de la fenêtre

Seule mesure disponible : 31 octobre 2026, machine de référence, binaire release du code de T080,
vérifié par T081 (avant l'identité Aiguillage). Détails dans
[prototype-results.md](../../specs/001-app-power-profiles/evidence/prototype-results.md#vérification-windows-du-processus-séparé-t081),
données dans
[open-time.json](../../specs/001-app-power-profiles/evidence/performance/split-20261031/open-time.json).

## Méthode

Signal de réouverture (second lancement), puis interrogation UI Automation toutes les 20 ms jusqu'à
l'apparition de la fenêtre, 10 ouvertures. Le banc de cette mesure n'a pas été versionné : aucune
commande du dépôt ne la refait telle quelle. Son ajout est la première case de #125.

## Résultats

| Mesure | Valeur |
| --- | ---: |
| Médiane | 234,5 ms |
| Minimum | 57 ms |
| Maximum | 247 ms |

`open-time.json` indique 227 ms : c'est l'échantillon du milieu par le bas, pas la moyenne des deux
échantillons du milieu (227 et 242 ms). Neuf essais sur dix tombent entre 189 et 247 ms. L'essai à
57 ms n'est pas expliqué. Aucun budget de la spécification ne porte sur ce temps.

## Ce qui limite

Chaque ouverture lance un nouveau processus `power-plan-sync.exe --window` (D18 de
[research.md](../../specs/001-app-power-profiles/research.md)). Le temps couvre donc le lancement du
processus, le démarrage de GPUI et de Direct3D 11, puis la première image. La part de chacun n'a pas
été mesurée.

## Décision

Pas de changement de code. Le chiffre date d'avant l'identité Aiguillage, et rien ne dit quelle
étape domine. Un gain d'un ordre de grandeur demande d'abord la ventilation demandée dans #125, sur un
Windows réel.

## Pistes écartées

- **Garder un processus de fenêtre caché prêt à s'afficher.** L'ouverture serait presque immédiate,
  mais ce processus pèse environ 90 Mio au repos ([memoire-repos.md](memoire-repos.md)), alors que
  SC-004 donne 40 Mio au suivi seul. D18 sépare justement la fenêtre pour libérer cette mémoire.
- **Mesurer sous Linux.** L'exécutable Linux ne contient pas l'interface GPUI : aucun chiffre utile.
