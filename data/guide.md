# Guide : créer et éditer des unités REGIMENT

Ce guide explique comment éditer les fichiers de `data/` pour créer des unités, équipements, options et capacités. Il suppose que les concepts du jeu sont connus (Mouvement, Combat, Tir, Défense, Attaques, Moral, capacités spéciales).

## Vue d'ensemble des fichiers

| Fichier | Rôle |
|---|---|
| `data/meta.toml` | Balance : taxe troupe, poids défense, étalon, **defaults de stats par type × format**, credits, version livre |
| `data/libelles.toml` | Tous les textes localisés (FR/EN). Jamais de texte en dur dans le code |
| `data/catalogue.toml` | **Capacités** (règles spéciales) et **options** (choix joueur) |
| `data/equipement.toml` | **Équipements** : armures, boucliers, armes de mêlée, armes de tir |
| `data/factions/*.toml` | Factions (nom, lore, capacités, patch de faction) |
| `data/unites/generique/*/*.toml` | Unités génériques - servent d'**archétypes** héritables |
| `data/unites/<faction>/*.toml` | Unités de faction (peuvent hériter d'un archétype) |
| `content/` | Prose du livre (Markdown) |
| `bundle/regiment.json` | Sortie unique : tout est dans ce JSON |
| `livre/` | Template Typst qui rend le livre à partir du JSON |

Toutes les fiches d'unité sont lues avec `#[serde(deny_unknown_fields)]` : une typo dans un nom de champ **fait échouer le build avec un message clair**. Si un fichier ne compile pas, c'est une erreur, pas un bug silencieux.

---

## 1. Créer une unité

Une fiche = un fichier `.toml` dans `data/unites/<faction>/<nom>.toml`. Exemple minimal :

```toml
id = "inf_ligne"
faction = "generique"
type = "infanterie"
nom = { fr = "Infanterie de ligne", en = "Line infantry" }
mouvement = 5
combat = 4

[equipement]
armure = "base"
bouclier = "bouclier"

[lore]
fr = "Des soldats..."
en = "Soldiers..."

[formats.troupe]
[formats.regiment]
```

**Champs obligatoires** : `id`, `faction`, `type`, `nom`, `mouvement`. Le reste a des valeurs par défaut ou est hérité (§8).

### Fiche d'unité - tous les champs

```rust
pub struct UnitePartiel {
    pub id: Option<String>,
    pub faction: Option<String>,
    pub r#type: Option<TypeUnite>,
    pub archetype: Option<String>,          // héritage (§8)
    pub nom: Option<Texte>,                 // { fr, en }
    pub lore: Option<Texte>,
    pub mouvement: Option<u32>,             // 1..=20
    pub tir: Option<u32>,                   // 2..=6
    pub combat: Option<u32>,                // 2..=6
    pub capacites: Vec<CapaciteRef>,        // OVERRIDE (§6)
    pub capacites_bonus: Vec<CapaciteRef>,  // BONUS additif/max (§6)
    pub equipement: Equipement,             // (§5)
    pub options: Vec<String>,               // menu joueur (§7)
    pub formats: BTreeMap<FormatId, FormatStats>,   // (§4)
    pub ecarts: Ecarts,                     // deltas sur l'héritage (§8)
    pub options_forcees: Vec<String>,       // (§7)
}
```

---

## 2. Types d'unité

Le `type` détermine :
- Les **formats valides** (quels blocs `[formats.X]` sont autorisés)
- La **taille** (socle, affichage)
- La **puissance d'unité** (PU)
- Les **defaults de stats** (attaques/moral par format - voir `meta.toml`)

| `type` | Formats valides | Taille | PU (format Large) |
|---|---|---|---|
| `infanterie` | troupe, regiment, unique | 1 | - |
| `cavalerie` | troupe, regiment, unique | 2 | - |
| `infanterie_monstrueuse` | troupe, regiment, unique | 2 | - |
| `cavalerie_monstrueuse` | troupe, regiment, unique | 3 | - |
| `titan` | large | 4 | 2 |
| `machine_de_guerre` | large | 1 | - |
| `individuel` | individuel | 0 | - |

**Puissance d'unité** : `regiment` = 3, `large` + titan = 2, sinon 1.
**Socle** : dérivé du type et du format (ex. `infanterie + troupe = "125 x 50"`).

---

## 3. Stats de profil

| Champ | Type | Bornes | Notes |
|---|---|---|---|
| `mouvement` | `u32` | 1..=20 | **obligatoire** |
| `tir` | `Option<u32>` | 2..=6 | seuil de touche (4 = entraîné, 5 = milice, 3 = expert) |
| `combat` | `Option<u32>` | 2..=6 | idem au contact |

Ces trois stats peuvent être **héritées** d'un archétype, **écrasées** par une valeur absolue sur la fiche, ou **ajustées** via `[ecarts]` (delta).

**Il n'y a pas de champ `defense` sur une fiche** - la Défense est entièrement **calculée** depuis l'équipement (§5).

---

## 4. Formats et stats de format

Le bloc `[formats.<format>]` **déclare** qu'un format est présent pour l'unité et peut surcharger ses stats :

```toml
[formats.troupe]
attaques = 12
moral = 6

[formats.regiment]
attaques = 20
moral = 10
```

### Table vide

Les valeurs par défaut dépendent du **type** × **format** (dans `meta.toml`, `[defaults_stats]`). Pour utiliser les défauts, une table vide suffit :

```toml
[formats.troupe]
```

→ `attaques`/`moral` sont remplis par les defaults (ex. `infanterie.troupe = 12/6`).

### Override absolu

```toml
[formats.regiment]
moral = 11        # absolu - écrase le défaut
```

### Bonus (delta sur le défaut)

```toml
[formats.regiment]
moral_bonus = 1       # default + 1
attaques_bonus = 5    # default + 5
```

**Sémantique** : si `moral` (absolu) ET `moral_bonus` sont donnés sur la même table, l'absolu gagne. Sinon le bonus s'ajoute au **défaut** (pas à la valeur de l'archétype).

Les `_bonus` sont effacés après calcul : la fiche finale dans le bundle n'a que des valeurs absolues.

### Où vivent les bonus

Deux mécanismes distincts, à ne pas confondre :

| Mécanisme | Où | Portée | Exemple |
|---|---|---|---|
| `moral_bonus` / `attaques_bonus` **dans `[formats.X]`** | Fiche, par format | **Ce format seulement** | `[formats.regiment]` + `moral_bonus = 1` |
| `moral_bonus_tous` / `attaques_bonus_tous` **dans `Patch`** | Options, factions, écarts | **Tous les formats présents** | `[patch]` + `moral_bonus_tous = 1` |

Les `_bonus_tous` n'existent que sur `Patch` (donc utilisables via les **options**, les **factions** et les **écarts**). Pour un bonus sur un format précis via un patch, utiliser `[patch.moral_bonus]` avec une table `{ format = N }`.

### Déclaration obligatoire

**Un format n'existe pour l'unité que si un bloc `[formats.X]` est déclaré** (fiche ou archétype). Un format non déclaré n'apparaît pas dans la fiche rendue, même si des defaults existent pour son type. C'est volontaire (ex. les héros en `unique` n'ont pas de `regiment`).

---

## 5. Équipement

```toml
[equipement]
armure = "base"          # base | lourde | maitre | aucune
bouclier = "bouclier"    # additif
arme_melee = "arme_de_base"
arme_tir = "pistole"     # optionnel
bonus_defense = 1        # optionnel (armure naturelle, esquive…)
```

### Calcul de la Défense

```
defense = defense_armure
        + defense_bouclier (si présent)
        + bonus_defense (si présent)
```

**Si l'armure est absente (`None`)** : `defense = 1` (aucune protection du tout). C'est équivalent à `armure = "aucune"`.

La défense finale doit être dans **1..=6** (erreur explicite sinon).

### Table indicative

| Config | Défense |
|---|---|
| *rien* (armure absente) ou `armure = "aucune"` | 1 |
| `armure = "base"` | 2 |
| `armure = "lourde"` | 3 |
| `armure = "maitre"` | 4 |
| `armure = "base"` + `bouclier` | 3 |
| `armure = "lourde"` + `bouclier` | 4 |
| `armure = "maitre"` + `bouclier` | 5 |
| `armure = "maitre"` + `bouclier` + `bonus_defense = 1` | 6 |

### Règle des mains

Deux budgets **séparés** (mêlée et tir), chacun plafonné à **2 mains** :

- **Budget mêlée** : `arme_melee.mains` + (`bouclier` ? 1 : 0) ≤ 2
- **Budget tir** : `arme_tir.mains` + (`bouclier` ? 1 : 0) ≤ 2 (si `arme_tir` présent)

L'**`arme_de_base` implicite** compte pour 1 main dans le budget mêlée **sauf si** une `arme_tir` est équipée (elle est alors « rangée » pendant le tir, 0 main).

Conséquences pratiques :

| Config | Résultat |
|---|---|
| Arme 2 mains (mêlée) + bouclier | **erreur** (budget mêlée) |
| Arme 2 mains (mêlée) + arme 2 mains (tir) | **OK** (budgets séparés, pas de bouclier) |
| Arme 2 mains (tir) + bouclier | **erreur** (budget tir) |
| Arme 2 mains (tir) + arme 1 main (mêlée) | **OK** |

### Arme implicite

Si `arme_melee` n'est pas déclarée, `arme_de_base` est considérée implicitement (pour les calculs de mains et le coût). Pour ne rien afficher dans la ligne ÉQUIPEMENT pour l'arme, on laisse `arme_melee` vide : elle reste implicite mécaniquement, mais n'apparaît pas à l'affichage.

---

## 6. Capacités

### Syntaxe

Deux formes équivalentes en TOML :

```toml
# Forme 1 - array of tables (lisible pour 2+ entrées)
[[capacites]]
id = "portee"
val = 6

[[capacites]]
id = "impact"
val = 1

# Forme 2 - inline (compact pour 1 entrée)
capacites = [{ id = "portee", val = 6 }]
```

Idem pour `capacites_bonus` et `capacites_retirees`, et pour `capacites_faction` (§11).

### Sémantique

Trois mécanismes sur une fiche :

```toml
# 1. Capacités directes : ÉCRASENT l'héritée (retire + push)
[[capacites]]
id = "portee"
val = 6

# 2. Capacités bonus : AJOUTENT à l'héritée (additif ou max)
[[capacites_bonus]]
id = "puissant"
val = 1

# 3. Retrait pur : SUPPRIMENT une capacité héritée
[[capacites_retirees]]
id = "impact"
```

**Sémantique** :

| Champ | Comportement |
|---|---|
| `capacites` | **Override absolu** - retire l'entrée (même `id` + `qual`), push la nouvelle |
| `capacites_bonus` | **Fusion** - pour les additives, somme ; pour les autres, **max** |
| `capacites_retirees` | **Suppression** - retire l'entrée (même `id` + `qual`) |

### Capacités additives

Seules **`Impact`** et **`Puissant`** sont additives. Toutes les autres (`Portee`, `Inspiration`, `Phalange`, `Devastateur`, `CoupPrecis`, `Rechargement`, `TirIndirect`, `Vol`, `Infiltration`) prennent le **max**.

Exemple : archétype `Impact 1`, fiche avec `[[capacites_bonus]] id = "impact" val = 1` → `Impact 2`.

### Qualification

Une capacité peut être qualifiée (`tir` ou `melee`) pour ne s'appliquer qu'à une phase :

```toml
[[capacites]]
id = "puissant"
val = 1
qual = "tir"
```

Deux entrées avec le même `id` mais des `qual` différents sont **deux entrées distinctes** (Puissant Tir + Puissant Mêlée coexistent).

### IDs de capacités valides

`coup_precis`, `devastateur`, `impact`, `infiltration`, `inspiration`, `phalange`, `portee`, `puissant`, `rechargement`, `tir_indirect`, `vol`.

---

## 7. Options

Une option est un **choix joueur** déclaré dans `catalogue.toml` et référencé sur les fiches :

```toml
# Sur la fiche :
options = ["lances", "arme_deux_mains", "marteau_deux_mains"]
```

Chaque option peut :
- **patcher le profil** (`patch`) : mouvement, combat, tir, capacités, bonus par format
- **patcher l'équipement** (`patch_equipement`) : override des slots
- **retirer des slots** (`retire_equipement`) : ex. `["bouclier"]`
- **grouper** (`groupe`) : deux options du même groupe sont exclusives
- **exclure** (`exclut`) : liste d'ids incompatibles

### Exemples existants

```toml
[options.lances]
nom = { fr = "Lances", en = "Spears" }
groupe = "arme"
patch_equipement = { arme_melee = "lance" }

[options.arme_deux_mains]
nom = { fr = "Armes tranchantes à deux mains", en = "Two-handed bladed weapons" }
groupe = "arme"
exclut = ["boucliers"]
patch_equipement = { arme_melee = "tranchant_deux_mains" }
retire_equipement = ["bouclier"]
```

`arme_deux_mains` remplace l'arme de mêlée, **retire** le bouclier hérité (pour ne pas dépasser les 2 mains), et exclut l'option `boucliers` du menu.

### Options forcées

Une fiche peut **forcer** une option, l'appliquant à la fusion (le joueur n'a pas le choix) :

```toml
options_forcees = ["marteau_deux_mains"]
```

Les `options_forcees` ne s'affichent **pas** dans le menu joueur (déjà appliquées).

### Conflits

- **Forcé + forcé** : `groupe` identique ou `exclut` mutuel → **erreur** à la fusion
- **Choix + choix** : le bundle expose les `exclut` **filtrés aux options réellement proposées à l'unité**, l'UI du joueur peut empêcher les combos. Le code Rust ne valide pas encore les listes finales.
- **Choix + forcé** : si une option choisie exclut un forcé, il faut que l'option ait `retire_equipement` (retrait automatique) - sinon erreur mains/profil à la fusion

---

## 8. Archétypes et héritage

Une fiche peut **hériter** d'une unité générique via `archetype = "<id>"` :

```toml
id = "la_gde_foreuse"
faction = "ligue"
archetype = "titan"
nom = { fr = "La Grande Foreuse", en = "The Great Drill" }
```

L'archétype est l'unité générique (fichier dans `data/unites/generique/`) dont l'`id` correspond. L'héritage transmet :
- `type`, `mouvement`, `tir`, `combat`
- `equipement`, `formats`, `capacites`

La fiche enfant **override** ou **ajuste** (écarts) ces champs.

### Écarts (`[ecarts]`)

Deltas **relatifs** à l'héritage :

```toml
[ecarts]
mouvement = 1     # +1 sur l'hérité
combat = -1       # -1 (meilleur seuil)
tir = 1           # +1 (moins bon seuil)

[ecarts.formats.regiment]
attaques = 5      # +5 attaques au format regiment
moral = -1        # -1 moral au format regiment
```

### Override absolu

```toml
combat = 3        # au top-level de la fiche
```

### Interdiction override + écart

Sur la même stat, on ne peut pas avoir **à la fois** un override top-level ET un écart :

```toml
combat = 3        # override
[ecarts]
combat = -1       # ERROR EcartEtOverride
```

Il faut choisir : soit on part de l'archétype et on ajuste (`ecarts`), soit on fixe une valeur absolue (top-level).

### Bonus et retrait de capacités à l'héritage

Pour **ajouter** un bonus sur une capacité héritée, `capacites_bonus` (top-level) :

```toml
[[capacites_bonus]]
id = "puissant"
val = 1
```

Pour **écraser** une capacité héritée, `capacites` (top-level) :

```toml
[[capacites]]
id = "portee"
val = 6
```

Il n'y a **pas** de mécanisme dédié pour « retirer une capacité héritée » aujourd'hui. Un override avec une valeur qui n'a pas d'effet (ex. `val = 0` pour `Impact`) donne un résultat équivalent mécaniquement, mais la capacité reste affichée. Si le besoin est réel, ajouter `capacites_retirees` à `UnitePartiel` (symétrique à `capacites_bonus`).

### Exemple complet : `brise_lignes_montes`

```toml
id = "brise_lignes_montes"
faction = "ligue"
archetype = "cav_lourde_elite"
nom = { fr = "Brise-lignes montés", en = "Mounted linebreakers" }

options_forcees = ["marteau_deux_mains"]

[equipement]
armure = "lourde"

[ecarts]
mouvement = 1

[[capacites_bonus]]
id = "puissant"
val = 1
```

---

## 9. Ajouter un équipement

On édite `data/equipement.toml`.

### Arme de mêlée

```toml
[arme_melee.hallebarde]
nom = { fr = "Hallebarde", en = "Halberd" }
mains = 2
patch = { capacites_ajoutees = [{ id = "puissant", val = 1 }] }
```

### Arme de tir

```toml
[arme_tir.arc_long]
nom = { fr = "Arc long", en = "Longbow" }
mains = 2
portee = 18
# optionnel :
patch = { capacites_ajoutees = [{ id = "puissant", val = 1, qual = "tir" }] }
```

La `portee` est traduite en capacité `Portee` à la fusion.

### Armure / bouclier

```toml
[armure.plaques]
nom = { fr = "Armure de plaques", en = "Plate armor" }
defense = 5

[bouclier.pavois]
nom = { fr = "Pavois", en = "Pavise" }
defense = 2
```

### Champs `patch`

Tout ce que `Patch` accepte (même format que les options) :

```toml
patch = {
  # Modifs de profil
  mouvement = { delta = 1 },
  combat = { fixe = 4 },
  tir = { delta = -1 },

  # Capacités
  capacites_ajoutees = [{ id = "puissant", val = 1, qual = "tir" }],
  capacites_retirees = [{ id = "vol" }],

  # Bonus par format
  attaques_bonus = { troupe = 3, regiment = 5 },
  moral_bonus = { troupe = 1 },

  # Bonus sur TOUS les formats présents
  attaques_bonus_tous = 2,
  moral_bonus_tous = 1,
}
```

Typiquement, un `patch` d'arme contient surtout des `capacites_ajoutees`.

---

## 10. Ajouter une option

On édite `data/catalogue.toml`.

```toml
[options.epee_longue]
nom = { fr = "Épée longue", en = "Longsword" }
groupe = "arme"
patch_equipement = { arme_melee = "epee_longue" }
```

Prérequis : l'id `epee_longue` doit exister dans `equipement.toml`.

### Structure complète

```rust
pub struct DefOption {
    pub nom: Texte,
    pub patch: Patch,                    // modif profil (stats, caps, bonus par format)
    pub patch_equipement: Equipement,    // override équipement
    pub retire_equipement: Vec<SlotEquipement>,   // ["armure", "bouclier", "arme_melee", "arme_tir"]
    pub groupe: Option<String>,          // exclusivité (radio)
    pub exclut: Vec<String>,             // exclusion par id (liste libre)
}
```

### `groupe` vs `exclut`

- **`groupe`** : sémantique « radio button » - deux options du même groupe sont exclusives. Utile pour un slot (ex. `arme` avec `lances`, `arme_deux_mains`, `marteau_deux_mains`).
- **`exclut`** : liste explicite d'options incompatibles, sans partager de groupe. Utile pour les exclusions transverses (ex. `pistoles_cav` exclut `boucliers` et `lances_de_cavalerie`, qui ne sont pas dans le même groupe).

**Convention** : écrire `exclut` d'un seul côté (celui qui exclut activement). Le code vérifie les deux sens pour l'affichage et la validation.

### Filtrage à l'affichage

Le bundle expose `exclut` **filtré aux options réellement dans le menu de l'unité** : si une option exclut `boucliers` mais que l'unité n'a pas `boucliers` dans son menu, l'exclusion ne s'affiche pas.

---

## 11. Factions

Chaque faction = un fichier `data/factions/<id>.toml` :

```toml
id = "ligue"
nom = { fr = "Ligue", en = "League" }
lore = { fr = "...", en = "..." }

# Capacités de faction - fusionnées à toutes les unités (même sémantique que capacites_bonus)
[[capacites_faction]]
id = "inspiration"
val = 6

# Patch de faction - même structure que Patch (§9)
[patch]
mouvement = { delta = 1 }
moral_bonus_tous = 1

# Pour cibler un format précis (cumulé avec moral_bonus_tous)
[patch.moral_bonus]
large = 1
```

### Ce que le patch de faction peut faire

Le `[patch]` de faction accepte **tous** les champs de `Patch` :
- `mouvement` / `combat` / `tir` (deltas ou fixe)
- `attaques_bonus` / `moral_bonus` (par format)
- `attaques_bonus_tous` / `moral_bonus_tous` (tous formats)
- `capacites_ajoutees` / `capacites_retirees`

Ordre d'application : `capacites_faction` d'abord, puis `patch`. Les deux se cumulent.

###Bonus de défense

Il n'y a pas de `bonus_defense` sur `Patch` - la Défense vient de l'équipement (§5). Un bonus de défense pour toute une faction n'est pas supporté aujourd'hui.

---

## 12. Ordre de fusion - vue d'ensemble

```
1. Archétype (si présent) : type, mouvement, tir, combat, equipement, formats, capacites
   (ou la fiche elle-même si standalone)

2. Faction :
   - capacites_faction : fusionner_capacite (additif pour Impact/Puissant, max sinon)
   - patch de faction : Patch::appliquer + appliquer_bonus_formats

3. Options forcées (dans l'ordre) :
   - merge_equipement(archétype < option.patch_equipement)
   - retire_equipement : slots → None
   - profil.appliquer(option.patch) : fusionner_capacite pour ajoutées, retire pour retirées
   - appliquer_bonus_formats

4. Écarts :
   - to_patch() → Patch
   - Patch::appliquer (retire D'ABORD, add ensuite)
   - appliquer_bonus_formats

5. Capacités directes ([[capacites]]) :
   - OVERRIDE : retire l'entrée (id+qual), push la nouvelle

6. Capacités bonus ([[capacites_bonus]]) :
   - fusionner_capacite (additive pour Impact/Puissant, max sinon)

7. Calcul : Défense (depuis équipement, borné 1..=6), Mains (budgets séparés), Armes
   (les patches des armes équipées sont appliqués ; portee → capacité Portee)
```

### Bornes

| Stat | Bornes |
|---|---|
| `mouvement` | 1..=20 |
| `combat` | 2..=6 |
| `tir` | 2..=6 |
| `defense` | 1..=6 |

Hors bornes = erreur à la fusion, avec message explicite.

### Defaults de stats

Dans `data/meta.toml`, section `[defaults_stats.<type>.<format>]` :

```toml
[defaults_stats.infanterie.troupe]
attaques = 12
moral = 6

[defaults_stats.infanterie.regiment]
attaques = 20
moral = 10

[defaults_stats.infanterie.unique]
attaques = 5
moral = 7
```

Ces valeurs remplissent les `attaques`/`moral` **manquants** dans les `[formats.X]` après la fusion (archétype → fiche abs/bonus → defaults + bonus).

---

## 13. Commandes

```bash
# Build du bundle + validation + calcul
cargo run -p regiment-gen

# Build sans prose (plus rapide)
cargo run -p regiment-gen -- --skip-prose

# Tests unitaires
cargo test -p regiment-model
cargo test -p regiment-points
cargo test -p regiment-gen

# Vérifier la désérialisation TOML de toutes les unités (sans lancer le build complet)
cargo test -p regiment-gen deser_all_units

# Rendu du PDF
typst compile --root . livre/main.typ build/REGIMENT-fr.pdf
```

---

## 14. Erreurs de build - comment les lire

Le build échoue fort avec des messages clairs, et accumule **toutes** les erreurs d'un coup (pas une seule à la fois).

| Message | Cause |
|---|---|
| `unknown field 'X', expected one of 'id', 'faction', ...` | Typo dans un nom de champ (`deny_unknown_fields`) |
| `TOML invalide dans ... : expected X, got Y` | Type incorrect (ex. `mouvement = "5"` au lieu de `5`) |
| `{unite} : {catégorie} inconnu·e « {id} »` | Équipement/option/capacité référencé mais absent du catalogue |
| `{unite} : {N} mains en {budget} (max 2)` | Conflit mains (arme 2 mains + bouclier, etc.) |
| `{unite} : défense {N} hors bornes 1..=6` | Défense calculée hors bornes |
| `{unite} : écart {delta:+} sur {champ} hors bornes` | Écart qui sort des bornes |
| `{unite} : {champ} à la fois surchargé ET en écart` | Override + écart sur la même stat |
| `{unite} : options forcées « X » et « Y » dans le même groupe « Z »` | Conflit `groupe` en forcé |
| `{unite} : option forcée « X » exclut « Y »` | Conflit `exclut` en forcé |
| `{unite} : type X ≠ type Y de l'archétype` | Fiche et archétype ont des types différents |

---

## 15. Checklist pour une nouvelle unité

1. **Choisir le `type`** - détermine les formats valides et les defaults de stats
2. **Écrire** `id`, `faction`, `nom` (FR + EN), `mouvement`, `combat` (ou `tir`)
3. **Choisir l'`equipement`** : armure (ou rien = 1 de défense), bouclier optionnel, arme de mêlée, arme de tir optionnelle
4. **Déclarer les `[formats.X]` présents** (vides si défauts suffisent, ou avec overrides/bonus)
5. **Ajouter les `[[capacites]]` directes** et/ou `[[capacites_bonus]]`
6. **Si héritage** : `archetype = "<id>"` + `[ecarts]` pour les deltas
7. **Ajouter les `options`** proposées (ids du catalogue) et/ou `options_forcees`
8. **Écrire le `lore`** (FR + EN, optionnel)
9. `cargo run -p regiment-gen` et lire les erreurs éventuelles
