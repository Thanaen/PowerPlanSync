# Taille de l'exe

Mesuré le 22 décembre 2026 sur `windows-latest` (GitHub Actions), commit `5b32217`.

## Méthode

`scripts/measure-exe-size.ps1` construit `power-plan-sync.exe` en release, avec les options de
`scripts/build-release.ps1` (chemins remappés, `/PDBALTPATH`), une fois par variante du profil
release. Chaque variante est réglée par variables `CARGO_PROFILE_RELEASE_*`, sans toucher à
`Cargo.toml`, dans son propre dossier cible. Le workflow **Mesures**
(`.github/workflows/perf.yml`) le lance sur demande, ou quand le banc change :

```
pwsh ./scripts/measure-exe-size.ps1
```

La taille d'un même binaire ne varie pas d'une construction à l'autre : une construction par
variante suffit. La durée de construction, donnée à titre indicatif, varie d'un exécuteur à
l'autre.

## Résultats

| Variante | Réglages | Taille (octets) | Écart | Construction (s) |
| --- | --- | ---: | ---: | ---: |
| actuel | défauts de Cargo (pas de LTO, 16 unités) | 15 098 880 | — | 293 |
| lto-thin | `lto = "thin"`, `codegen-units = 1` | 13 330 432 | −11,7 % | 254 |
| lto-fat | `lto = "fat"`, `codegen-units = 1` | 12 850 688 | −14,9 % | 322 |

## Ce qui limite

Les ressources incluses dans l'exe (polices Barlow, 534 Ko, icône de l'application, 16 Ko, et
pictogrammes SVG, 10 Ko) pèsent environ 4 % du total. Le reste vient du code et de ses données,
dont GPUI et son rendu Direct3D 11 ; la part de chaque crate n'a pas été mesurée
(`cargo bloat --release --crates` sous Windows la donnerait). Le profil release ne fait que
mieux élaguer ce code.

## Décision

Le meilleur réglage gagne 14,9 %, sous le seuil de 20 % fixé pour changer le code : le profil
release reste celui de Cargo. Un ordre de grandeur demanderait de retirer du code de GPUI ou
de ses dépendances, ce qui sort du cadre de ce secteur.

## Pistes écartées

- `opt-level = "s"` ou `"z"` : réduit la taille au prix de la vitesse du rendu, non mesurée ici.
- `panic = "abort"` : change le comportement en cas de panique.
- `strip` : sans effet notable sous Windows, où les symboles sont déjà dans le PDB séparé.
