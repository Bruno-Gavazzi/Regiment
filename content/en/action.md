# Action Phase {#manoeuvre}

War is won through positioning. In **REGIMENT**, each unit has ***2 Actions*** to build its turn. Combine movement, reformation, ranged and close combat to impose your rhythm on the opponent.

## Base and Interpenetration

- **The base**: Units move while keeping their rectangular base; movements are measured from the initial position to the final one (front to front or rear to rear, the base size is not added to the movement).
- **Interpenetration**: As long as the final position is clear, your units can always move through each other **EXCEPT** in the case of a ***shaken*** unit (see resolution phase) which becomes impassable.

## Action List

### Movement Actions
All movement actions can be used multiple times by the same unit during its turn.
- **Advance**: the unit moves straight forward up to M inches.
- **Maneuver**: the unit can perform a wheel on one of its front corners, up to a maximum of 90 degrees.
- **Sidestep**: the unit moves to the right or left up to M/2 inches.
- **Retreat**: the unit moves backward up to M/2 inches. The unit also suffers a -1 penalty to hit with [[libelle:tir]] during this turn.

### Charge Action
- **Charge**: the unit rushes toward an enemy unit to engage it (complete procedure in the **Charge** section). It can only be combined with the ***Melee*** [[libelle:combat]] action.

### Combat Actions
All ***[[libelle:combat]]*** actions can only be used as the second (or only) action of the unit during the turn.
- **[[libelle:tir]]**: The unit performs a ranged attack against a valid target unit.
- **Melee**: The unit performs a close combat attack against a valid target unit.

## Target Designation
At the end of the **Action Phase**, each unit that has performed at least one ***[[libelle:combat]]*** action ([[libelle:tir]] or Melee) must designate a valid target. A target is validated according to the following criteria:

### Valid Targets for [[libelle:tir]]
An enemy unit is a valid target for ***[[libelle:tir]]*** if all the following conditions are met:
1. **Shooting Arc**: the target's base is, even partially, within the ***front arc*** of the attacking unit.
2. **Line of sight**: a continuous line can be drawn between the ***reference point*** (middle of the front face) of the attacking unit and any point on the target's base without being interrupted by an element of size equal to or greater than the attacking unit and the target.
3. **Range**: the shortest distance between the ***reference point*** (middle of the front face) of the attacking unit and any point on the target's base is less than or equal to the ***maximum range*** of the attacking unit, which corresponds in inches to 2x the range written on its profile (which corresponds to an effective range).

### Valid Targets in Melee
An enemy unit is a valid target in **Melee** if it is **engaged** by the attacking unit at the end of its movement.

## Engagement and Disengagement

### Engagement
Two units are ***in contact*** if any point of their bases touches. Two enemy units in contact are ***engaged***. Engagement is reciprocal: if a unit is engaged with an enemy unit, that enemy unit is engaged with it.

Only a **Charge** action (see **The Charge**) can create an engagement. No other movement can end in contact with an enemy base: such a final position is invalid, and the unit must choose another action.

### Disengagement
***Disengagement*** refers to any movement action by an engaged unit that ends its contact with an enemy unit. A unit that disengages suffers an ***attack of opportunity*** from each unit whose contact it leaves: a ***[[libelle:moral]]*** test with ***disadvantage*** against it, as described later in the ***[[libelle:moral]] Resolution*** section.

## The Charge
A **Charge** is a movement action declared against an enemy unit, called the **target**. It is resolved strictly in the following order:

1. **Declaration**: the target is at least partially within the ***front arc*** of the charger. The player announces their target.
2. **Validity**: the shortest distance between the two bases is less than or equal to 2 x M inches, and it is possible to move without crossing any enemy base or impassable terrain using an initial maneuver (wheel up to 90 degrees) followed by a straight line.
3. **Execution**: the charger performs its declared wheel, then moves in a straight line until contact with the target. No measurements are made during the execution.
4. **Attacked face**: upon contact, drop a perpendicular from the charger's ***reference point*** to the target's base. The face of the target's base touched by this perpendicular is the ***attacked face***. If the perpendicular falls on a corner of the target's base, the front face is retained.
5. **Closing the door**: the charger aligns to maximize the length of contact with the attacked face, without moving the target. The attacked face is then ***locked***.

A charger can perform a **Charge** while engaged at the start of its activation; leaving the existing contact is then a ***disengagement*** and triggers the associated attacks of opportunity.

### Multi-charge

Multiple units can charge the same target, on the same attacked face or on different faces.

- **Independence**: each charge is declared, validated, and executed independently of other chargers. Chargers ignore each other: their starting positions, paths, and arrival positions do not block each other.
- **Simultaneous alignment**: at the end of all executions, the chargers of the same ***attacked face*** are aligned simultaneously side by side on that face, in the arrangement chosen by the active player, without overlapping and without moving the target.
- **Crowding**: if the cumulative width of the chargers exceeds that of the attacked face, some units only get a contact covering strictly less than half of the contacted face and suffer the -1 penalty to hit described in ***Modifiers, in Melee***. No charge is invalidated due to lack of space.

In all arrangements, the target never moves and the active player is the sole decider of the final arrangement.

For each pair of engaged units, the ***attacked face*** is a face of the defender unit's base. It is determined at the moment of charge contact (see **The Charge**, step 4), then ***locked***: it no longer changes for the duration of the engagement, and can only be modified by a complete disengagement followed by a new **Charge**. The attacked face determines melee bonuses and penalties (see ***Modifiers, in Melee***).

No attack of opportunity is suffered if the unit ends its movement in contact with the same enemy unit.
