= Phase d'Action

La guerre se gagne par le positionnement. Dans *REGIMENT*, chaque unité dispose de *_2 Actions_* pour construire son tour. Combinez déplacements, reformation, combats à distance et au corps à corps pour imposer votre rythme à l'adversaire.

== Socle et Interpénétration

- *Le socle* : Les unités se déplacent en gardant leur socle rectangulaire, les mouvements se mesurent depuis la position initiale vers la finale (avant vers avant ou arrière vers arrière, on n'additionne pas la taille du socle au mouvement).
- *Interpénétration* : Tant que la position finale est libre, vos unités peuvent toujours se traverser *SAUF* dans le cas d'une unité _*choquée*_ (voir phase de résolution) qui devient infranchissable.

== Listes des Actions

=== Actions de Mouvement
Toutes les actions de mouvement peuvent être utilisées plusieurs fois par une même unité durant son tour.
- *Avance* : l'unité se déplace tout droit vers l'avant jusqu'à M pouces
- *Manoeuvre* : l'unité peut réaliser une roue sur l'un de ses coins avant, jusqu'à un maximum de 90 degrés.
- *Pas de côté* : l'unité se déplace vers la droite ou la gauche jusqu'à M/2 pouces.
- *Repli* : l'unité se déplace vers l'arrière jusqu'à M/2 pouces. L'unité subit également un malus de -1 pour toucher au Tir pendant ce tour.
=== Action de Charge
- *Charge* : l'unité se jette sur une unité ennemie pour l'engager (procédure complète dans la section *La Charge*). Ne peut être combinée qu'avec l'action de Combat *Mêlée*.
=== Actions de Combat
Toutes les actions de *Combat* ne peuvent être utilisées que comme deuxième (ou unique) action de l'unité pendant le tour.
- *Tir* : L'unité effectue une attaque à distance contre une unité cible valide
- *Mêlée* : L'unité effectue une attaque au contact contre une unité cible valide
== Désignation des Cibles
À la fin de la *Phase d'Action*, chaque unité ayant effectué au moins une action de *Combat* (Tir ou Mêlée) doit désigner une cible valide. Une cible est validée selon les critères suivants

=== Cibles valides au Tir
Une unité ennemie est une cible valide au *Tir* si toutes les conditions suivantes sont remplies :
1. *Arc de Tir* : le socle de la cible se trouve, même partiellement, dans l'*_arc avant_* de l'unité attaquante.
2. *Ligne de vue* : on peut tracer une ligne continue entre le *_point de référence_* (milieu de la face avant) de l'unité attaquante et n'importe quel point du socle de la cible sans qu'elle ne soit coupée par un élément de taille égale ou supérieure à l'unité attaquante et à la cible.
3. *Portée* : la distance la plus courte entre le *_point de référence_* (milieu de la face avant) de l'unité attaquante et n'importe quel point du socle de la cible est inférieure ou égale à la *_portée maximale_* de l'unité attaquante, qui correspond en pouces à 2x la portée inscrite sur son profil (qui correspond à une portée efficace)

=== Cibles valides en Mêlée
Une unité ennemie est une cible valide en *Mêlée* si elle est *engagée* par l'unité attaquante à la fin de son mouvement.

== Engagement et désengagement
=== Engagement
Deux unités sont _*au contact*_ si un point quelconque de leurs socles se touche. Deux unités ennemies au contact sont _*engagées*_. L'engagement est réciproque : si une unité est engagée avec une unité ennemie, celle-ci est engagée avec elle.

Seule une action de *Charge* (voir *La Charge*) peut créer un engagement. Aucun autre mouvement ne peut se terminer au contact d'un socle ennemi : une telle position finale est invalide, l'unité doit choisir une autre action.

=== Désengagement
On appelle _*désengagement*_ toute action de mouvement d'une unité engagée qui met fin à son contact avec une unité ennemie. Une unité qui se désengage subit une _*attaque d'opportunité*_ de la part de chaque unité dont elle quitte le contact : un test de *Moral* avec *désavantage* contre elle, comme décrit plus loin dans la section *Résolution du Moral*.


== La Charge
La *Charge* est une action de mouvement déclarée contre une unité ennemie, appelée la *cible*. Elle se résout strictement dans l'ordre suivant :

1. *Déclaration* : la cible est au moins partiellement dans l'*arc avant* du chargeur. Le joueur annonce sa cible.
2. *Validité* : la distance la plus courte entre les deux socles est inférieure ou égale à 2 x M pouces, et il est possible d'effectuer un trajet sans traverser aucun socle ennemi ou terrain infranchissable à l'aide d'une manoeuvre initiale (roue jusqu'à 90 degrés) puis d'une ligne droite.
3. *Exécution* : le chargeur effectue sa roue annoncée, puis se déplace en ligne droite jusqu'au contact de la cible. Aucune mesure n'est effectuée pendant l'exécution.
4. *Face attaquée* : au contact, abaissez la perpendiculaire depuis le *point de référence* du chargeur jusqu'au socle de la cible. La face du socle de la cible touchée par cette perpendiculaire est la *face attaquée*. Si la perpendiculaire tombe sur un coin du socle de la cible, la face avant est retenue.
5. *Fermeture de porte* : le chargeur s'aligne pour maximiser la longueur de contact avec la face attaquée, sans déplacer la cible. La face attaquée est ensuite *verrouillée*.

Un chargeur peut effectuer une *Charge* alors qu'il est engagé au début de son activation ; quitter le contact existant est alors un *désengagement* et déclenche les attaques d'opportunité associées.

=== Multi-charge

Plusieurs unités peuvent charger la même cible, sur la même face attaquée ou sur des faces différentes.

- *Indépendance* : chaque charge est déclarée, validée et exécutée indépendamment des autres chargeurs. Les chargeurs s'ignorent : leurs positions de départ, leurs trajets et leurs positions d'arrivée ne se bloquent pas entre eux.
- *Alignement simultané* : à la fin de toutes les exécutions, les chargeurs d'une même *face attaquée* sont alignés simultanément côte à côte sur cette face, dans la disposition choisie par le joueur actif, sans recouvrement et sans déplacer la cible.
- *Encombrement* : si la largeur cumulée des chargeurs dépasse celle de la face attaquée, certaines unités n'obtiennent qu'un contact couvrant strictement moins de la moitié de la face contactée et subissent le malus de -1 pour toucher décrit dans *Modificateurs, en Mêlée*. Aucune charge n'est invalidée pour cause de place insuffisante.

Dans toutes les dispositions, la cible ne bouge jamais et le joueur actif est l'unique décideur de la disposition finale.






Pour chaque paire d'unités engagées, la _*face attaquée*_ est une face du socle de l'unité défenseur. Elle est déterminée au moment du contact de la charge (voir *La Charge*, étape 4), puis _*verrouillée*_ : elle ne change plus tant que l'engagement dure, et ne peut être modifiée que par un désengagement complet suivi d'une nouvelle *Charge*. La face attaquée détermine les bonus et malus de mêlée (voir *Modificateurs, en Mêlée*).

 Aucune attaque d'opportunité n'est subie si l'unité termine son mouvement au contact de la même unité ennemie.
