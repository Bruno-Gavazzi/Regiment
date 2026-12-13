# Phase d'Action {#action}

La guerre se gagne par le positionnement. Dans **REGIMENT**, chaque unité dispose de ***2 Actions*** pour construire son tour. Combinez déplacements, reformation, combats à distance et au corps à corps pour imposer votre rythme à l'adversaire.

## Socle et Interpénétration

- **Le socle** : Les unités se déplacent en gardant leur socle rectangulaire, les mouvements se mesurent depuis la position initiale vers la finale (avant vers avant ou arrière vers arrière, on n'additionne pas la taille du socle au mouvement).
- **Interpénétration** : Tant que la position finale est libre, vos unités peuvent toujours se traverser **SAUF** dans deux cas ou une unité devient infranchissable : quand elle commence son tour ***choquée*** (voir ***phase de Résolution***) ou ***engagée*** (voir ***Engagement***).

## Listes des Actions

### Actions de Mouvement
Toutes les actions de mouvement peuvent être utilisées plusieurs fois par une même unité durant son tour.
- **Avance** : l'unité se déplace tout droit vers l'avant jusqu'à M pouces
- **Manoeuvre** : l'unité peut réaliser une roue sur l'un de ses coins avant, jusqu'à un maximum de 90 degrés. Ne peut pas être effectué sur deux coins différents durant un même tour. 
- **Pas de côté** : l'unité se déplace vers la droite ou la gauche jusqu'à M/2 pouces.
- **Repli** : l'unité se déplace vers l'arrière jusqu'à M/2 pouces. L'unité subit également un malus de -1 pour toucher au [[libelle:tir]] pendant ce tour.

### Action de Charge
- **Charge** : l'unité se jette sur une unité ennemie pour l'engager (procédure complète dans la section **La Charge**). Ne peut être combinée qu'avec l'action de [[libelle:combat]] ***Mêlée***.

### Actions de Combat
Toutes les actions de ***[[libelle:combat]]*** ne peuvent être utilisées que comme deuxième (ou unique) action de l'unité pendant le tour.
- **[[libelle:tir]]** : L'unité effectue une attaque à distance contre une unité cible valide
- **Mêlée** : L'unité effectue une attaque au contact contre une unité cible valide

## Désignation des Cibles
À la fin de la **Phase d'Action**, chaque unité ayant effectué au moins une action de ***[[libelle:combat]]*** ([[libelle:tir]] ou Mêlée) doit désigner une cible valide. Une cible est validée selon les critères suivants :

### Cibles valides au [[libelle:tir]]
Une unité ennemie est une cible valide au ***[[libelle:tir]]*** si toutes les conditions suivantes sont remplies :
1. **[[libelle:ligne_vue]]** : l'unité a une ligne de vue valide sur sa cible.
2. **Portée** : l'unité cible est à une distance inférieure ou égale à la ***portée maximale*** de l'unité attaquante, qui correspond en pouces à 2x la portée inscrite sur son profil (qui correspond à une portée efficace).

### Cibles valides en Mêlée
Une unité ennemie est une cible valide en **Mêlée** si elle est **engagée** par l'unité attaquante à la fin de son mouvement.

## Engagement et désengagement

### Engagement
Deux unités sont ***au contact*** si un point quelconque de leurs socles se touche. Deux unités ennemies au contact sont ***engagées***. L'engagement est réciproque : si une unité est engagée avec une unité ennemie, celle-ci est engagée avec elle.

Seule une action de **Charge** (voir **La Charge**) peut créer un engagement. Aucun autre mouvement ne peut se terminer au contact d'un socle ennemi : une telle position finale est invalide, l'unité doit choisir une autre action.

### Désengagement
On appelle ***désengagement*** toute action de mouvement d'une unité engagée qui met fin à son contact avec une unité ennemie. Une unité qui se désengage subit une ***attaque d'opportunité*** de la part de chaque unité dont elle quitte le contact : un test de ***[[libelle:moral]]*** avec ***avantage*** contre elle, comme décrit plus loin dans la section ***Résolution du [[libelle:moral]]***.

## La Charge
La **Charge** est une action de mouvement déclarée contre une unité ennemie, appelée la **cible**. Elle se résout strictement dans l'ordre suivant : ***Déclaration***, ***Validité***, ***Exécution*** et ***Fermeture de porte***

### Déclaration
Choisissez une **cible** et sa face visée. Votre unité doit soit :
1. posséder une **[[libelle:ligne_vue]]** valide sur sa cible,
2. être déjà ***engagée*** par celle ci sur une de ses faces.

**Face visée** : Si le ***point de référence*** de votre unité se trouve dans un des ***axes*** de la cible, seule la face correspondante peux être visée. S'il se trouve entre deux ***axes*** les deux faces des ***axes*** adjacents peuvent être visés.

### Validité
Trois cas de figure :
1. la cible est déjà engagée,
2. la distance entre les unités est inférieure ou égale à 2 x M pouces et il est possible de venir contacter la face visée de l'unité cible à l'aide d'un trajet droit,
3. la distance entre les unités est inférieure ou égale à M pouces et il est possible de venir contacter la face visée de l'unité cible à l'aide d'une manoeuvre initiale (roue jusqu'à 90 degrés) puis d'une ligne droite.

### Exécution
Le chargeur effectue le mouvement annoncé jusqu'au contact avec la face visée de la cible. Aucune mesure n'est effectuée pendant l'exécution.

### Fermeture de porte
Le chargeur aligne la face avant de son socle avec la face visée de la cible pour maximiser la longueur de contact avec celle ci, tout en recouvrant le point de contact initial, sans déplacer la cible et sans traverser d'autre unité ou terrain infranchissable. La face attaquée est ensuite ***verrouillée***.

### Bonus de Charge (Flanc / Arrière)
L'arc de la cible où se trouve votre point de référence au début de votre activation peut procurer un bonus de charge.

- **Charge frontale** : Si votre point de référence a commencé dans l'arc avant de la cible, vous ne bénéficiez d'aucun bonus, même si vous contactez finalement son flanc (on parle alors de débordement).

- **Charge de flanc/arrière** : Si votre point de référence a commencé dans l'arc de flanc ou arrière de la cible, vous bénéficiez du bonus correspondant (voir ***Phase de Résolution*** ).

- **Marqueur** : Puisque les combats sont résolus après que toutes les actions aient été annoncées, il est recommandé de placer un marqueur à côté de votre unité pour indiquer le bonus acquis (Flanc ou Arrière) jusqu'à la ***Phase de Résolution***.

### Charge d'une unité déjà engagée
Une unité peut effectuer une **Charge** alors qu'elle est engagée au début de son activation : 
- sur une unité avec laquelle elle est déjà engagée afin de se réaligner pour maximiser le contact, 
- ou sur une autre cible éligible en quittant le ou les contacts existant. Il s'agit alors d'un ***désengagement*** qui déclenche les ***attaques d'opportunité*** associées.

## Multi-charge

Plusieurs unités peuvent effectuer une charge contre une même cible, sur la même face ou sur des faces différentes. Ces charges sont simultanées : les chargeurs s'ignorent mutuellement lors de la déclaration, de la validation et de l'exécution de leur déplacement. La ***Multi-charge*** suit les mêmes étapes qu'une Charge simple, à l'exception de la ***Fermeture de porte*** qui est résolue simultanément pour tous les chargeurs d'une même face : 

- **Coulissement** : contrairement à une charge simple, les unités ne sont pas tenues de recouvrir leur propre point de contact initial. Le joueur actif les aligne face avant contre la face attaquée en les faisant coulisser le long de celle ci comme il le souhaite pour laisser la place aux autres chargeurs, à condition que chaque unité conserve au moins un contact avec la cible, que les points de contact soit recouvert par n'importe quelle unité et que le maximum de longueur disponible de la face attaqué soit recouvert.
- **Position relative** : Les chargeurs d'une même face doivent conserver entre eux les positions relatives qu'ils avaient avant la déclaration de charge (de gauche à droite face à la cible). En cas d'alignement parfait au départ, le joueur actif choisit leur ordre.
- **Obstacles** : aucun chargeur ne peut coulisser à travers une autre unité ou un terrain infranchissable.
- **Encombrement** : si la largeur cumulée des chargeurs dépasse celle de la face attaquée, certaines unités n'obtiennent qu'un contact couvrant strictement moins de la moitié de la face contactée et subissent le malus de -1 pour toucher décrit dans ***Modificateurs, en Mêlée***.
