# Mémoire au repos

Chiffres de la campagne du 23 décembre 2026 sur un Windows 11 réel
([campagne-20261223](../../specs/001-app-power-profiles/evidence/performance/campagne-20261223/README.md)),
binaire de `scripts/build-release.ps1` (code de `9f49aed`). 30 minutes par état, un relevé toutes les
5 s, par `scripts/measure-overhead.ps1`.

## Méthode

```
pwsh scripts/measure-overhead.ps1 -ProcessId <pid> -ExecutablePath <exe> -WindowState hidden -OutputDirectory <dossier> -WarmupSeconds 60 -SampleIntervalMilliseconds 5000
pwsh scripts/measure-overhead.ps1 -ProcessId <pid> -ExecutablePath <exe> -WindowState open -OutputDirectory <dossier> -WarmupSeconds 60 -SampleIntervalMilliseconds 5000
```

La première commande mesure le processus de suivi dans les états sans fenêtre. La seconde est lancée
fenêtre ouverte, une fois sur le processus de suivi et une fois sur le processus `--window`.

La mémoire privée est la mesure retenue : elle ne dépend pas de ce que Windows retire du jeu de travail.

## Résultats

| Processus et état | Mémoire privée max | Budget SC-004 |
| --- | ---: | ---: |
| Suivi, notification seule | 4,0 Mio | 40 Mio |
| Suivi, logiciel suivi ouvert | 4,1 Mio | 40 Mio |
| Suivi, en pause | 3,4 Mio | 40 Mio |
| Suivi, fenêtre ouverte | 4,1 Mio | — |
| Fenêtre ouverte au repos | 93,9 Mio | — |
| Suivi + fenêtre | 98,0 Mio | 100 Mio |

## Ce qui limite

Fenêtre fermée, le processus de suivi occupe dix fois moins que son budget : un gain n'y changerait
rien pour l'utilisateur. Fenêtre ouverte, tout vient du processus `--window` (GPUI, Direct3D 11,
polices), et il ne reste que 2 Mio de marge. Sa répartition n'est pas mesurée : elle demande VMMap
sur un Windows réel.

## Décision

Aucun changement de code sans savoir ce qui occupe les 94 Mio. La répartition et les mesures à
plusieurs échelles d'affichage sont demandées dans #108. Le secteur sera repris avec ces chiffres.

## Pistes écartées

- Réduire le processus de suivi : déjà à 4 Mio.
- Agir à l'aveugle sur la fenêtre (moins de polices, atlas plus petit) : sans répartition mesurée,
  le gain ne peut pas être établi.
