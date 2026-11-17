# Le bundle REGIMENT

Ce dossier contient **l'artefact unique** que consomment tous les clients du jeu :
- le livre PDF (`livre/`)
- l'app web (`apps/companion/`)
- (futur) tout autre outil

> **Ne pas modifier `regiment.json` à la main.**  
> Il est régénéré par `cargo run -p regiment-gen` à partir des TOML (`data/`) et du Markdown (`content/`).  
> Toute correction doit passer par les sources, jamais par le JSON.

---

## Régénérer


- `cargo run -p regiment-gen`
ou, raccourci :
- `just gen`

Le fichier est écrasé à chaque build

# Structure générale
{
  "version_livre": "0.5.0",          // version produit du livre/bundle
  "formule_version": 2,               // version de la formule de points
  "libelles": { ... },                // chrome du jeu (labels FR/EN)
  "factions": { ... },                // <faction_id>: Faction
  "glossaire": { ... },               // <terme_id>: Terme
  "capacites": { ... },               // <capacite_id>: DefCapacite
  "options": { ... },                 // <option_id>: DefOption
  "livre": { "ordre": [...], "chapitres": { ... } },
  "sommaires": { ... },               // <faction_id>: [<unit_id>, ...]
  "unites": { ... }                   // <unit_id>: UniteBundle
}

## unités.<id> Le coeur
