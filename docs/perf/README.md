# Mesures de performance

Un fichier par secteur : méthode, commande, chiffres avant et après, limite, pistes écartées.

| Secteur | Résultat |
| --- | --- |
| [Bascule de plan d'alimentation](bascule-plan.md) | Activation 590 ms en médiane (p95 1 039 ms), retour 3 724 ms (p95 4 171 ms) : budgets tenus, code inchangé. |
| [Détection des jeux lancés](detection-jeux.md) | Liste des processus 22 fois plus rapide (5,2 → 0,23 ms), tour de suivi de 6,0 à 0,85 ms (#120). |
| [Ouverture de la fenêtre](ouverture-fenetre.md) | 234,5 ms en médiane (31 octobre, avant Aiguillage) ; ventilation à mesurer sous Windows (#125). |
| [Réveils du processeur au repos](reveils-repos.md) | Suivi : 0,027 % de la machine, 0,0002 % en pause (23 décembre) ; réveils à compter sous Windows (#133). |
| [Taille de l'exe](taille-exe.md) | 15,1 Mo ; le meilleur profil release gagne 14,9 %, sous le seuil de 20 % : profil inchangé. |
| [Mémoire au repos](memoire-repos.md) | Suivi : 4 Mio sur 40. Fenêtre ouverte : 98 Mio sur 100 ; répartition à mesurer sous Windows (#108). |
