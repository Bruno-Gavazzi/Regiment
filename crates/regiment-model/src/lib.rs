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
// Identifiants stables
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Ord, PartialOrd)]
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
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
// Capacités structurées
// ============================================================

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CapaciteRef {
    pub id: CapaciteId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub val: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qual: Option<Qualification>,
}

impl CapaciteRef {
    pub fn s_applique_a(&self, phase: Phase) -> bool {
        match self.qual {
            None => true,
            Some(Qualification::Tir) => phase == Phase::Tir,
            Some(Qualification::Melee) => phase == Phase::Melee,
        }
    }
}

// ============================================================
// Règles dérivées
// ============================================================

impl TypeUnite {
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
    pub fn formats_valides(self) -> &'static [FormatId] {
        match self {
            Self::Titan | Self::MachineDeGuerre => &[FormatId::Large],
            Self::Individuel => &[FormatId::Individuel],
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
    pub fn puissance(self, ty: TypeUnite) -> u32 {
        match self {
            Self::Regiment => 3,
            Self::Large if ty == TypeUnite::Titan => 2,
            _ => 1,
        }
    }
    pub fn nom(self, locale: Locale) -> &'static str {
        match (self, locale) {
            (Self::Troupe, Locale::Fr) => "Troupe",
            (Self::Troupe, Locale::En) => "Troop",
            (Self::Regiment, Locale::Fr) => "Régiment",
            (Self::Regiment, Locale::En) => "Regiment",
            (Self::Large, _) => "Large",
            (Self::Unique, Locale::Fr) => "Unique",
            (Self::Unique, Locale::En) => "Single",
            (Self::Individuel, Locale::Fr) => "Individuel",
            (Self::Individuel, Locale::En) => "Individual",
        }
    }
}

// ============================================================
// Profil et Unité
// ============================================================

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

impl Unite {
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
// Options et Patchs
// ============================================================

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modif {
    Delta(i32),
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub capacites_ajoutees: Vec<CapaciteRef>,
}

#[derive(Debug)]
pub enum ErreurPatch {
    HorsBornes { champ: &'static str, valeur: i64 },
}

fn borne(v: i64, min: i64, max: i64, champ: &'static str) -> Result<u32, ErreurPatch> {
    if v < min || v > max {
        Err(ErreurPatch::HorsBornes { champ, valeur: v })
    } else {
        Ok(v as u32)
    }
}

impl Profil {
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
        for cap in &patch.capacites_ajoutees {
            if let Some(existing) = p
                .capacites
                .iter_mut()
                .find(|c| c.id == cap.id && c.qual == cap.qual)
            {
                if let (Some(a), Some(b)) = (existing.val, cap.val) {
                    existing.val = Some(a + b);
                }
            } else {
                p.capacites.push(cap.clone());
            }
        }
        Ok(p)
    }
}

// ============================================================
// Catalogue et I/O
// ============================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DefCapacite {
    pub nom: Texte,
    pub texte: Texte,
}

impl DefCapacite {
    pub fn texte_resolu(&self, cap: &CapaciteRef, locale: Locale) -> String {
        let mut s = self.texte.get(locale).to_string();
        if let Some(v) = cap.val {
            s = s.replace("{val}", &v.to_string());
            s = s.replace("{val_x2}", &(v * 2).to_string());
        }
        s
    }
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
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalogue {
    pub capacites: BTreeMap<CapaciteId, DefCapacite>,
    pub options: BTreeMap<String, DefOption>,
}

#[derive(Debug)]
pub enum ErreurChargement {
    Io(String),
    Deser { fichier: String, cause: String },
}

impl std::fmt::Display for ErreurChargement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "Erreur I/O: {e}"),
            Self::Deser { fichier, cause } => {
                write!(f, "Erreur de désérialisation dans {fichier}: {cause}")
            }
        }
    }
}

impl std::error::Error for ErreurChargement {}

pub fn charger_unites(racine: &Path) -> Result<Vec<Unite>, ErreurChargement> {
    let mut unites = Vec::new();
    if !racine.exists() {
        return Ok(unites);
    }
    for entree in WalkDir::new(racine).into_iter().filter_map(Result::ok) {
        let chemin = entree.path();
        if !chemin.is_file() || chemin.extension().and_then(|e| e.to_str()) != Some("toml") {
            continue;
        }
        let contenu =
            std::fs::read_to_string(chemin).map_err(|e| ErreurChargement::Io(e.to_string()))?;
        let u: Unite = toml::from_str(&contenu).map_err(|e| ErreurChargement::Deser {
            fichier: chemin.display().to_string(),
            cause: e.to_string(),
        })?;
        unites.push(u);
    }
    Ok(unites)
}

// ============================================================
// Validation
// ============================================================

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

pub fn valider(unites: &[Unite], catalogue: &Catalogue) -> Vec<ErreurValidation> {
    let mut erreurs = Vec::new();
    let mut vus = BTreeSet::new();
    for u in unites {
        if !vus.insert(&u.id) {
            erreurs.push(ErreurValidation::IdDuplique { id: u.id.clone() });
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
        for (f, _) in &u.formats {
            if !u.r#type.formats_valides().contains(f) {
                erreurs.push(ErreurValidation::FormatInvalide {
                    unite: u.id.clone(),
                    format: *f,
                    type_unite: u.r#type,
                });
            }
        }
    }
    erreurs
}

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
