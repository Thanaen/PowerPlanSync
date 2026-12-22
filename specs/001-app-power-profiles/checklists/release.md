# État de validation avant livraison

État au 22 décembre 2026. Cette checklist n'autorise pas une distribution publique : la publication est
décidée séparément. Une case n'est cochée qu'avec sa preuve.

## Vérifié

- [x] Moteur, stockage, adaptateurs Windows et interface GPUI intégrés.
- [x] Format, Clippy et tests réussis sous Windows, en local et dans la CI.
- [x] Cent cycles réels à lancements décalés, plan initial restauré ([résultat](../evidence/windows-cycles/result.md)).
- [x] Instances, homonyme, lanceur, arrêt forcé, choix manuel et récupération ([témoin](../evidence/fixture-validation.md), [protections](../evidence/us2.md)).
- [x] Clavier, Narrateur, thèmes, contraste élevé, échelles de 100 à 200 % et texte à 200 % ([essais](../evidence/installed-games.md)). Chaque réglage a été essayé, pas toutes leurs combinaisons.
- [x] Démarrage avec Windows activé, puis désactivé ([essai](../evidence/prototype-results.md)).
- [x] Jeux installés et message « autre fichier » ([essais](../evidence/installed-games.md)).
- [x] Aucun réseau, données locales et diagnostics bornés ([audit](../evidence/privacy.md)).
- [x] Licence MIT, notices des dépendances à jour et contrôlées à l'assemblage du paquet.

## À corriger avant la livraison

- [ ] Écarts relevés par `speckit-converge` (T101 à T109). T104 et T107 touchent le principe II : un message y annonce un autre plan que celui qui sera appliqué.

## À faire sur le PC de référence

- [ ] Cent cycles avec les sorties décalées, plan cible déjà actif et redémarrage court (T040).
- [ ] Ressources fenêtre ouverte, notification seule et après cent cycles de fenêtre (T039).
- [ ] **Ouvrir les options d'alimentation** (T080).
- [ ] Paquet construit par `scripts/build-release.ps1`, assemblé, puis essayé depuis son archive (T044).
- [ ] Dernières passes `speckit-analyze` et `speckit-converge` sur le binaire livré (T045).

## À faire avec une personne ou un autre matériel

- [ ] Batterie, veille et seconde session Windows (T027, T070).
- [ ] Passage d'un écran à un autre (T048).
- [ ] Ressenti des animations (T069).
- [ ] Parcours initial par cinq personnes non spécialistes (T042).
- [ ] Windows 11 24H2 (T045).
- [ ] Jeux d'Epic Games, EA app, Ubisoft Connect et Battle.net sur un PC qui en a.
