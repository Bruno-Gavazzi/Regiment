# The Core of REGIMENT {#core}

This chapter defines the fundamental rules that govern all actions in **REGIMENT**. Before moving a single miniature, it is essential to understand how the game resolves actions and what the characteristics of your units are.

## Units: Definitions

In **REGIMENT**, units fight as formations, represented by a footprint on the table called a ***unit base***. It is up to you to fill this footprint with your favorite individual miniatures or as a single diorama. There is no mandatory number of miniatures, but the unit must be readable at a glance (spearmen are not cavalry). Keep in mind that it is good practice for your unit base to appear full while avoiding overflowing the edges of the base: they must be placed base-to-base during the game. The base represents the unit's zone of control and does not stop at the physical limit of feet, hooves, or paws.

### Dimensions
The game is designed with different unit base sizes that define their ground footprint and zone of influence. If you own units with a smaller footprint than required, we recommend placing them on unit bases of the correct size (in MDF or cardboard). The most important thing is to be able to play with your miniatures. The different reference dimensions are:

- **Regiment**: Rectangular base of **125x100 mm** (Width x Depth). This is the reference unit size.
- **Troop**: Rectangular base of **125x50 mm** (Width x Depth), representing a reduced-size unit. In practice, a ***Regiment*** can consist of two ***Troops*** placed in contact one behind the other.
- **Regiment (Monsters)**: Rectangular base of **150x100 mm** (Width x Depth).
- **Troop (Monsters)**: Rectangular base of **150x50 mm**
- **Large**: Square base of **75x75 mm**. These are usually individual Titans (giants, mammoths, etc.) or war machines.
- **Single**: Square base of **50x50 mm**. These are usually a hero with or without their retinue, or mounted.

### Reference point
It is recommended to mark the middle of the front face, also called the ***reference point*** (or unit leader marker), which is crucial for determining what the unit can see or do.

### Faces and arcs
Each unit has 4 faces: front, rear, right flank, and left flank. Its associated arc is delimited by drawing the extension lines of each face:

- **Front arc**: Delimited by the front face line.
- **Flank arcs**: Delimited by both the front line and the associated flank line.
- **Rear arc**: Delimited by the rear line and the flank lines.

![Representation of the arcs and reference point of a unit (blue)](content/en/assets_en/arcs_ptref.png)

### Types
There are several unit types in **REGIMENT**: ***Infantry***, ***Cavalry***, ***Monstrous Infantry***, ***Monstrous Cavalry***, ***Titans***, and ***War Machines*** (as well as a special unit type: ***Individuals***). The type determines the base archetype (for example, infantry has more attacks but less strength than monstrous infantry) and its ***[[libelle:taille]]***.

### Height
To determine who sees whom and potential cover, units have a ***[[libelle:taille]]*** value that depends on their type:
- ***[[libelle:taille]] 1***: Infantry and War Machines (individuals 1 to 2.5 m on average).
- ***[[libelle:taille]] 2***: Cavalry and Monstrous Infantry (individuals 2.5 to 3 m).
- ***[[libelle:taille]] 3***: Monstrous Cavalry (individuals 3 to 4 m).
- ***[[libelle:taille]] 4***: Titans (individuals over 4 m).

## Profiles

Each unit has a profile comprising six main characteristics:

- ***[[libelle:mouvement]] (M)***: Represents the movement speed in formation of your units.
- ***[[libelle:tir]] (T)***: Represents the unit's accuracy at range.
- ***[[libelle:combat]] (C)***: Represents the unit's skill in close combat.
- ***[[libelle:defense]] (D)***: Represents the unit's protection and toughness.
- ***[[libelle:attaques]] (Att)***: Represents the volume of fire or combat density of the unit.
- ***[[libelle:moral]] (Mrl)***: Represents the cohesion, discipline, and will to fight of the unit (expressed as a threshold, e.g., 10).

### Unit Strength (US)
Each unit has a greater or lesser capacity to occupy the battlefield, essential for determining objective control during scenarios. This value is fixed and determined by the base dimension or unit type:
- ***Regiment***: Strength of 3.
- ***Titan***: Strength of 2.
- ***Troop***, ***Single***, and ***War Machine***: Strength of 1.

### Individuals
***Individuals*** are a special unit type: they have no fixed dimension or size but must have a ***unit base*** significantly different from the ***Single*** base (50x50). For example, a square base of less than 40x40 mm, a rectangular base of 50x25, or a circular or oval base.

These units must be attached to other non-***Individual*** units. A unit can only host one ***Individual*** at a time.

- ***Placement***: The ***Individual***'s base must be glued to the joined unit and only counts as a presence marker, without affecting lines of sight or movement.
- ***Effects***: An ***Individual*** transmits their abilities (such as ***Inspiration***) to the unit they are attached to until they leave it. The same applies to their ***[[libelle:mouvement]]*** value if and only if it is lower than that of the joined unit.
- ***Transfer***: If the unit an ***Individual*** is attached to has not moved this turn (Maneuver order is allowed) and is not engaged, the ***Individual*** may join another unengaged allied unit within their own movement value (measure the shortest distance between bases). The joined unit can then no longer move (except for a possible maneuver). An ***Individual*** can only make one transfer per turn.
- ***Destruction***: If the joined unit is destroyed, the ***Individual*** is immediately removed from the table with it.

## Terrain

Terrain influences strategy by modifying lines of sight, movement, and combat. **REGIMENT** uses three types of terrain. For a standard 6x4 feet (183x122 cm) battle table, it is recommended to place 1 to 3 pieces of each type.

### Difficult
Forests ([[libelle:taille]] 6), ruins/crops ([[libelle:taille]] 1), or swamps/plowed fields ([[libelle:taille]] 0). These areas slow down armies and offer protection.
- ***[[libelle:mouvement]]***: Any unit whose base touches or crosses difficult terrain has its movement value reduced to a fixed value of 8.
- ***Lines of sight***: A unit whose reference point is in difficult terrain can ignore this terrain when drawing a line of sight (it sees through it), but not for determining cover.
- ***Cover***: They grant cover to all units with a size less than or equal to the cover's size +1, provided the majority of their base is within it.
- ***[[libelle:combat]]***: Any unit performing a ***[[libelle:combat]]*** action with at least part of its base in difficult terrain loses all ***Impact*** ability (see ***Abilities*** section).

### Impassable
Large rocks, statues, buildings. These elements completely block passage and lines of sight.

### Elevated
Hills or plateaus have a size of 2, do not affect movement, and grant a +2 size bonus to units mostly positioned on them. Units on elevated terrain ignore this terrain when drawing their lines of sight. Unlike difficult terrain, elevated terrain never grants cover to units on it (but may grant cover to units behind it).

## Game Sequence

**REGIMENT** uses a full alternating turn system (I Go, You Go). This structure allows for rigorous and balanced time management for each player, especially in tournaments. The player must use the opponent's turn to anticipate their own actions for their next turn. There is no possible reaction during the opponent's turn (no counter-charge shooting, no immediate combat).

A player's turn is strictly broken down in the following order [^1]:
1. ***Action*** Phase: The player activates their units one by one to assign them movement and/or combat ***actions***.
2. ***Resolution*** Phase: The player resolves all announced ranged and melee combats, then resolves morale tests.

[^1]: This breakdown forces players to announce all intentions before resolving any dice, avoiding tactical micromanagement linked to immediate results.

## Modifiers
If a unit benefits from a modifier (bonus or penalty), add or subtract this value to the relevant characteristic or dice roll. Penalties and bonuses are always cumulative unless otherwise specified.

## Lines of sight
A unit can see another if it meets two conditions:
1. The target unit is, even partially, within the unit's front arc.
2. A continuous line can be drawn between the ***reference point*** of your unit and any point on the target's base, without being interrupted by an element of size equal to or greater than your unit and the target.

## Range
Measure the shortest distance between the two bases. Ranged attacks have a range expressed as a value **X** which corresponds to the effective range at which the unit can shoot without penalty. The unit may also shoot at 2X range with a -1 penalty. For example, a unit with a range of 12 and Shooting 4+ can shoot up to 12" on 4+, and between 12" and 24" on 5+. If the Shooting roll required exceeds 6+, it is an automatic failure.
