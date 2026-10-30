use regiment_model::*;
use regiment_points::{cout_format, cout_option, Meta};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

#[derive(Serialize)]
pub struct Bundle {
    pub version_livre: String,
    pub formule_version: u32,
    pub capacites: BTreeMap<CapaciteId, DefCapacite>,
    pub options: BTreeMap<String, DefOption>,
    pub sommaires: BTreeMap<String, Vec<String>>,
    pub unites: BTreeMap<String, UniteBundle>,
}

#[derive(Serialize)]
pub struct UniteBundle {
    pub id: String,
    pub faction: String,
    pub r#type: TypeUnite,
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

#[derive(Serialize)]
pub struct CapaciteBundle {
    pub id: CapaciteId,
    pub val: Option<u32>,
    pub qual: Option<Qualification>,
    pub nom: Texte,
    pub texte: Texte,
}

#[derive(Serialize)]
pub struct FormatBundle {
    pub id: FormatId,
    pub nom: Texte,
    pub socle: String,
    pub puissance: u32,
    pub attaques: Option<u32>,
    pub moral: Option<u32>,
    pub points: u32,
}

#[derive(Serialize)]
pub struct OptionBundle {
    pub id: String,
    pub nom: Texte,
    pub patch: Patch,
    pub libelle_patch: Texte,
    pub couts_par_format: BTreeMap<FormatId, i32>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Chargement des données de configuration et des unités
    let meta_path = Path::new("data/meta.toml");
    let meta: Meta = if meta_path.exists() {
        toml::from_str(&fs::read_to_string(meta_path)?)?
    } else {
        // Fallback de test si meta.toml n'est pas encore créé
        Meta {
            formule_version: 1,
            taxe_troupe: 1.3333,
            poids_meta_defense: [0.05, 0.15, 0.50, 0.15, 0.10, 0.05],
            occurrences_medians: [0.0, 16.0, 40.0, 52.0, 52.0, 40.0, 16.0],
            etalon: regiment_points::Etalon {
                mouvement: 5,
                combat: 4,
                defense: 3,
                attaques: 20,
                moral: 10,
                cout_cible: 100.0,
            },
        }
    };

    let catalogue_path = Path::new("data/catalogue.toml");
    let catalogue: Catalogue = if catalogue_path.exists() {
        toml::from_str(&fs::read_to_string(catalogue_path)?)?
    } else {
        Catalogue::default()
    };

    let unites = charger_unites(Path::new("data/unites"))?;

    // 2. Validation (échec fort si erreurs)
    let erreurs = valider(&unites, &catalogue);
    if !erreurs.is_empty() {
        for e in &erreurs {
            eprintln!("❌ Erreur de validation : {e:?}");
        }
        std::process::exit(1);
    }
    for a in avertissements_i18n(&unites, &catalogue) {
        eprintln!("⚠️  {a}");
    }

    // 3. Calculs des points et des options par format
    let mut unites_bundle = BTreeMap::new();
    let mut sommaires: BTreeMap<String, Vec<String>> = BTreeMap::new();

    for u in &unites {
        sommaires
            .entry(u.faction.clone())
            .or_default()
            .push(u.id.clone());

        let mut formats_bundle = Vec::new();
        for (format, _) in &u.formats {
            let base = u.profil(*format);
            let points = cout_format(&base, *format, &meta)?;

            formats_bundle.push(FormatBundle {
                id: *format,
                nom: Texte {
                    fr: format.nom(Locale::Fr).to_string(),
                    en: Some(format.nom(Locale::En).to_string()),
                },
                socle: format.socle(u.r#type).to_string(),
                puissance: format.puissance(u.r#type),
                attaques: base.attaques,
                moral: base.moral,
                points,
            });
        }

        let mut options_bundle = Vec::new();
        for id_opt in &u.options {
            if let Some(def_opt) = catalogue.options.get(id_opt) {
                let mut couts_par_format = BTreeMap::new();
                for format in u.formats.keys() {
                    let base = u.profil(*format);
                    if let Ok(avec) = base.appliquer(&def_opt.patch) {
                        let cout = cout_option(&base, &avec, *format, &meta)?;
                        couts_par_format.insert(*format, cout);
                    }
                }
                options_bundle.push(OptionBundle {
                    id: id_opt.clone(),
                    nom: def_opt.nom.clone(),
                    patch: def_opt.patch.clone(),
                    libelle_patch: Texte {
                        fr: "Patch option".into(),
                        en: Some("Option patch".into()),
                    },
                    couts_par_format,
                });
            }
        }

        let mut caps_bundle = Vec::new();
        for cap in &u.capacites {
            if let Some(def_cap) = catalogue.capacites.get(&cap.id) {
                caps_bundle.push(CapaciteBundle {
                    id: cap.id,
                    val: cap.val,
                    qual: cap.qual,
                    nom: Texte {
                        fr: def_cap.libelle(cap, Locale::Fr),
                        en: Some(def_cap.libelle(cap, Locale::En)),
                    },
                    texte: Texte {
                        fr: def_cap.texte_resolu(cap, Locale::Fr),
                        en: Some(def_cap.texte_resolu(cap, Locale::En)),
                    },
                });
            }
        }

        unites_bundle.insert(
            u.id.clone(),
            UniteBundle {
                id: u.id.clone(),
                faction: u.faction.clone(),
                r#type: u.r#type,
                nom: u.nom.clone(),
                lore: u.lore.clone(),
                mouvement: u.mouvement,
                tir: u.tir,
                combat: u.combat,
                defense: u.defense,
                capacites: caps_bundle,
                formats: formats_bundle,
                options: options_bundle,
            },
        );
    }

    // 4. Émission du bundle unique
    fs::create_dir_all("bundle")?;
    let bundle = Bundle {
        version_livre: "0.3.2".to_string(),
        formule_version: meta.formule_version,
        capacites: catalogue.capacites,
        options: catalogue.options,
        sommaires,
        unites: unites_bundle,
    };

    let json_contenu = serde_json::to_string_pretty(&bundle)?;
    fs::write("bundle/regiment.json", json_contenu)?;

    println!(
        "✅ Bundle généré avec succès : bundle/regiment.json ({} unités)",
        unites.len()
    );
    Ok(())
}
