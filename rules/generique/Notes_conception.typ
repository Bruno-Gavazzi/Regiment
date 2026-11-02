= Notes de conception

*REGIMENT* est un jeu qui se veut cohérent et lisible à travers une logique interne forte. Cette section a pour but d'expliquer les choix faits dans la conception du jeu //#footnote[Cette section est là pour le développement. En version finale, la partie formule et coût en points est à enlever (elle va évoluer), pour plutôt mettre le lien vers un builder d'unités. La partie sur les notes sera peut-être une annexe à la fin, mais la partie jeu générique avec archétypes reste une partie centrale.].

== Caractéristiques

- *Mouvement* : 10 représente la vitesse de déplacement d'une unité de piétons en formation, 12 d'une unité plus souple/légère (type berserkers ou rangers) ou de l'infanterie monstrueuse (ils ont des grandes jambes), 14 la cavalerie lourde, 16 de la cavalerie standard et 18 de la cavalerie légère.
- *Tir* : La compétence de Tir dépend de l'entraînement : 4+ représente le soldat régulièrement entraîné, 5+ un entraînement de base (type milice), et 3+ une expertise poussée et des années d'expérience.
- *Combat* : Similaire au Tir, mais au contact.
- *Défense* : Dépend de l'armure et de la formation/capacité de défense générale :

  - *_1 - Sans Armure_* : représente des combattants dénués de toute protection matérielle ou particulièrement vulnérables, tel des nuées de rats, des zombies ou encore des paysans armés de fourches
  - *_2 - Armure légère_* : représente une protection sommaire ou basée sur l'esquive et la libertée de mouvement (cuir, fourrures, pectoraux huilés saillants)
  - *_3 - Armure intermédiaire_* : la protection militaire standard du soldat de métier (haubert de mailles ou brigandine accompagnée d'un bouclier, ou armure de plaques partielle sans bouclier).
  - *_4 - Armure lourde_* : une protection de haute qualité réservée aux troupes d'élite ou particulièrement privilégiées niveau possession de thunes (armure de plaques complète, mailles lourdes et bouclier).
  - *_5 - Armure de maître_* : un harnois plein d'acier trempé confectionné par un maître artisan, réservé généralement à la crème de la crème de la noblesse. Cette protection coûte une fortune.
  - *_6 - Forteresse ambulante_* : réservé aux créatures et constructions ultra-résistants par nature (golems de pierre, dragons anciens, tanks à vapeur) OU à la superposition d'une force biologique massive et d'un harnois plein de maître.

// == Coût en points

// Toutes les formules sont normalisées pour que l'unité étalon de régiment d'infanterie de ligne (M5 - T0 - C4 - D4 - ATT16 - MRL15) coûte 100 pts. Le coût $C$ d'une unité est calculé de la façon suivante :

// $ C = F_M times (F_O + F_D) $

// avec $F_M$ la capacité de mouvement, $F_O$ la capacité offensive et $F_D$ la capacité défensive.

// $F_M$ est définie par :

// $ F_M = 1 + (M-5) times 0.1 $

// Ce qui signifie que chaque variation de 1 par rapport au mouvement de référence change la valeur de l'unité de *10%*. La règle infiltration rajoute également *10%*.

// $F_O$ est défini comme la moyenne des blessures moyennes infligées dans la déf 2, 3, 4, 5 et 6, en incluant les règles spéciales. En cas de capacité de tir, les valeurs au Tir et en mêlée sont sommées. La valeur au tir est pondérée par la portée à travers un multiplicateur de $0.1 times ("portée effective" + "mouvement possible pré-tir" - "distance de charge étalon")$. L'effet de _Impact X_ est compté comme _Force X/2_. Le tout est normalisé pour donner 50 pour l'unité étalon.

// $F_D$ est défini comme la capacité d'encaisser des attaques jusqu'à obtenir 5 en moral (seuil de *70%*).