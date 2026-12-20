//! regiment-model : modèle de données canonique de REGIMENT.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use walkdir::WalkDir;

// ============================================================
// i18n
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Locale {
    Fr,
    En,
}

pub const LOCALES: [Locale; 2] = [Locale::Fr, Locale::En];

/// Texte bilingue. "fr" est la langue pivot ; "en" optionnel
/// (remonté comme avertissement de build, fallback FR à l'affichage).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Texte {
    pub fr: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub en: Option<String>,
}

impl Texte {
    pub fn get(&self, locale: Locale) -> &str {
        match (locale, &self.en) {
            (Locale::En, Some(en)) => en,
            _ => self.fr.as_str(),
        }
    }
    pub fn traduction_manquante(&self) -> bool {
        self.en.is_none()
    }
}

// ============================================================
// Identifiants stables (couplage zéro avec les libellés)

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CapaciteId {
    CoupPrecis,
    Devastateur,
    Impact,
    Infiltration,
    Inspiration,
    Phalange,
    Portee,
    Puissant,
    Rechargement,
    TirIndirect,
    Vol,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Qualification {
    Tir,
    Melee,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Tir,
    Melee,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypeUnite {
    Infanterie,
    Cavalerie,
    InfanterieMonstrueuse,
    CavalerieMonstrueuse,
    Titan,
    MachineDeGuerre,
    Individuel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FormatId {
    Troupe,
    Regiment,
    Large,
    Unique,
    Individuel,
}

// ============================================================
// Capacités : référence structurée CAR DE L'ORDRE NAIT LA LIBERTE

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapaciteRef {
    pub id: CapaciteId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub val: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qual: Option<Qualification>,
}

/// Capacités dont la valeur s'additionne quand plusieurs sources l'ajoutent.
/// Toutes les autres gardent la plus grande valeur.
fn est_additive(id: CapaciteId) -> bool {
    matches!(id, CapaciteId::Impact | CapaciteId::Puissant)
}

impl CapaciteRef {
    pub fn s_applique_a(&self, phase: Phase) -> bool {
        match self.qual {
            None => true,
            Some(Qualification::Tir) => phase == Phase::Tir,
            Some(Qualification::Melee) => phase == Phase::Melee,
        }
    }
    pub fn fusionner(&self, autre: &CapaciteRef) -> CapaciteRef {
        debug_assert_eq!(self.id, autre.id, "fusionner() : ids différents");
        debug_assert_eq!(self.qual, autre.qual, "fusionner() : quals différents");

        let val = match (self.val, autre.val) {
            (None, None) => None,
            (Some(v), None) | (None, Some(v)) => Some(v),
            (Some(a), Some(b)) => {
                if est_additive(self.id) {
                    Some(a + b)
                } else {
                    Some(a.max(b))
                }
            }
        };

        CapaciteRef {
            id: self.id,
            val,
            qual: self.qual,
        }
    }
}

// Règles dérivées (migrent depuis template.typ,  plus de contains(), c'était nul)

impl TypeUnite {
    /// Taille 1-4 (0 = Individuel, sans taille).
    pub fn taille(self) -> u32 {
        match self {
            Self::Infanterie | Self::MachineDeGuerre => 1,
            Self::Cavalerie | Self::InfanterieMonstrueuse => 2,
            Self::CavalerieMonstrueuse => 3,
            Self::Titan => 4,
            Self::Individuel => 0,
        }
    }
    pub fn est_monstrueux(self) -> bool {
        matches!(
            self,
            Self::InfanterieMonstrueuse | Self::CavalerieMonstrueuse
        )
    }
    /// Contrôle de cohérence  table éditable, pas de la logique dispersée.
    pub fn formats_valides(self) -> &'static [FormatId] {
        match self {
            Self::Titan | Self::MachineDeGuerre => &[FormatId::Large],
            Self::Individuel => &[FormatId::Individuel],
            // si les héros ont le format Unique avec un type non-Individuel
            _ => &[FormatId::Troupe, FormatId::Regiment, FormatId::Unique],
        }
    }
}

impl FormatId {
    pub fn socle(self, ty: TypeUnite) -> &'static str {
        match (self, ty.est_monstrueux()) {
            (Self::Troupe, true) => "150 x 50",
            (Self::Troupe, false) => "125 x 50",
            (Self::Regiment, true) => "150 x 100",
            (Self::Regiment, false) => "125 x 100",
            (Self::Large, _) => "75 x 75",
            (Self::Unique, _) => "50 x 50",
            (Self::Individuel, _) => "variable",
        }
    }
    /// Puissance d'unité : Régiment 3, Titan 2, sinon 1.
    pub fn puissance(self, ty: TypeUnite) -> u32 {
        match self {
            Self::Regiment => 3,
            Self::Large if ty == TypeUnite::Titan => 2,
            _ => 1,
        }
    }
}

// ============================================================
// Profil = l'entrée de la formule (indépendante des formats)

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FormatStats {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attaques: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moral: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Profil {
    pub mouvement: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tir: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attaques: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moral: Option<u32>,
    #[serde(default)]
    pub capacites: Vec<CapaciteRef>,
}

// ============================================================
// UnitePartiel (lecture TOML) et Ecarts ; la fusion produit l'unité complete dans regiment-gen.

/// [ecarts] : deltas signés relatifs à l'archétype
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ecarts {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouvement: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tir: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<i32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub formats: BTreeMap<FormatId, EcartsFormat>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EcartsFormat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attaques: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moral: Option<i32>,
}

impl Ecarts {
    /// Convertit des écarts (format TOML) en patch standard.
    pub fn to_patch(&self) -> Patch {
        let mut attaques_bonus = BTreeMap::new();
        let mut moral_bonus = BTreeMap::new();
        for (fmt, ef) in &self.formats {
            if let Some(a) = ef.attaques {
                attaques_bonus.insert(*fmt, a);
            }
            if let Some(m) = ef.moral {
                moral_bonus.insert(*fmt, m);
            }
        }
        Patch {
            mouvement: self.mouvement.map(Modif::Delta),
            tir: self.tir.map(Modif::Delta),
            combat: self.combat.map(Modif::Delta),
            defense: self.defense.map(Modif::Delta),
            attaques_bonus,
            moral_bonus,
            ..Default::default()
        }
    }
}

/// Fiche d'unité telle que lue sur disque : tout est Option, la fiche n'écrit que ce qu'elle précise
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnitePartiel {
    pub id: Option<String>,
    pub faction: Option<String>,
    pub r#type: Option<TypeUnite>,
    #[serde(default)]
    pub archetype: Option<String>,
    #[serde(default)]
    pub nom: Option<Texte>,
    #[serde(default)]
    pub lore: Option<Texte>,
    #[serde(default)]
    pub mouvement: Option<u32>,
    #[serde(default)]
    pub tir: Option<u32>,
    #[serde(default)]
    pub combat: Option<u32>,
    #[serde(default)]
    pub defense: Option<u32>,
    #[serde(default)]
    pub capacites: Vec<CapaciteRef>,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub formats: BTreeMap<FormatId, FormatStats>,
    #[serde(default)]
    pub ecarts: Ecarts,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options_forcees: Vec<String>,
}

/// Wrapper TOML pour `data/archetypes.toml`.
/// Existe uniquement parce que le fichier a une clé racine `archetype`.
/// À terme contiendra des `Archetype` directement (pas des `UnitePartiel`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ArchetypesFile {
    #[serde(default)]
    pub archetype: BTreeMap<String, UnitePartiel>,
}

/// Définition d'un archétype : la statline complète, formats et capacités.
/// Les archétypes purs vivent dans `data/archetypes.toml` ; les unités
/// génériques (`faction = "generique"`) en sont converties via `to_archetype()`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Archetype {
    #[serde(default)]
    pub r#type: Option<TypeUnite>,
    #[serde(default)]
    pub mouvement: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tir: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    #[serde(default)]
    pub formats: BTreeMap<FormatId, FormatStats>,
    #[serde(default)]
    pub capacites: Vec<CapaciteRef>,
}

/// L'unité complète : n'existe qu'après fusion archétype, c'est ELLE qui est validée, calculée, exportée.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Unite {
    pub id: String,
    pub faction: String,
    pub r#type: TypeUnite,
    pub nom: Texte,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lore: Option<Texte>,
    pub mouvement: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tir: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    #[serde(default)]
    pub capacites: Vec<CapaciteRef>,
    #[serde(default)]
    pub options: Vec<String>,
    pub formats: BTreeMap<FormatId, FormatStats>,
}

impl UnitePartiel {
    /// Convertit une unité générique en archétype héritable.
    /// Perd : id, faction, nom, lore, options, ecarts, equipement, equipements_disponibles
    /// (ce sont des propriétés de la fiche, pas de l'archétype).
    pub fn to_archetype(&self) -> Archetype {
        Archetype {
            r#type: self.r#type,
            mouvement: self.mouvement,
            tir: self.tir,
            combat: self.combat,
            defense: self.defense,
            formats: self.formats.clone(),
            capacites: self.capacites.clone(),
        }
    }
}

impl Unite {
    /// Le profil d'un format donné : la seule pièce d'entrée de la formule.
    pub fn profil(&self, format: FormatId) -> Profil {
        let f = self.formats.get(&format);
        Profil {
            mouvement: self.mouvement,
            tir: self.tir,
            combat: self.combat,
            defense: self.defense,
            attaques: f.and_then(|f| f.attaques),
            moral: f.and_then(|f| f.moral),
            capacites: self.capacites.clone(),
        }
    }
}

// ============================================================
// Options : patchs déclaratifs

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modif {
    /// +2 / -1 appliqué à la valeur de base (Combat : -1 = meilleur)
    Delta(i32),
    /// Remplace la valeur (ex : destrier => mouvement 8)
    Fixe(u32),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mouvement: Option<Modif>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat: Option<Modif>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<Modif>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tir: Option<Modif>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attaques_bonus: BTreeMap<FormatId, i32>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub moral_bonus: BTreeMap<FormatId, i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacites_ajoutees: Vec<CapaciteRef>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacites_retirees: Vec<CapaciteRetiree>,
}

/// Identifie une capacité à retirer (id + qual). Séparé de `CapaciteRef`
/// parce qu'on n'a pas besoin de la valeur pour retirer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapaciteRetiree {
    pub id: CapaciteId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qual: Option<Qualification>,
}

#[derive(Debug)]
pub enum ErreurPatch {
    HorsBornes { champ: &'static str, valeur: i64 },
}

impl std::fmt::Display for ErreurPatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::HorsBornes { champ, valeur } => {
                write!(f, "option hors bornes : {champ} = {valeur}")
            }
        }
    }
}

impl std::error::Error for ErreurPatch {}

fn borne(v: i64, min: i64, max: i64, champ: &'static str) -> Result<u32, ErreurPatch> {
    if v < min || v > max {
        Err(ErreurPatch::HorsBornes { champ, valeur: v })
    } else {
        Ok(v as u32)
    }
}

impl Profil {
    /// Applique un patch d'option ; garanti dans les bornes du jeu, sinon erreur.
    pub fn appliquer(&self, patch: &Patch) -> Result<Profil, ErreurPatch> {
        let mut p = self.clone();
        if let Some(m) = patch.mouvement {
            p.mouvement = match m {
                Modif::Fixe(v) => v,
                Modif::Delta(d) => borne(self.mouvement as i64 + d as i64, 1, 20, "mouvement")?,
            };
        }
        if let Some(m) = patch.combat {
            let base = p.combat.map(|c| c as i64).unwrap_or(0);
            let v = match m {
                Modif::Fixe(x) => x as i64,
                Modif::Delta(d) => base + d as i64,
            };
            let v = borne(v, 2, 6, "combat")?;
            p.combat = Some(v);
        }
        if let Some(m) = patch.defense {
            let base = p.defense.map(|d| d as i64).unwrap_or(0);
            let v = match m {
                Modif::Fixe(x) => x as i64,
                Modif::Delta(d) => base + d as i64,
            };
            let v = borne(v, 1, 6, "defense")?;
            p.defense = Some(v);
        }
        if let Some(m) = patch.tir {
            let base = p.tir.map(|t| t as i64).unwrap_or(0);
            let v = match m {
                Modif::Fixe(x) => x as i64,
                Modif::Delta(d) => base + d as i64,
            };
            let v = borne(v, 2, 6, "tir")?;
            p.tir = Some(v);
        }

        for cap in &patch.capacites_ajoutees {
            if let Some(existing) = p
                .capacites
                .iter_mut()
                .find(|c| c.id == cap.id && c.qual == cap.qual)
            {
                *existing = existing.fusionner(cap);
            } else {
                p.capacites.push(cap.clone());
            }
        }

        for retiree in &patch.capacites_retirees {
            p.capacites
                .retain(|c| !(c.id == retiree.id && c.qual == retiree.qual));
        }
        Ok(p)
    }
}

// ==========================================================
// Catalogue (capacités + options) et libellés dérivés

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefCapacite {
    pub nom: Texte,
    pub texte: Texte,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub texte_sans_val: Option<Texte>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_glossaire: Option<Texte>,
}

impl Qualification {
    pub fn nom(&self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Qualification::Melee, Locale::Fr) => "Mêlée",
            (Qualification::Melee, Locale::En) => "Melee",
            (Qualification::Tir, Locale::Fr) => "Tir",
            (Qualification::Tir, Locale::En) => "Shooting",
        }
    }
}

impl DefCapacite {
    /// Résolution pour une instance d'unité (fiche) : `{val}` et `{val_x2}`.
    /// Bascule sur `texte_sans_val` si `val == None` et que la variante existe.
    pub fn texte_resolu(&self, cap: &CapaciteRef, locale: Locale) -> String {
        let base = if cap.val.is_none() {
            self.texte_sans_val
                .as_ref()
                .map(|t| t.get(locale))
                .unwrap_or_else(|| self.texte.get(locale))
        } else {
            self.texte.get(locale)
        };

        let mut s = base.to_string();
        if let Some(v) = cap.val {
            s = s.replace("{val}", &v.to_string());
            s = s.replace("{val_x2}", &(v * 2).to_string());
        }
        s
    }

    /// Résolution pour le glossaire : `{val}` → `X`, `{val_x2}` → `2X`.
    pub fn texte_glossaire(&self, locale: Locale) -> String {
        self.texte
            .get(locale)
            .replace("{val}", "X")
            .replace("{val_x2}", "2X")
    }

    /// "Portée (12)" — le libellé affichable de l'instance (pour les fiches).
    pub fn libelle(&self, cap: &CapaciteRef, locale: Locale) -> String {
        match cap.val {
            Some(v) => format!("{} ({})", self.nom.get(locale), v),
            None => self.nom.get(locale).to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefOption {
    pub nom: Texte,
    #[serde(default)]
    pub patch: Patch,
    /// Groupe d'exclusivité : deux options du même groupe ne peuvent coexister.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groupe: Option<String>,
    /// Options que cette option interdit (par id).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exclut: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalogue {
    pub capacites: BTreeMap<CapaciteId, DefCapacite>,
    pub options: BTreeMap<String, DefOption>,
}

/// Libellé d'affichage d'un patch, DÉRIVÉ du patch (jamais saisi à la main).
/// Les noms de stats viennent de libelles.toml : zéro chaîne localisée en dur, zéro duplication. Un seul code produit le texte pour le bundle, donc le livre et l'app.
pub fn patch_libelle(
    patch: &Patch,
    catalogue: &Catalogue,
    libelles: &Libelles,
    locale: Locale,
) -> String {
    let stat = |cle: &str| {
        libelles
            .stat
            .get(cle)
            .map(|t| t.get(locale).to_string())
            .unwrap_or_else(|| cle.to_string())
    };
    let mut parties: Vec<String> = Vec::new();
    match patch.mouvement {
        Some(Modif::Fixe(v)) => parties.push(format!("{}\" {}", v, stat("mouvement"))),
        Some(Modif::Delta(d)) => parties.push(format!("{} {d:+}", stat("mouvement"))),
        None => {}
    }
    for (cle, modif) in [("combat", patch.combat), ("defense", patch.defense)] {
        if let Some(Modif::Delta(d)) = modif {
            parties.push(format!("{d:+} {}", stat(cle)));
        }
    }
    for cap in &patch.capacites_ajoutees {
        let nom = catalogue
            .capacites
            .get(&cap.id)
            .map(|d| d.nom.get(locale).to_string())
            .unwrap_or_else(|| format!("{:?}", cap.id));

        let mut details: Vec<String> = Vec::new();
        if let Some(v) = cap.val {
            details.push(v.to_string());
        }
        if let Some(q) = cap.qual {
            details.push(q.nom(locale).to_string());
        }

        if details.is_empty() {
            parties.push(nom);
        } else {
            parties.push(format!("{} [{}]", nom, details.join(", ")));
        }
    }
    parties.join(", ")
}

// ============================================================
// Factions, règles, glossaire

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Faction {
    pub id: String,
    pub nom: Texte,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lore: Option<Texte>,
    #[serde(default)]
    pub capacites_faction: Vec<CapaciteRef>,
}

// L'arbre du livre (Noeud) vit aussi dans le modèle
// Le parsing Markdown (comrak + directives) vit dans regiment-gen.

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Libelles {
    #[serde(default)]
    pub format: BTreeMap<FormatId, Texte>,
    #[serde(default)]
    pub r#type: BTreeMap<TypeUnite, Texte>,
    #[serde(default)]
    pub stat: BTreeMap<String, Texte>,
    #[serde(default)]
    pub fiche: BTreeMap<String, Texte>,
    #[serde(default)]
    pub livre: BTreeMap<String, Texte>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Terme {
    pub fr: String,
    pub en: String,
    pub def: Texte,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Glossaire {
    #[serde(default)]
    pub terme: BTreeMap<String, Terme>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum Noeud {
    Titre {
        id: String,
        niveau: u8,
        texte: String,
    },
    Para {
        c: Vec<Noeud>,
    },
    Liste {
        ordonnee: bool,
        items: Vec<Vec<Noeud>>,
    },
    Figure {
        id: String,
        src: String,
        legende: String,
    },
    Texte {
        v: String,
    },
    Gras {
        c: Vec<Noeud>,
    },
    Emph {
        c: Vec<Noeud>,
    },
    Terme {
        id: String,
        affiche: String,
    },
    Label {
        cle: String,
    },
    Capacites,
    Tableau {
        entetes: Vec<Vec<Noeud>>,
        lignes: Vec<Vec<Vec<Noeud>>>,
    },
    Ref {
        cible: String,
        affiche: String,
    },
    Unite {
        id: String,
    },
    Note {
        c: Vec<Noeud>,
    },
    Encadre {
        c: Vec<Noeud>,
    },
    Centre {
        c: Vec<Noeud>,
    },
}

// ============================================================
// Chargement

#[derive(Debug)]
pub enum ErreurChargement {
    Io(String),
    Deser { fichier: String, cause: String },
}

impl std::fmt::Display for ErreurChargement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(msg) => write!(f, "erreur d'E/S : {msg}"),
            Self::Deser { fichier, cause } => {
                write!(f, "TOML invalide dans {fichier} :\n  {cause}")
            }
        }
    }
}

impl std::error::Error for ErreurChargement {}

pub fn lire_toml<T: serde::de::DeserializeOwned>(chemin: &Path) -> Result<T, ErreurChargement> {
    let contenu =
        std::fs::read_to_string(chemin).map_err(|e| ErreurChargement::Io(e.to_string()))?;
    toml::from_str(&contenu).map_err(|e| ErreurChargement::Deser {
        fichier: chemin.display().to_string(),
        cause: e.to_string(),
    })
}

pub fn charger_unites(racine: &Path) -> Result<Vec<UnitePartiel>, ErreurChargement> {
    let mut unites = Vec::new();
    for entree in WalkDir::new(racine).into_iter().filter_map(Result::ok) {
        let chemin = entree.path();
        if chemin.is_file() && chemin.extension().and_then(|e| e.to_str()) == Some("toml") {
            unites.push(lire_toml(chemin)?);
        }
    }
    Ok(unites)
}

pub fn charger_factions(racine: &Path) -> Result<BTreeMap<String, Faction>, ErreurChargement> {
    let mut factions = BTreeMap::new();
    for entree in WalkDir::new(racine).into_iter().filter_map(Result::ok) {
        let chemin = entree.path();
        if chemin.is_file() && chemin.extension().and_then(|e| e.to_str()) == Some("toml") {
            let f: Faction = lire_toml(chemin)?;
            factions.insert(f.id.clone(), f);
        }
    }
    Ok(factions)
}

// ============================================================
// Validation : on échoue fort, avec TOUTES les erreurs d'un coup

#[derive(Debug)]
pub enum ErreurValidation {
    OptionInconnue {
        unite: String,
        option: String,
    },
    CapaciteSansDefinition {
        unite: String,
        capacite: CapaciteId,
    },
    FactionInconnue {
        unite: String,
        faction: String,
    },
    FormatInvalide {
        unite: String,
        format: FormatId,
        type_unite: TypeUnite,
    },
    FormatSansMoralNiAttaques {
        unite: String,
        format: FormatId,
    },
    IdDuplique {
        id: String,
    },
}

/// Valide les unités FUSIONNÉES (complètes) ; les lints de fusion (écarts, doublons, types, archétype inconnu)
///  vivent dans l'étape de fusion, côté gen, elles voient les structs partiels.
pub fn valider(
    unites: &[Unite],
    catalogue: &Catalogue,
    factions: &BTreeMap<String, Faction>,
) -> Vec<ErreurValidation> {
    let mut erreurs = Vec::new();
    let mut vus = BTreeSet::new();
    for u in unites {
        if !vus.insert(&u.id) {
            erreurs.push(ErreurValidation::IdDuplique { id: u.id.clone() });
        }
        if !factions.contains_key(&u.faction) {
            erreurs.push(ErreurValidation::FactionInconnue {
                unite: u.id.clone(),
                faction: u.faction.clone(),
            });
        }
        for o in &u.options {
            if !catalogue.options.contains_key(o) {
                erreurs.push(ErreurValidation::OptionInconnue {
                    unite: u.id.clone(),
                    option: o.clone(),
                });
            }
        }
        for c in &u.capacites {
            if !catalogue.capacites.contains_key(&c.id) {
                erreurs.push(ErreurValidation::CapaciteSansDefinition {
                    unite: u.id.clone(),
                    capacite: c.id,
                });
            }
        }
        for (format, stats) in &u.formats {
            if !u.r#type.formats_valides().contains(format) {
                erreurs.push(ErreurValidation::FormatInvalide {
                    unite: u.id.clone(),
                    format: *format,
                    type_unite: u.r#type,
                });
            }
            if *format != FormatId::Individuel && stats.attaques.is_none() && stats.moral.is_none()
            {
                erreurs.push(ErreurValidation::FormatSansMoralNiAttaques {
                    unite: u.id.clone(),
                    format: *format,
                });
            }
        }
    }
    erreurs
}

/// Avertissements i18n (non bloquants, mais listés à chaque build).
pub fn avertissements_i18n(unites: &[Unite], catalogue: &Catalogue) -> Vec<String> {
    let mut a = Vec::new();
    for u in unites {
        if u.nom.traduction_manquante() {
            a.push(format!("{} : nom EN manquant", u.id));
        }
        if let Some(l) = &u.lore {
            if l.traduction_manquante() {
                a.push(format!("{} : lore EN manquant", u.id));
            }
        }
    }
    for (id, c) in &catalogue.capacites {
        if c.nom.traduction_manquante() || c.texte.traduction_manquante() {
            a.push(format!("capacité {id:?} : traduction EN manquante"));
        }
    }
    for (id, o) in &catalogue.options {
        if o.nom.traduction_manquante() {
            a.push(format!("option {id} : traduction EN manquante"));
        }
    }
    a
}

/// meta données de crédits du jeu, pour l'instant auteur et testeurs,
/// à incrémenter si besoin, exporté dans le bundle json
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Credits {
    #[serde(default)]
    pub auteur: String,
    #[serde(default)]
    pub testeurs: Vec<String>,
}

#[cfg(test)]
mod tests_patch {
    use super::*;

    fn profil_base() -> Profil {
        Profil {
            mouvement: 5,
            tir: None,
            combat: Some(4),
            defense: Some(3),
            attaques: Some(10),
            moral: Some(6),
            capacites: vec![
                CapaciteRef {
                    id: CapaciteId::Impact,
                    val: Some(1),
                    qual: None,
                },
                CapaciteRef {
                    id: CapaciteId::Phalange,
                    val: None,
                    qual: None,
                },
            ],
        }
    }

    #[test]
    fn patch_tir() {
        let base = profil_base();
        let patch = Patch {
            tir: Some(Modif::Fixe(4)),
            ..Default::default()
        };
        let p = base.appliquer(&patch).unwrap();
        assert_eq!(p.tir, Some(4));
    }

    #[test]
    fn patch_retire_capacite() {
        let base = profil_base();
        let patch = Patch {
            capacites_retirees: vec![CapaciteRetiree {
                id: CapaciteId::Impact,
                qual: None,
            }],
            ..Default::default()
        };
        let p = base.appliquer(&patch).unwrap();
        assert!(!p.capacites.iter().any(|c| c.id == CapaciteId::Impact));
        assert!(p.capacites.iter().any(|c| c.id == CapaciteId::Phalange));
    }

    #[test]
    fn patch_retire_capacite_absente_no_panic() {
        let base = profil_base();
        let patch = Patch {
            capacites_retirees: vec![CapaciteRetiree {
                id: CapaciteId::Devastateur,
                qual: None,
            }],
            ..Default::default()
        };
        // Ne doit pas panic, ne doit pas changer le profil
        let p = base.appliquer(&patch).unwrap();
        assert_eq!(p.capacites.len(), base.capacites.len());
    }
}

#[cfg(test)]
mod tests_fusion {
    use super::*;

    fn cap(id: CapaciteId, val: Option<u32>) -> CapaciteRef {
        CapaciteRef {
            id,
            val,
            qual: None,
        }
    }

    fn profil_avec(caps: Vec<CapaciteRef>) -> Profil {
        Profil {
            mouvement: 5,
            tir: None,
            combat: Some(4),
            defense: Some(3),
            attaques: Some(10),
            moral: Some(6),
            capacites: caps,
        }
    }

    #[test]
    fn inspiration_max() {
        let a = cap(CapaciteId::Inspiration, Some(6));
        let b = cap(CapaciteId::Inspiration, Some(9));
        assert_eq!(a.fusionner(&b).val, Some(9));
        assert_eq!(b.fusionner(&a).val, Some(9)); // symétrique
    }

    #[test]
    fn inspiration_identique() {
        let a = cap(CapaciteId::Inspiration, Some(6));
        let b = cap(CapaciteId::Inspiration, Some(6));
        assert_eq!(a.fusionner(&b).val, Some(6)); // pas 12
    }

    #[test]
    fn impact_somme() {
        let a = cap(CapaciteId::Impact, Some(1));
        let b = cap(CapaciteId::Impact, Some(2));
        assert_eq!(a.fusionner(&b).val, Some(3));
    }

    #[test]
    fn puissant_somme() {
        let a = cap(CapaciteId::Puissant, Some(1));
        let b = cap(CapaciteId::Puissant, Some(3));
        assert_eq!(a.fusionner(&b).val, Some(4));
    }

    #[test]
    fn portee_max() {
        let a = cap(CapaciteId::Portee, Some(12));
        let b = cap(CapaciteId::Portee, Some(24));
        assert_eq!(a.fusionner(&b).val, Some(24));
    }

    #[test]
    fn some_gagne_contre_none() {
        let with = cap(CapaciteId::Inspiration, Some(6));
        let without = cap(CapaciteId::Inspiration, None);
        assert_eq!(with.fusionner(&without).val, Some(6));
        assert_eq!(without.fusionner(&with).val, Some(6));
    }

    #[test]
    fn none_plus_none() {
        let a = cap(CapaciteId::Inspiration, None);
        let b = cap(CapaciteId::Inspiration, None);
        assert_eq!(a.fusionner(&b).val, None);
    }

    #[test]
    fn qual_differents_ne_fusionnent_pas_ensemble() {
        // Deux Puissant, l'un Tir, l'autre Mêlée : restent séparés dans le profil
        let base = profil_avec(vec![]);
        let patch = Patch {
            capacites_ajoutees: vec![
                CapaciteRef {
                    id: CapaciteId::Puissant,
                    val: Some(1),
                    qual: Some(Qualification::Tir),
                },
                CapaciteRef {
                    id: CapaciteId::Puissant,
                    val: Some(1),
                    qual: Some(Qualification::Melee),
                },
            ],
            ..Default::default()
        };
        let p = base.appliquer(&patch).unwrap();
        let puissants: Vec<_> = p
            .capacites
            .iter()
            .filter(|c| c.id == CapaciteId::Puissant)
            .collect();
        assert_eq!(puissants.len(), 2); // pas fusionnés
        assert_eq!(puissants[0].val, Some(1));
        assert_eq!(puissants[1].val, Some(1));
    }

    #[test]
    fn appliquer_fusionne_inspiration() {
        // Un profil avec Inspiration 6 + un patch qui ajoute Inspiration 9 = 9
        let base = profil_avec(vec![cap(CapaciteId::Inspiration, Some(6))]);
        let patch = Patch {
            capacites_ajoutees: vec![cap(CapaciteId::Inspiration, Some(9))],
            ..Default::default()
        };
        let p = base.appliquer(&patch).unwrap();
        let insp: Vec<_> = p
            .capacites
            .iter()
            .filter(|c| c.id == CapaciteId::Inspiration)
            .collect();
        assert_eq!(insp.len(), 1); // une seule entrée
        assert_eq!(insp[0].val, Some(9));
    }

    #[test]
    fn appliquer_additionne_impact() {
        // Impact 1 + Impact 2 = Impact 3
        let base = profil_avec(vec![cap(CapaciteId::Impact, Some(1))]);
        let patch = Patch {
            capacites_ajoutees: vec![cap(CapaciteId::Impact, Some(2))],
            ..Default::default()
        };
        let p = base.appliquer(&patch).unwrap();
        let impacts: Vec<_> = p
            .capacites
            .iter()
            .filter(|c| c.id == CapaciteId::Impact)
            .collect();
        assert_eq!(impacts.len(), 1);
        assert_eq!(impacts[0].val, Some(3));
    }
}

#[cfg(test)]
mod tests_archetype {
    use super::*;

    #[test]
    fn archetype_par_defaut() {
        let a = Archetype::default();
        assert!(a.capacites.is_empty());
        assert!(a.formats.is_empty());
    }

    #[test]
    fn to_archetype_depuis_unite_partiel() {
        let p = UnitePartiel {
            id: Some("u1".to_string()),
            faction: Some("f1".to_string()),
            r#type: Some(TypeUnite::Infanterie),
            mouvement: Some(5),
            combat: Some(4),
            defense: Some(3),
            nom: Some(Texte {
                fr: "U1".to_string(),
                en: None,
            }),
            ..Default::default()
        };
        let a = p.to_archetype();
        assert_eq!(a.r#type, Some(TypeUnite::Infanterie));
        assert_eq!(a.mouvement, Some(5));
        assert_eq!(a.combat, Some(4));
        assert_eq!(a.defense, Some(3));
    }

    #[test]
    fn ecarts_to_patch() {
        let e = Ecarts {
            mouvement: Some(1),
            combat: Some(-1),
            defense: None,
            formats: {
                let mut m = BTreeMap::new();
                m.insert(
                    FormatId::Troupe,
                    EcartsFormat {
                        attaques: Some(2),
                        moral: None,
                    },
                );
                m
            },
            ..Default::default()
        };
        let patch = e.to_patch();
        assert_eq!(patch.mouvement, Some(Modif::Delta(1)));
        assert_eq!(patch.combat, Some(Modif::Delta(-1)));
        assert_eq!(patch.defense, None);
        assert_eq!(patch.attaques_bonus.get(&FormatId::Troupe), Some(&2));
    }
}
