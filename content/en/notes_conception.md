# Design Notes {#notes_conception}

**REGIMENT** is a game that aims to be coherent and readable through a strong internal logic. This section aims to explain the design choices made for the game.

## Characteristics

- **[[libelle:mouvement]]**: 10 represents the movement speed of an infantry unit in formation, 12 for a more flexible/light unit (berserker or ranger type) or monstrous infantry (they have long legs), 14 for heavy cavalry, 16 for standard cavalry, and 18 for light cavalry.
- **[[libelle:tir]]**: Shooting skill depends on training: 4+ represents the regularly trained soldier, 5+ basic training (militia type), and 3+ advanced expertise and years of experience.
- **[[libelle:combat]]**: Similar to Shooting, but in close combat.
- **[[libelle:defense]]**: Depends on armor and formation/general defense capability:

  - ***1 - Unarmored***: represents combatants devoid of any material protection or particularly vulnerable, such as swarms of rats, zombies, or peasants armed with pitchforks.
  - ***2 - Light Armor***: represents basic protection or one based on dodging and freedom of movement (leather, furs, prominent oiled pectorals).
  - ***3 - Medium Armor***: the standard military protection of the professional soldier (chainmail hauberk or brigandine with a shield, or partial plate armor without a shield).
  - ***4 - Heavy Armor***: high-quality protection reserved for elite troops or those particularly privileged with wealth (full plate armor, heavy mail and shield).
  - ***5 - Master Armor***: a full harness of tempered steel crafted by a master artisan, generally reserved for the absolute elite of the nobility. This protection costs a fortune.
  - ***6 - Walking Fortress***: reserved for creatures and constructions ultra-resistant by nature (stone golems, ancient dragons, steam tanks) OR the superposition of massive biological force and a full master harness.
