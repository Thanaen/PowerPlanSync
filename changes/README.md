# Notes de version

Chaque PR dont le titre commence par `feat(app)`, `fix(app)`, `perf(app)`,
`feat(interface)` ou `fix(interface)` ajoute un fichier `changes/<sujet>.md` de deux lignes :

```
fr: L’application démarre deux fois plus vite.
en: The app starts twice as fast.
```

Chaque ligne dit en une phrase simple, sans jargon, ce qui change pour l’utilisateur.
En français, l’apostrophe est typographique (’). Les PR `build`, `chore`, `refactor`,
`docs`, `ci`, `test`, `site` et Dependabot n’en ont pas.

Le check **Notes de version** de la CI valide ces fichiers et exige le fichier sur les PR
concernées.

## Publier une version

1. Ouvrir une PR `build(app): publier la version X.Y.Z` qui change `version` dans `Cargo.toml` et
   `Cargo.lock`, et retire de `changes/` les fichiers déjà publiés par la version précédente.
2. La fusionner. Le workflow **Publication** teste, construit et assemble le paquet, puis publie la
   version `vX.Y.Z` avec l'archive, son empreinte et `update.json`. Les applications installées
   se mettent à jour dans la journée.

`python3 scripts/changes.py notes --since <tag précédent>` assemble les sections « En bref » et
« In short » avec les fichiers ajoutés depuis ce tag, puis la liste des commits sans ceux du site.
La première version n'a pas de tag précédent : elle reprend tous les fichiers, sans les commits.
