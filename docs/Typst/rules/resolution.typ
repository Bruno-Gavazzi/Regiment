= Phase de Résolution

La *phase de Résolution* représente les échanges de projectiles et le choc des lignes. Pour chacune de vos unités avec une cible déclarée en fin de *phase d'action*, effectuez la résolution des _*Combats*_ (Tir ou Mêlée). Une fois tous les _*Combats*_ résolus, effectuez la résolution du _*Moral*_.

== La Résolution des _Attaques_

Que ce soit en _*Mêlée*_ ou au _*Tir*_, la résolution suit toujours la même procédure en deux étapes.

=== Étape 1 : Toucher
Lorsqu'une unité attaque, lancez un nombre de D6 égal à sa caractéristique Attaque (A). Comparez chaque dé à la caractéristique compétente de l'attaquant : Combat (C) pour la mêlée et Tir (T) pour la distance. Chaque dé égal ou supérieur à la caractéristique est un succès, c'est une *_Touche_*.

=== Étape 2 : Blesser
Les *_Touches_* obtenues à l'étape 1 sont divisées par la caractéristique de *_Défense_* de la cible pour obtenir les *_Blessures_*. Pour cela, rassemblez les dés ayant réussi l'étape 1 en groupes de la taille de la défense de la cible (par exemple contre une cible Défense 3, groupez les dés 3 par 3), chaque groupe complet est une *_Blessure_*, les dés résiduels (qui ne constituent pas un groupe complet) sont perdus. Les *_Blessures_* doivent être comptabilisées par votre opposant (par un dé dédié, un papier, des tokens...) et s'accumulent chaque tour tant que l'unité n'est pas retirée de la table.

== Modificateurs

Que ce soit en _*Mêlée*_ ou au _*Tir*_, effectuez la résolution Toucher -> Blesser, en tenant compte des éléments suivants :

=== Au _Tir_
Les modificateurs suivants s'appliquent aux jets de dé pour toucher, cumulativement si nécessaire :
- -1 si la cible ne se trouve pas au moins partiellement dans l'axe (zone délimitée par les prolongement des flancs vers l'avant) tout en étant dans l'*_arc avant_*.
- -1 si la cible se trouve à plus de la portée efficace, tout en étant à _*Portée*_.
- -1 si l'unité a effectué un repli.
- -1 si la cible est à couvert.

Une unité est considérée à couvert :
+ Si depuis le *_point de référence_* de votre unité la moitié ou plus de la face visée de votre cible est obstruée par une pièce de terrain ou une autre unité (amie ou ennemie).
+ Ou si le socle d'unité de votre cible se trouve à majorité dans un terrain difficile de taille supérieure ou égale à la taille de l'unité - 1 (par exemple une unité taille 3 est à couvert dans un terrain difficile de taille 2 ou plus).

=== En _Mêlée_
Les attaques de flanc et d'arrière sont dévastatrices dans *REGIMENT* et donnent les bonus suivants :
- *Flancs* : Modificateur de +1 pour toucher, chaque blessure infligée pendant la résolution compte double (comme 2 blessures).
- *Arrière* : Modificateur de +1 pour toucher, chaque blessure infligée pendant la résolution compte triple (comme 3 blessures).

Néanmoins, si la largeur en contact couvre *strictement moins de la moitié* de la face contactée de la cible (par exemple en présence d'une autre unité ou de décors obstruants), l'unité attaquante subit un malis de -1 pour toucher.

== La Résolution du _Moral_

Le _*Moral*_ est la ressource vitale des régiments. Après avoir résolu toutes les _*Attaques*_ sur toutes les unités cibles, effectuez un test de moral pour chacune des unités ayant subi au moins une _*blessure*_ durant le tour.

L'ordre importe peu, tous les événements de cette phase sont considérés comme simultanés. Cela signifie que si une unité bénéficie d'un bonus donné par une autre unité, elle bénéficie de ce bonus même si l'unité lui donnant est retirée du jeu.

=== Le Test
+ Si le nombre de _*Blessures*_ accumulées dépasse la valeur de *_Moral_*, l'unité est automatiquement retirée sans jet de dés.
+ Sinon, lancez 3D6, retirez les deux dés extrêmes (le maximum et le minimum) pour ne garder que le dé médian et additionnez sa valeur au nombre de _*Blessures*_ accumulées par l'unité. Si ce résultat est inférieur à la valeur de _*Moral*_ de l'unité, elle tient bon. Si le résultat est supérieur, elle est retirée du jeu. Si le résultat est égal à la valeur de _*Moral*_, l'unité est _*Choquée*_ (voir ci-après).
Certaines règles et effets peuvent modifier cette résolution : en cas de test avec *_Avantage_*, gardez le dé au résultat le plus bas plutôt que le dé médian lors du test. Inversement, en cas de test avec *_Désavantage_*, ne gardez que le dé au résultat le plus haut.


=== Unité _Choquée_
Une unité _*Choquée*_ voit sa caractéristique d'_*Attaques*_ divisée par 2 (arrondi à l'inférieur), devient infranchissable par les unités amies et ne peut effectuer d'autre action que d'attaquer les unités avec lesquelles elle est éventuellement engagée. Une unité perd son statut *_choquée_* à la fin de son propre tour.

=== Reformation post-combat
Si l'unité est retirée suite à une mêlée, la ou les unités attaquantes n'étant plus engagée(s) peuvent effectuer un des regroupements post-combat suivants :
- *Avance* : d'1D6.
- *Pas de côté* ou *Repli* : d'1D3 (lancer 1D6, sur 1-2 = 1 ; 3-4 = 2 ; 5-6 = 3).
- *Pivot* : de l'unité (maximum 90° sur le point de leader).
