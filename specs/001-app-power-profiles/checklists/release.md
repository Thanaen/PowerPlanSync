# État de validation avant livraison

État au 24 décembre 2026. La version 0.1.0 est publiée, sur décision du responsable produit. Cette
checklist n'autorise pas la suivante : elle se décide en changeant la version (D21). Une case n'est cochée qu'avec sa preuve.

## Vérifié

- [x] Moteur, stockage, adaptateurs Windows et interface GPUI intégrés.
- [x] Format, Clippy et tests réussis sous Windows, en local et dans la CI.
- [x] Cent cycles réels, lancements et sorties décalés, plan initial restauré ([résultat](../evidence/windows-cycles/result.md)).
- [x] Instances, homonyme, lanceur, arrêt forcé, redémarrage court, plan cible déjà actif, choix manuel et récupération ([témoin](../evidence/fixture-validation.md), [protections](../evidence/us2.md)).
- [x] Clavier, Narrateur, thèmes, contraste élevé, échelles de 100 à 200 % et texte à 200 % ([essais](../evidence/installed-games.md)). Chaque réglage a été essayé, pas toutes leurs combinaisons.
- [x] Démarrage avec Windows activé, puis désactivé ([essai](../evidence/prototype-results.md)).
- [x] Jeux installés et message « autre fichier » ([essais](../evidence/installed-games.md)).
- [x] Données locales et diagnostics bornés ([audit](../evidence/privacy.md)). Depuis D21, seule la recherche de mise à jour utilise le réseau.
- [x] Licence MIT, notices des dépendances à jour et contrôlées à l'assemblage du paquet.
- [x] Ressources de 30 minutes dans chaque état et cent cycles de fenêtre, dans les budgets ([campagne](../evidence/performance/campagne-20261223/README.md)). Fenêtre ouverte, la marge de mémoire est de 2 Mio.
- [x] Paquet construit par `scripts/build-release.ps1`, assemblé, puis essayé depuis son archive ([essais](../evidence/prototype-results.md#paquet-et-corrections-du-23-décembre-2026-t044-t080-t103)).
- [x] Dernières passes `speckit-analyze` et `speckit-converge` : les écarts T101 à T115 sont corrigés. Les corrections de T110 à T115 ont été relues dans #106, sans nouvelle passe complète.
- [x] Version 0.1.0 publiée par le workflow, puis mise à jour réelle vers elle et retour arrière ([essais](../evidence/prototype-results.md#mise-à-jour-réelle-du-24-décembre-2026-t122)).

## À faire avec une personne ou un autre matériel

- [ ] Batterie, avec son message et le changement de source en pause, veille et seconde session Windows (T027, T070).
- [ ] Passage d'un écran à un autre (T048).
- [ ] Ressenti des animations (T069).
- [ ] Parcours initial par cinq personnes non spécialistes (T042).
- [ ] Windows 11 24H2 (T045).
- [ ] Jeux d'Epic Games, EA app, Ubisoft Connect et Battle.net sur un PC qui en a.
