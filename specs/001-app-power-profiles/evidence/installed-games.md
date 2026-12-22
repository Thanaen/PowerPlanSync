# Jeux installés (T100)

Date : 22 décembre 2026. Windows 11, build 26300, Ryzen 7 9800X3D. L'essai n'a lancé aucun jeu et aucun
nom de jeu de ce PC n'est noté ici. T100 reste ouverte : voir [ce qui n'est pas exécuté](#non-exécuté).

## Liste comparée aux jeux installés

`cargo test --release --locked --lib windows::launchers -- --ignored --nocapture` lit les lanceurs en
lecture seule et n'affiche que des nombres. La colonne « Attendu » vient d'une lecture séparée des
manifestes et du registre, en PowerShell.

| Lanceur | Attendu | Trouvé | Constat |
| --- | ---: | ---: | --- |
| Steam, deux bibliothèques | 7 | 7 | Huit manifestes, dont les redistribuables de Steam, écartés comme prévu. Cinq jeux ont un fichier proposé, deux demandent un choix. |
| GOG | 1 | 1 | Le jeu demande un choix de fichier. |
| Epic Games | 0 | 0 | Le lanceur est installé, sans dossier de manifestes. Non exécuté avec un jeu. |
| EA app, Ubisoft Connect, Battle.net | absents | absents | Non exécuté : ces lanceurs ne sont pas installés. |

La comparaison porte sur les nombres. Le fichier proposé n'a pas été comparé à celui que chaque jeu
ouvre vraiment, puisque l'essai n'en lance aucun.

## Durée de la recherche

Première lecture : 321 ms. Six lectures suivantes, fichiers en cache : de 79 à 85 ms. La première
lecture suit une compilation ; ce n'est pas une mesure disque froid après un redémarrage. Un jeu
ouvert par l'utilisateur tournait sur le PC pendant ces mesures.

## Réseau

`src/` n'utilise ni `std::net` ni une API réseau de Windows. L'exécutable de production ne contient
aucun des noms `ws2_32.dll`, `winhttp.dll`, `wininet.dll`, `urlmon.dll`, `WSAStartup` et
`getaddrinfo`. C'est un contrôle statique : le trafic n'a pas été observé pendant une recherche.

## Interface sur un Windows réel

En `--demo`, avec des données isolées et une liste fictive, la première étape annonce six jeux.
**Choisir parmi ces jeux**, activé par UI Automation, ouvre le dialogue. L'arbre accessible expose
les deux onglets, le filtre, six cases, les listes de fichiers et **Ajouter** désactivé. Lors d'un
premier essai, la même action avait donné le focus au bouton sans ouvrir le dialogue ; la cause
n'est pas établie.

Les captures hors écran sont dans [gpui-screenshots](gpui-screenshots/README.md).

## Non exécuté

- Cocher des jeux, choisir un fichier et ajouter, à la souris et au clavier, dans la vraie fenêtre.
- Message « autre fichier » avec `demo_target` : il demande le mode réel et l'autorisation de changer
  le plan du PC.
- Mémoire fenêtre ouverte avec la liste affichée, puis fenêtre fermée.
- Narrateur.
- Jeux d'Epic Games, EA app, Ubisoft Connect et Battle.net.
