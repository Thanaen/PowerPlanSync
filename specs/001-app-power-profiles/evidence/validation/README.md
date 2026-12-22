# Preuves du premier lot

`fmt.txt` est vide parce que le contrôle de formatage a réussi sans sortie.
`tests.txt`, `clippy.txt` et `release-build.txt` proviennent de la vérification de la racine.
Les sources du worktree de construction et du checkout principal sont identiques pour ce lot.

`read-only/` contient la vérification du témoin sans changement de plan.
`power-cycles/` contient les trois cycles réels et les plans avant/après.
`mutex-conflict.txt` démontre le refus d'un second contrôleur avant écriture.

Le wrapper reproductible est `scripts/verify-prototypes.ps1`. Les bascules nécessitent
`-AllowPowerSwitch` et s'exécutent une seule séance à la fois. Les chemins temporaires du témoin
sont créés pour chaque exécution puis nettoyés. Aucun test ne lance Battlefield.

# Reprise des cas du guide (T040)

État au 22 décembre 2026, sur l'interface GPUI et la machine de référence. Chaque ligne renvoie à une
section de [quickstart.md](../../quickstart.md).

| Section du guide | Résultat | Preuve |
| --- | --- | --- |
| Préparer l'environnement | Format, Clippy et tests réussis sur ce PC et dans la CI Windows | CI de chaque PR |
| Vérifier l'interface isolée | Réussi, sauf le déplacement entre deux écrans : un seul écran | [prototype-results.md](../prototype-results.md), [installed-games.md](../installed-games.md) |
| Vérifier les jeux installés | Réussi pour Steam et GOG ; les autres lanceurs n'ont aucun jeu ici | [installed-games.md](../installed-games.md) |
| Prouver le cycle complet, étapes 1 à 5 | Réussi | [fixture-validation.md](../fixture-validation.md) |
| Étape 6, plan cible déjà actif | Automatisé seulement : `already_active_still_returns_to_explicit_frozen_plan`. Essai réel ajouté à `verify-behaviors.ps1`, non exécuté (T040) | [us2.md](../us2.md) |
| Étape 7, cent cycles | 100 sur 100 avec lancements décalés ; sorties décalées à refaire (T040) | [windows-cycles/result.md](../windows-cycles/result.md) |
| Vérifier les protections | Réussi, sauf batterie, veille et changement de session : non exécuté (T027) | [us2.md](../us2.md) |
| Mesurer la consommation et la stabilité | Deux états mesurés, trois à faire (T039) | [performance/campagne-20261222](../performance/campagne-20261222/README.md) |
| Vérifier l'exécutable témoin | Réussi, sauf le redémarrage court : essai ajouté à `verify-behaviors.ps1`, non exécuté (T040) | [fixture-validation.md](../fixture-validation.md) |
| Essai par cinq personnes | Non exécuté (T042) | — |
