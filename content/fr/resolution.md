# Phase de Résolution {#resolution}

La ***phase de Résolution*** représente les échanges de projectiles et le choc des lignes. Pour chacune de vos unités avec une cible déclarée en fin de ***phase d'action***, effectuez la résolution des ***Combats*** ([[libelle:tir]] ou Mêlée). Une fois tous les ***Combats*** résolus, effectuez la résolution du ***[[libelle:moral]]***.

## La Résolution des Attaques

Que ce soit en ***Mêlée*** ou au ***[[libelle:tir]]***, la résolution suit toujours la même procédure en deux étapes.

### Étape 1 : Toucher
Lorsqu'une unité attaque, lancez un nombre de D6 égal à sa caractéristique ***[[libelle:attaques]]*** (A). Comparez chaque dé à la caractéristique compétente de l'attaquant : ***[[libelle:combat]]*** (C) pour la mêlée et ***[[libelle:tir]]*** (T) pour la distance. Chaque dé égal ou supérieur à la caractéristique est un succès, c'est une ***Touche***.

### Étape 2 : Blesser
Les ***Touches*** obtenues à l'étape 1 sont divisées par la caractéristique de ***[[libelle:defense]]*** de la cible pour obtenir les ***Blessures***. Pour cela, rassemblez les dés ayant réussi l'étape 1 en groupes de la taille de la défense de la cible (par exemple contre une cible [[libelle:defense]] 3, groupez les dés 3 par 3), chaque groupe complet est une ***Blessure***, les dés résiduels (qui ne constituent pas un groupe complet) sont perdus. Les ***Blessures*** doivent être comptabilisées par votre opposant (par un dé dédié, un papier, des tokens...) et s'accumulent chaque tour tant que l'unité n'est pas retirée de la table.

## Modificateurs

Que ce soit en ***Mêlée*** ou au ***[[libelle:tir]]***, effectuez la résolution Toucher → Blesser, en tenant compte des éléments suivants :

### Au [[libelle:tir]]
Les modificateurs suivants s'appliquent aux jets de dé pour toucher, cumulativement si nécessaire :
- -1 si la cible ne se trouve pas au moins partiellement dans l'axe (zone délimitée par les prolongements des flancs vers l'avant) tout en étant dans l'***arc avant***.
- -1 si la cible se trouve à plus de la portée efficace, tout en étant à ***Portée***.
- -1 si l'unité a effectué un repli.
- -1 si la cible est à couvert.

Une unité est considérée à couvert :
1. Si depuis le ***point de référence*** de votre unité la moitié ou plus de la face visée de votre cible est obstruée par une pièce de terrain ou une autre unité (amie ou ennemie).
2. Ou si le socle d'unité de votre cible se trouve à majorité dans un terrain difficile de taille supérieure ou égale à la taille de l'unité - 1 (par exemple une unité taille 3 est à couvert dans un terrain difficile de taille 2 ou plus).

### En Mêlée
Les attaques de flanc et d'arrière sont dévastatrices dans **REGIMENT** et donnent les bonus suivants :
- **Flancs** : Modificateur de +1 pour toucher, chaque blessure infligée pendant la résolution compte double (comme 2 blessures).
- **Arrière** : Modificateur de +1 pour toucher, chaque blessure infligée pendant la résolution compte triple (comme 3 blessures).

Néanmoins, si la largeur en contact couvre **strictement moins de la moitié** de la face contactée de la cible **ET** celle de l'attaquant (par exemple en présence d'une autre unité ou de décors obstruants ou une ***Multi-charge***), l'unité attaquante subit un malus de -1 pour toucher.

## La Résolution du [[libelle:moral]]

Le ***[[libelle:moral]]*** est la ressource vitale des régiments. Après avoir résolu toutes les ***Attaques*** sur toutes les unités cibles, effectuez un test de moral pour chacune des unités ayant subi au moins une ***blessure*** durant le tour.

L'ordre importe peu, tous les événements de cette phase sont considérés comme simultanés. Cela signifie que si une unité bénéficie d'un bonus donné par une autre unité, elle bénéficie de ce bonus même si l'unité lui donnant est retirée du jeu.

### Le Test
1. Si le nombre de ***Blessures*** accumulées dépasse la valeur de ***[[libelle:moral]]***, l'unité est automatiquement retirée sans jet de dés.
2. Sinon, lancez 3D6, retirez les deux dés extrêmes (le maximum et le minimum) pour ne garder que le dé médian et additionnez sa valeur au nombre de ***Blessures*** accumulées par l'unité. Si ce résultat est inférieur à la valeur de ***[[libelle:moral]]*** de l'unité, elle tient bon. Si le résultat est supérieur, elle est retirée du jeu. Si le résultat est égal à la valeur de ***[[libelle:moral]]***, l'unité est ***Choquée*** (voir ci-après).
Certaines règles et effets peuvent modifier cette résolution : en cas de test avec ***Avantage***, gardez le dé au résultat le plus bas plutôt que le dé médian lors du test. Inversement, en cas de test avec ***Désavantage***, ne gardez que le dé au résultat le plus haut.

### Unité Choquée
Une unité ***Choquée*** voit sa caractéristique d'***[[libelle:attaques]]*** divisée par 2 (arrondi à l'inférieur), devient infranchissable par les unités amies et ne peut effectuer d'autre action que d'attaquer les unités avec lesquelles elle est éventuellement engagée. Une unité perd son statut ***choquée*** à la fin de son propre tour.

### Reformation post-combat
Si l'unité est retirée suite à une mêlée, la ou les unités attaquantes n'étant plus engagée(s) peuvent effectuer un des regroupements post-combat suivants :
- **Avance** : d'1D6.
- **Pas de côté** ou **Repli** : d'1D3 (lancer 1D6, sur 1-2 = 1 ; 3-4 = 2 ; 5-6 = 3).
- **Pivot** : de l'unité (maximum 90° sur le point de leader).
