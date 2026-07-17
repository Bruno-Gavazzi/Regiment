= Phase de Manœuvre

La guerre se gagne par le positionnement. Dans *REGIMENT*, la manœuvre est régie par des Ordres que vous donnez à vos unités. Chaque ordre offre un compromis entre distance, flexibilité (pivots) et capacité à combattre ensuite.

== Bases des Manœuvres

- *Valeur de Mouvement* : Chaque unité possède une caractéristique de _*Mouvement*_ (M) exprimée en pouces (').
- *Le socle* : Les unités se déplacent en gardant leur socle rectangulaire, les mouvements se mesurent depuis la position initiale vers la finale (avant vers avant ou arrière vers arrière, on n'additionne pas la taille du socle au mouvement).
- *Pivots* : Un pivot est une rotation de maximum 90° de l'unité sur son *_point de référence_*. Un pivot peut toujours être réalisé si la position finale du pivot est libre (c'est-à-dire qu'on peut pivoter à travers un ennemi ou un décor sans problème, les soldats savent se réorganiser autour de leur leader sans rester absolument rectangulaires).
- *Ordres* : Lors de la phase, choisissez un ordre pour chaque unité, vous ne pouvez pas combiner les ordres.
- *Interpénétration* : Tant que la position finale est libre, vos unités peuvent toujours se traverser *SAUF* dans le cas d'une unité _*choquée*_ (voir phase de résolution) qui devient infranchissable. Les unités ennemies quant à elles ne peuvent jamais être traversées (sauf le cas particulier du pivot cité ci-dessus).

== Les Ordres

- *Tenir* : L'unité ne bouge pas, elle tient sa position.
- *Avance* : L'unité se déplace vers l'avant jusqu'à M pouces avec maximum 1 pivot, obligatoirement effectué en tout début de mouvement. L'unité ne peut pas tirer.
- *Manoeuvre* : L'unité se déplace vers l'avant jusqu'à M/2 pouces et peut effectuer jusqu'à 2 pivots à n'importe quel moment durant son mouvement.
- *Pas de côté* : L'unité se déplace vers la droite ou la gauche jusqu'à M/2 pouces.
- *Repli* : L'unité se déplace vers l'arrière jusqu'à M/2 pouces. L'unité subit également un malus de -1 pour toucher au Tir pendant ce tour.
- *Rotation* : L'unité qui ne se déplace pas peut effectuer une rotation sur son point de leader jusqu'à 360°.

== L'Engagement

Une fois les mouvements effectués, vos unités engagent automatiquement les unités ennemies dont au moins une partie du socle est située perpendiculairement à 1" ou moins de la face avant de votre unité. On parle de _*zone d'engagement*_. Les unités ennemies sont alors dites _*engagées*_ sur une de leurs faces. La face engagée est toujours celle où se situe le point de référence de l'unité qui _*engage*_.

Il est toujours possible de quitter la _*zone d'engagement*_ d'un adversaire avec un ordre, mais pour cela vous devez subir une attaque d'opportunité *SAUF* si vous finissez votre mouvement à nouveau dans la même zone d'engagement. L'attaque d'opportunité se traduit par la résolution d'un test de moral avec désavantage contre votre unité, comme décrit dans plus tard dans la section *Résolution du Moral*.

#figure(
  image("../../assets/engagement.png", width: 80%),
  caption: [Représentation de la zone d'engagement, à droite l'unité bleue engage l'unité rouge (qui elle n'engage pas l'unité bleue)]
)

== Désignation des cibles

Une fois les ordres donnés et les mouvements de manœuvre effectués, vous devez désigner pour chacune de vos unités sa cible pour la phase de résolution, que ce soit au tir sur des unités à portée de tir (suite à _*Avance*_, _*Pas de côté*_, _*Repli*_, ou _*Rotation*_) ou en mêlée contre toute unité _*engagée*_.
