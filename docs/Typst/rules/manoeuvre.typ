= Phase de Manœuvre

La guerre se gagne par le positionnement. Dans *REGIMENT*, la manœuvre est régie par des Ordres que vous donnez à vos unités. Chaque ordre offre un compromis entre distance, flexibilité (pivots) et capacité à combattre ensuite.

== Bases des Manœuvres

- *Valeur de Mouvement* : Chaque unité possède une caractéristique de _*Mouvement*_ (M) exprimée en pouces (').
- *Le socle* : Les unités se déplacent en gardant leur socle rectangulaire, les mouvements se mesurent depuis la position initiale vers la finale (avant vers avant ou arrière vers arrière, on n'additionne pas la taille du socle au mouvement).
- *Pivots* : Un pivot est une rotation de maximum 90° de l'unité sur un coin de son _*socle d'unité*_ opposé à la direction du pivot (par exemple coin gauche pour un pivot à droite). Un pivot peut toujours être réalisé si la position finale du pivot est libre (c'est-à-dire qu'on peut pivoter à travers un ennemi ou un décor sans problème, les soldats savent se réorganiser sans rester absolument rectangulaires). En fonction de l'ordre donné, le pivot peut être restreint au coin avant ou arrière #footnote[Le pivot est pensé ici pour pouvoir être réalisé le plus proprement possible sans sorte de compas ou d'autres instruments. Le pivot sur le centre a été éliminé du fait de l'impossibilité de son application rigoureuse en cours de jeu, contrairement au pivot sur le coin qui peut facilement être marqué.].
- *Ordres* : Lors de la phase, choisissez un ordre pour chaque unité, vous ne pouvez pas combiner les ordres.
- *Interpénétration* : Tant que la position finale est libre, vos unités peuvent toujours se traverser *SAUF* dans le cas d'une unité _*choquée*_ (voir phase de résolution) qui devient infranchissable. Les unités ennemies quant à elles ne peuvent jamais être traversées (sauf le cas particulier du pivot cité ci-dessus).

== Les Ordres

- *Tenir* : L'unité ne bouge pas, elle tient sa position.
- *Avance* : L'unité se déplace vers l'avant jusqu'à 2 x M pouces avec maximum 1 pivot sur coin avant. L'unité ne peut pas tirer si elle se déplace de plus M pouces.
- *Pas de côté* : L'unité se déplace vers la droite ou la gauche jusqu'à M/2 pouces avec maximum 1 pivot sur coin avant.
- *Repli* : L'unité se déplace vers l'arrière jusqu'à M/2 pouces avec maximum 1 pivot sur coin arrière. L'unité subit également un malus de -1 pour toucher au Tir pendant ce tour.
- *Rotation* : L'unité qui ne se déplace pas peut effectuer une rotation sur n'importe lequel de ses coins jusqu'à 360°.

== L'Engagement

Une fois les mouvements effectués, vos unités engagent automatiquement les unités ennemies dont au moins une partie du socle est située perpendiculairement à 1" ou moins de la face avant de votre unité. On parle de _*zone d'engagement*_. Les unités ennemies sont alors dites _*engagées*_ sur une de leurs faces. La face engagée est toujours celle où se situe le point de référence de l'unité qui _*engage*_.

Il est toujours possible de quitter la _*zone d'engagement*_ d'un adversaire avec un ordre (même si c'est pour revenir dans la zone d'engagement ensuite), mais pour cela vous devez subir une _*attaque d'opportunité*_ de la ou les unité(s) dont vous quittez l'engagement. Pour cela, effectuez contre votre propre unité une phase de résolution complète (attaques de toutes les unités puis test de moral) comme décrite dans la description de la phase de résolution, en considérant l'étape de touche comme automatique (toutes les attaques touchent).

#figure(
  image("../../assets/engagement.png", width: 80%),
  caption: [Représentation de la zone d'engagement, à droite l'unité bleue engage l'unité rouge (qui elle n'engage pas l'unité bleue)]
)

== Désignation des cibles

Une fois les ordres donnés et les mouvements de manœuvre effectués, vous devez désigner pour chacune de vos unités sa cible pour la phase de résolution, que ce soit au tir sur des unités à portée de tir (suite à _*Avance*_, _*Pas de côté*_, _*Repli*_, ou _*Rotation*_) ou en mêlée contre toute unité _*engagée*_.