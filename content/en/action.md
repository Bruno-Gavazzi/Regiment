# Action Phase {#manoeuvre}

War is won through positioning. In **REGIMENT**, each unit has ***2 Actions*** to build its turn. Combine movement, reformation, ranged and close combat to impose your rhythm on the opponent.

## Base and Interpenetration

- **The base**: Units move while keeping their rectangular base; movements are measured from the initial position to the final one (front to front or rear to rear, the base size is not added to the movement).
- **Interpenetration**: As long as the final position is clear, your units can always move through each other **EXCEPT** in two cases: a unit becomes impassable when it starts its turn ***shaken*** (see resolution phase) or ***engaged*** (see ***Engagement***).

## Action List

### Movement Actions
All movement actions can be used multiple times by the same unit during its turn.
- **Advance**: the unit moves straight forward up to M inches.
- **Maneuver**: the unit can perform a wheel on one of its front corners, up to a maximum of 90 degrees. Cannot be performed on two different corners during the same turn.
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
1. **[[libelle:ligne_vue]]**: The unit has a valid line of sight to its target.
2. **Range**: The target unit is at a distance less than or equal to the attacking unit’s ***maximum range***, which is equal in inches to 2x the range listed on its profile (which corresponds to an effective range).

### Valid Targets in Melee
An enemy unit is a valid target in **Melee** if it is **engaged** by the attacking unit at the end of its movement.

## Engagement and Disengagement

### Engagement
Two units are ***in contact*** if any point of their bases touches. Two enemy units in contact are ***engaged***. Engagement is reciprocal: if a unit is engaged with an enemy unit, that enemy unit is engaged with it.

Only a **Charge** action (see **The Charge**) can create an engagement. No other movement can end in contact with an enemy base: such a final position is invalid, and the unit must choose another action.

### Disengagement
***Disengagement*** refers to any movement action by an engaged unit that ends its contact with an enemy unit. A unit that disengages suffers an ***attack of opportunity*** from each unit whose contact it leaves: a ***[[libelle:moral]]*** test with ***advantage*** against it, as described later in the ***[[libelle:moral]] Resolution*** section.

## The Charge
A **Charge** is a movement action declared against an enemy unit, called the **target**. It is resolved strictly in the following order:

1. **Declaration**: your unit has a valid **[[libelle:ligne_vue]]** to its target **OR** is already ***engaged*** with it on one of its facings.
2. **Validity**: the distance between the units is less than or equal to 2 x M inches, and a path can be made without moving through any enemy base or impassable terrain using an initial maneuver (a wheel of up to 90 degrees) followed by a straight line.
3. **Execution**: the charger performs its announced wheel, then moves in a straight line until it contacts the target. No measurements are taken during execution.
4. **Targeted facing**: upon contact, the target's arc containing the charger's ***reference point*** determines the ***targeted facing***. If the ***reference point*** lies directly on a line separating the front arc from a flank, the front arc is chosen; if it lies directly on a line separating a flank from the rear arc, the flank is chosen.
5. **Closing the door**: The charger aligns the front facing of its base against the targeted facing to maximize the contact length with it, while covering the initial contact point, without moving the target and without passing through another unit or impassable terrain. The targeted facing is then ***locked***.

A unit may perform a **Charge** while already engaged at the start of its activation: 
- against an eligible unit it is already engaged with in order to realign and maximize contact, 
- or against another eligible target by leaving its existing contact(s). Doing so counts as ***disengaging***, and triggers the associated opportunity attacks.

### Multi-charge

Multiple units may declare a charge against the same target, on the same facing or on different facings. These charges are simultaneous: chargers ignore one another during declaration, validity, and movement execution. Multi-charge follows the same steps as a standard Charge, except for ***Closing the door***, which is resolved simultaneously for all chargers on the same facing:

- **Sliding**: Unlike a standard charge, units are not required to cover their own initial contact point. The active player aligns them front-facing against the targeted facing by sliding them along it as desired to make room for the other chargers, provided that each unit maintains at least some contact with the target, that the initial contact points are covered by at least one unit, and that the maximum available length of the targeted facing is occupied.
- **Relative position**: Chargers on the same facing must keep the same relative positions to one another that they had before the charge was declared (from left to right facing the target). If they were perfectly aligned at the start, the active player chooses their order.
- **Obstacles**: No charger may slide through another unit or impassable terrain (and the target cannot be moved).
- **Crowding**: if the cumulative width of the chargers exceeds that of the attacked face, some units only get a contact covering strictly less than half of the contacted face and suffer the -1 penalty to hit described in ***Modifiers, in Melee***.
