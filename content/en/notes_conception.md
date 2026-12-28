# Design Notes {#notes_conception}

**REGIMENT** is a game that aims to be coherent and readable through a strong internal logic. This section aims to explain the choices made in the game's design.

## Characteristics

- **[[libelle:mouvement]]**: 5 represents the movement speed of an infantry unit in formation, 6 for a more flexible/light unit or monstrous infantry (which has the undeniable advantage of long legs), 7 for heavy cavalry, 8 for standard cavalry, and 9 for light cavalry.
- **[[libelle:tir]]**: Shooting skill depends on training: 4+ represents the regularly trained soldier, 5+ basic training (militia type), and 3+ advanced expertise honed by years of experience.
- **[[libelle:combat]]**: Similar to Shooting, but in close combat.
- **[[libelle:defense]]**: A unit's ability to absorb or avoid wounds. Rather than guessing whether a mail hauberk beats a torso glistening with oil, Defense is defined by the very accounting-like sum of three components:
  - **Equipped armor** (the base):
    - ***(1) Unarmored***, the subtle art of not being there when the blow lands, or relying on enthusiasm or advanced putrefaction.
    - ***(2) Basic Armor***, the great regulatory catch-all: tanned leather, gambeson, dubious furs, or well-oiled pectorals up to the professional soldier's mail hauberk and brigandine. Anything that decently protects the rank without stopping it from climbing an embankment.
    - ***(3) Heavy Armor***, serious ironmongery, with partial plates and/or thick mail. You step away from the uniform and enter protection that makes blows bounce off and turns falling into a river into a very final event.
    - ***(4) Master Armor***, a masterpiece of tempered steel, perfectly fitted. The pinnacle of craftsmanship, this gear turns a soldier into a walking tank at the cost of a small fortune that requires being financially comfortable.
  - **Shield**: adds **+1** if carried. A banded wooden plank, a sublime piece of steel, or any object judged wide enough to come between a weapon and its target.
  - **Potential bonuses** that can stack on top of the whole: thick skin, carapace, agility, particular formation…

In practice: an infantryman in basic armor with a shield has Défense 3, the elite in master armor with a shield climbs to 5, and the "I am a geological problem" at 6 is a walking fortress.
