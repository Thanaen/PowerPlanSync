# Cycle de l'exécutable témoin (T041)

Date : 22 décembre 2026, machine de référence de [us1.md](us1.md). Aucun jeu n'a été lancé : le logiciel
suivi est `demo_target.exe`, qui dort pendant une durée bornée. Ces essais ne prouvent ni la compatibilité
avec un jeu, ni celle avec un anti-triche, ni un gain de performances.

Plan initial et plan de retour : Utilisation normale. Plan cible : Haute performance. Le plan initial a été
rétabli et relu à la fin de chaque essai.

## Activation, maintien et retour

`scripts/verify-behaviors.ps1 -AllowPowerSwitch`, un dossier de données par cas. Les délais partent de la
création ou de la sortie réelle du processus, pas de sa détection. Rapport :
[result.json](behaviors/20261222-191505-bc53bc7c/result.json).

| Cas | Activation | Maintien | Retour |
| --- | ---: | --- | ---: |
| Deux instances | 560 ms | Le plan reste après la fin de la première | 3 241 ms après la dernière |
| Lanceur qui reste ouvert | 638 ms | Dix secondes, pendant la vie de l'enfant suivi | 3 735 ms, lanceur encore ouvert |
| Arrêt forcé du témoin | 657 ms | — | 4 117 ms |
| Homonyme dans un autre dossier | aucune | Plan inchangé pendant dix secondes | — |

Le retour inclut la grâce de trois secondes. [Cent cycles](windows-cycles/result.md) donnent la
distribution des activations.

Le 23 décembre, les neuf cas du script réussissent sur `9f49aed`
([result.json](behaviors/20261223-013510-c83a76d9/result.json)), dont deux nouveaux :

| Cas | Résultat |
| --- | --- |
| Redémarrage court | Le témoin rouvre 1 566 ms après sa fermeture : le plan cible reste actif sans interruption, puis le retour suit la dernière fermeture de 3 236 ms |
| Plan cible déjà actif | Aucun changement au lancement, puis retour au plan choisi 3 970 ms après la fermeture |

## Maintien long et coût

Le témoin est resté ouvert 31 minutes, relancé en recouvrement toutes les 4 min 30 pour que le chemin
suivi ait toujours une instance. Vingt règles de 16 `alternatives`, fenêtre fermée. Le plan lu au début et à
la fin de la mesure est Haute performance. Le journal de l'application ne note aucun autre plan entre les
deux. Après la dernière fermeture, le retour à Utilisation normale est confirmé et le journal de
récupération est vide.

| Mesure du processus de suivi, 30 minutes | Résultat | Budget |
| --- | ---: | ---: |
| CPU moyen de la machine | 0,031 % | 0,1 % |
| Mémoire privée maximale | 4,1 Mio | 40 Mio |
| Handles, minimum et maximum | 193 et 197 | — |

Échantillons : [logiciel-suivi-ouvert.json](performance/campagne-20261222/logiciel-suivi-ouvert.json).
