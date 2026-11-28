# Resolution Phase {#resolution}

The ***Resolution phase*** represents the exchange of projectiles and the clash of lines. For each of your units with a target declared at the end of the ***action phase***, perform the resolution of ***Combats*** ([[libelle:tir]] or Melee). Once all ***Combats*** are resolved, perform the ***[[libelle:moral]]*** resolution.

## Attack Resolution

Whether in ***Melee*** or ***[[libelle:tir]]***, resolution always follows the same two-step procedure.

### Step 1: Hit
When a unit attacks, roll a number of D6 equal to its ***[[libelle:attaques]]*** characteristic (A). Compare each die to the attacker's relevant characteristic: ***[[libelle:combat]]*** (C) for melee and ***[[libelle:tir]]*** (T) for ranged. Each die equal to or greater than the characteristic is a success, it is a ***Hit***.

### Step 2: Wound
The ***Hits*** obtained in step 1 are divided by the target's ***[[libelle:defense]]*** characteristic to obtain ***Wounds***. To do this, gather the dice that succeeded in step 1 into groups of the target's defense size (for example, against a target with [[libelle:defense]] 3, group the dice 3 by 3); each complete group is a ***Wound***, residual dice (which do not form a complete group) are lost. ***Wounds*** must be tracked by your opponent (with a dedicated die, paper, tokens...) and accumulate each turn until the unit is removed from the table.

## Modifiers

Whether in ***Melee*** or ***[[libelle:tir]]***, perform the Hit → Wound resolution, taking into account the following elements:

### For [[libelle:tir]]
The following modifiers apply to hit rolls, cumulatively if necessary:
- -1 if the target is not at least partially in the axis (zone delimited by the extensions of the flanks toward the front) while being in the ***front arc***.
- -1 if the target is beyond effective range, while being within ***Range***.
- -1 if the unit performed a retreat.
- -1 if the target is in cover.

A unit is considered in cover:
1. If from your unit's ***reference point*** half or more of the targeted face of your target is obstructed by a piece of terrain or another unit (friendly or enemy).
2. Or if your target's unit base is mostly within difficult terrain of a size greater than or equal to the unit's size - 1 (for example, a size 3 unit is in cover in difficult terrain of size 2 or more).

### In Melee
Flank and rear attacks are devastating in **REGIMENT** and grant the following bonuses:
- **Flanks**: +1 modifier to hit, each wound inflicted during resolution counts double (as 2 wounds).
- **Rear**: +1 modifier to hit, each wound inflicted during resolution counts triple (as 3 wounds).

However, if the contact width covers **strictly less than half** of the target's **AND** the attacker's contacted face  (for example, in the presence of another unit or obstructing scenery or a ***Multi-charge***), the attacking unit suffers a -1 penalty to hit.

## [[libelle:moral]] Resolution

***[[libelle:moral]]*** is the vital resource of regiments. After resolving all ***Attacks*** against all target units, perform a morale test for each unit that suffered at least one ***wound*** during the turn.

The order does not matter; all events in this phase are considered simultaneous. This means that if a unit benefits from a bonus given by another unit, it benefits from this bonus even if the unit giving it is removed from the game.

### The Test
1. If the number of accumulated ***Wounds*** exceeds the ***[[libelle:moral]]*** value, the unit is automatically removed without a dice roll.
2. Otherwise, roll 3D6, discard the two extreme dice (the highest and the lowest) to keep only the median die, and add its value to the number of ***Wounds*** accumulated by the unit. If this result is less than the unit's ***[[libelle:moral]]*** value, it holds. If the result is greater, it is removed from the game. If the result is equal to the ***[[libelle:moral]]*** value, the unit is ***Shaken*** (see below).
Certain rules and effects may modify this resolution: in the case of a test with ***Advantage***, keep the die with the lowest result instead of the median die during the test. Conversely, in the case of a test with ***Disadvantage***, keep only the die with the highest result.

### Shaken Unit
A ***Shaken*** unit has its ***[[libelle:attaques]]*** characteristic halved (rounded down), becomes impassable to friendly units, and can perform no other action than attacking the units with which it is possibly engaged. A unit loses its ***shaken*** status at the end of its own turn.

### Post-combat Reformation
If the unit is removed following a melee, the attacking unit(s) no longer engaged can perform one of the following post-combat reformations:
- **Advance**: by 1D6.
- **Sidestep** or **Retreat**: by 1D3 (roll 1D6, on 1-2 = 1; 3-4 = 2; 5-6 = 3).
- **Pivot**: of the unit (maximum 90° on the leader point).
