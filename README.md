## REGIMENT, le jeu de batailles régimentaires

- data/
  - meta.toml => balance versionnée (lue par regiment-points)
  - catalogue.toml => capacités + options, FR/EN
  - unites/ => comprend des sous dossiers de factions avec des fiches toml par unité
- crates/
  - regiment-model => modèle canonique, toutes les autres briques en dépendent
  - regiment-points => la formule de calcul des points d'un profil
  - regiment-gen => aucune règle, lit les toml, gère l'appel de calcul de point et la generation d'output
- rules/
- bundle/ 

* La version de test à jour se trouve dans la racine sous la forme REGIMENT_X.Y.Z.pdf
