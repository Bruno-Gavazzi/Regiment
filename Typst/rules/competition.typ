= Jeu compétitif

Cette section présente une proposition de structure pour le jeu organisé et les tournois. Elle repose sur la philosophie de REGIMENT : la victoire par la manœuvre tactique et le contrôle du terrain.

== Chronométrage

L'utilisation d'une horloge d'échecs ou une application équivalente par table est fortement recommandée. Chaque joueur a un capital de temps en début de partie (par exemple une heure), et passe le relais à son adversaire à la fin de chacun de ses tours de jeu. 

L'horloge est lancée par le joueur qui se déploie en second, après la pose de sa première unité (chaque joueur peut donc placer sa première unité avant que le temps soit décompté).

Si un joueur utilise tout son temps alloué avant d'avoir fini la partie, il finit le mouvement, le tir ou le combat de l'unité pour laquelle il était en train de réaliser son action, et ce jusqu'à effectuer le test de moral de l'adversaire le cas échéant.

== Score

Le résultat de chaque partie est converti en *Points de Match (PM)*. Les joueurs se répartissent 20 points en fonction du différentiel de points de scénario (PS) avec un léger bonus/malus à la différence d'attrition. L'idée est de graduer la victoire en fonction de la qualité de réalisation du scénario en limitant les pertes relatives.

=== Étape 1 : Points de scénario

#align(center)[
  #table(
    columns: (1.5fr, 2.5fr, 2fr),
    align: center + horizon,
    stroke: 0.5pt + gray,
    [*Différence de PS*], [*Score (Gagnant / Perdant)*], [*Type de Victoire*],
    [0], [10 / 10], [Égalité parfaite],
    [1], [13 / 7], [Victoire mineure],
    [2], [14 / 6], [Victoire tactique],
    [3], [15 / 5], [Victoire majeure],
    [4], [17 / 3], [Domination],
    [5], [19 / 1], [Écrasement stratégique],
  )
]

=== Étape 2 : Attrition
Afin de refléter l'état des forces en présence sans alourdir le temps de jeu par des calculs de points d'armée fastidieux, *REGIMENT* utilise le *Différentiel de Puissance d'unité (PU)*.

- Chaque joueur calcule la somme de la *PU* de ses unités survivantes sur la table.
- Si un joueur possède une avance strictement supérieure à *8 de PU* (l'équivalent de plus de deux Régiments complets d'écart) par rapport à son adversaire, on applique un modificateur de *+1* au score du match calculé à l'étape une et -1 à son opposant. Si aucun des opposants ne dépasse ce seuil, aucun modificateur n'est appliqué.

=== Départage des égalités (Tie-breaking)
En cas d'égalité de Points de Match au classement général d'un tournoi, les joueurs sont départagés selon l'ordre de priorité suivant :
+ Somme cumulée des *Points de Scénario* (PS) marqués sur l'ensemble du tournoi.
+ Somme cumulée de la *Puissance d'Unité* (PU) survivante sur l'ensemble du tournoi.
+ Résultat de la confrontation directe (si applicable).

== Nombre de rondes et pairing

=== Nombre de rondes
Pour éviter d'avoir deux vainqueurs ne s'étant pas affrontés en fin de tournoi, il est recommandé pour un tournoi en $n$ rondes de ne pas dépasser $2^n$ participants (c'est-à-dire 8 joueurs pour 3 rondes, 16 pour 4, 32 pour 5 ou encore 64 pour 6).

=== Pairing - Système suisse à appariement Monrad
Lors du tournoi, appliquez le principe de la ronde suisse à appariement Monrad : s'opposent lors d'une ronde le premier avec le deuxième du classement général, puis le troisième avec le 4ème, etc. Si deux opposants se sont déjà affrontés, passez au suivant dans le classement (par exemple si 1 et 2 se sont déjà affrontés alors 1 affronte 3 et 2 affronte 4).

=== Pairing - première ronde
Le système est un outil puissant pour départager les joueurs, mais est très sensible au pairing de la première ronde. Évitez au maximum un premier pairing aléatoire (excepté en cas de niveau de jeu très homogène).

L'idéal est de se référer à un classement global (sur l'année, ELO, etc.) afin de faire soit un pairing suisse comme les rondes suivantes mais sur ce classement (réduit au maximum le biais de premier pairing mais rend la première partie comme la plus dure), ou divisez le classement en deux "poules" de niveau, les premiers de chaque poule s'affrontent et ainsi de suite (par exemple pour 12 personnes le 1 affronte le 7, le 2 le 8, etc.).