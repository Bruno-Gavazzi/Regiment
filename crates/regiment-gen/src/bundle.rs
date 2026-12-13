//! LE bundle

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use regiment_model::*;
use regiment_points::Meta;

use crate::livre::Livre;

#[derive(Debug, Clone, Serialize)]
pub struct CalculFormat {
    pub points: u32,
    pub couts_options: BTreeMap<String, i32>,
}

#[derive(Serialize)]
pub struct Bundle {
    pub version_livre: String,
    pub formule_version: u32,
    pub credits: Credits,
    pub libelles: Libelles,
    pub factions: BTreeMap<String, Faction>,
    pub glossaire: BTreeMap<String, Terme>,
    pub capacites: BTreeMap<CapaciteId, CapaciteReference>,
    pub options: BTreeMap<String, DefOption>,
    pub livre: Livre,
    pub sommaires: BTreeMap<String, Vec<String>>,
    pub unites: BTreeMap<String, UniteBundle>,
}

#[derive(Serialize)]
pub struct CapaciteBundle {
    pub id: CapaciteId,
    pub val: Option<u32>,
    pub qual: Option<Qualification>,
    pub nom: Texte,
    pub texte: Texte,
}

#[derive(Debug, Clone, Serialize)]
pub struct CapaciteReference {
    pub id: CapaciteId,
    pub nom: Texte,
    /// `{val}` → `X`, `{val_x2}` → `2X`, `{qual}` → `Mêlée ou Tir`.
    pub texte: Texte,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub texte_sans_val: Option<Texte>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<Texte>,
}

impl CapaciteReference {
    fn from_def(id: CapaciteId, def: &DefCapacite) -> Self {
        // On regarde le texte brut pour savoir ce que la capacité accepte
        let a_val = def.texte.fr.contains("{val}") || def.texte.fr.contains("{val_x2}");
        let a_qual = def.texte.fr.contains("{qual}") || def.texte.fr.contains("{qual?");

        // On construit le suffixe : (X), (Mêlée ou Tir) ou (X, Mêlée ou Tir)
        let suffixe = match (a_val, a_qual) {
            (true, true) => " (X, Mêlée ou Tir)",
            (true, false) => " (X)",
            (false, true) => " (Mêlée ou Tir)",
            (false, false) => "",
        };

        let nom = Texte {
            fr: format!("{}{}", def.nom.fr, suffixe),
            en: def.nom.en.as_ref().map(|en| format!("{}{}", en, suffixe)), // Suffixe EN simplifié
        };

        Self {
            id,
            nom,
            texte: Texte {
                fr: def.texte_glossaire(Locale::Fr),
                en: Some(def.texte_glossaire(Locale::En)),
            },
            texte_sans_val: def.texte_sans_val.clone(),
            note: def.note_glossaire.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct FormatBundle {
    pub id: FormatId,
    pub nom: Texte,     // depuis libelles.toml
    pub socle: String,  // dérivé : FormatId::socle(type)
    pub taille: u32,    // dérivé : TypeUnite::taille()
    pub puissance: u32, // dérivé : FormatId::puissance(type)
    pub attaques: Option<u32>,
    pub moral: Option<u32>,
    pub points: u32, // précalculé
}

#[derive(Serialize)]
pub struct OptionBundle {
    pub id: String,
    pub nom: Texte,
    pub libelle: Texte, // patch_libelle, DÉRIVÉ du patch, par langue
    pub couts: BTreeMap<FormatId, i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub groupe: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub exclut: Vec<Texte>,
}

#[derive(Serialize)]
pub struct UniteBundle {
    pub id: String,
    pub faction: String,
    pub r#type: TypeUnite,
    pub taille: u32,
    pub nom: Texte,
    pub lore: Option<Texte>,
    pub mouvement: u32,
    pub tir: Option<u32>,
    pub combat: Option<u32>,
    pub defense: Option<u32>,
    pub capacites: Vec<CapaciteBundle>,
    pub formats: Vec<FormatBundle>,
    pub options: Vec<OptionBundle>,
}

#[allow(clippy::too_many_arguments)]
pub fn ecrire_bundle(
    chemin: &str,
    version_livre: &str,
    meta: &Meta,
    libelles: &Libelles,
    factions: &BTreeMap<String, Faction>,
    glossaire: &BTreeMap<String, Terme>,
    livre: &Livre,
    catalogue: &Catalogue,
    unites: &[Unite],
    calculs: &BTreeMap<String, BTreeMap<FormatId, CalculFormat>>,
    credits: &Credits,
) -> Result<(), Box<dyn std::error::Error>> {
    // Sommaires : l'ordre du livre par faction = type, puis nom.
    // Décision d'édition, précalculée ici, jamais en Typst.
    let mut par_faction: BTreeMap<&str, Vec<&Unite>> = BTreeMap::new();
    for u in unites {
        par_faction.entry(u.faction.as_str()).or_default().push(u);
    }
    let sommaires: BTreeMap<String, Vec<String>> = par_faction
        .into_iter()
        .map(|(f, mut liste)| {
            liste.sort_by(|a, b| (a.r#type, &a.nom.fr).cmp(&(b.r#type, &b.nom.fr)));
            (
                f.to_string(),
                liste.into_iter().map(|u| u.id.clone()).collect(),
            )
        })
        .collect();

    let mut bundle_unites = BTreeMap::new();
    for u in unites {
        let c = calculs.get(&u.id).expect("calculé plus haut");

        let capacites = u
            .capacites
            .iter()
            .map(|cap| {
                let def = catalogue.capacites.get(&cap.id).expect("validé plus haut");
                CapaciteBundle {
                    id: cap.id,
                    val: cap.val,
                    qual: cap.qual,
                    nom: def.nom.clone(),
                    texte: Texte {
                        fr: def.texte_resolu(cap, Locale::Fr),
                        en: Some(def.texte_resolu(cap, Locale::En)),
                    },
                }
            })
            .collect();

        let formats = u
            .formats
            .iter()
            .map(|(fmt, stats)| FormatBundle {
                id: *fmt,
                nom: libelles.format.get(fmt).cloned().unwrap_or_else(|| Texte {
                    fr: format!("{fmt:?}"),
                    en: None,
                }),
                socle: fmt.socle(u.r#type).to_string(),
                taille: u.r#type.taille(),
                puissance: fmt.puissance(u.r#type),
                attaques: stats.attaques,
                moral: stats.moral,
                points: c.get(fmt).map(|x| x.points).unwrap_or(0),
            })
            .collect();

        let options = u
            .options
            .iter()
            .map(|id_opt| {
                let def = catalogue.options.get(id_opt).expect("validé plus haut");

                // Filtre : on ne garde que les exclusions dont l'option est
                // effectivement proposée à cette unité.
                let exclut: Vec<Texte> = def
                    .exclut
                    .iter()
                    .filter(|other| u.options.contains(*other))
                    .filter_map(|other| catalogue.options.get(other).map(|o| o.nom.clone()))
                    .collect();

                let libelle = Texte {
                    fr: patch_libelle(&def.patch, catalogue, libelles, Locale::Fr),
                    en: Some(patch_libelle(&def.patch, catalogue, libelles, Locale::En)),
                };

                // Les coûts par format : on les récupère depuis `c` (les calculs précalculés)
                let mut couts = BTreeMap::new();
                for (fmt, calc) in c {
                    if let Some(co) = calc.couts_options.get(id_opt) {
                        couts.insert(*fmt, *co);
                    }
                }

                OptionBundle {
                    id: id_opt.clone(),
                    nom: def.nom.clone(),
                    libelle,
                    couts,
                    groupe: def.groupe.clone(),
                    exclut,
                }
            })
            .collect();

        bundle_unites.insert(
            u.id.clone(),
            UniteBundle {
                id: u.id.clone(),
                faction: u.faction.clone(),
                r#type: u.r#type,
                taille: u.r#type.taille(),
                nom: u.nom.clone(),
                lore: u.lore.clone(),
                mouvement: u.mouvement,
                tir: u.tir,
                combat: u.combat,
                defense: u.defense,
                capacites,
                formats,
                options,
            },
        );
    }
    let capacites_ref: BTreeMap<CapaciteId, CapaciteReference> = catalogue
        .capacites
        .iter()
        .map(|(id, def)| (*id, CapaciteReference::from_def(*id, def)))
        .collect();

    let bundle = Bundle {
        version_livre: version_livre.to_string(),
        formule_version: meta.formule_version,
        credits: credits.clone(),
        libelles: libelles.clone(),
        factions: factions.clone(),
        glossaire: glossaire.clone(),
        capacites: capacites_ref,
        options: catalogue.options.clone(),
        livre: livre.clone(),
        sommaires,
        unites: bundle_unites,
    };

    if let Some(d) = Path::new(chemin).parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(chemin, serde_json::to_string_pretty(&bundle)?)?;
    Ok(())
}
