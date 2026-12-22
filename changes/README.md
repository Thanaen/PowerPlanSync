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
concernées. À la release, `python3 scripts/changes.py notes --since <tag précédent>`
assemble les sections « En bref » et « In short », puis la liste des commits sans ceux du
site. Les fichiers publiés sont ensuite retirés de `changes/` dans la PR de version.
