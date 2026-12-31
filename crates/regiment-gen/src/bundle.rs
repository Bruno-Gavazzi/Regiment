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

#[derive(Debug, Clone, Serialize)]
pub struct OptionEffets {
    pub retire: Vec<Texte>,
    pub ajoute: Vec<Texte>,
    pub effets: Vec<Texte>,
}

#[derive(Serialize)]
pub struct Bundle {
    pub schema_version: u32,
    pub generated_at: String,
    pub version_livre: String,
    pub formule_version: u32,
    pub credits: Credits,
    pub libelles: Libelles,
    pub factions: BTreeMap<String, Faction>,
    pub equipement: CatalogueEquipement,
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
    pub libelle: Texte,
    pub couts: BTreeMap<FormatId, i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effets_equipement: Option<OptionEffets>,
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
    pub equipement: Equipement,
}

fn calculer_effets_equipement(
    u: &Unite,
    format: FormatId,
    def: &DefOption,
    catalogue: &Catalogue,
    libelles: &Libelles,
) -> Option<OptionEffets> {
    // Rien à faire si l'option ne touche ni l'équipement ni les capacités du profil
    let a_equip =
        def.patch_equipement != Equipement::default() || !def.retire_equipement.is_empty();
    let a_caps_profil = !def.patch.capacites_ajoutees.is_empty();
    if !a_equip && !a_caps_profil {
        return None;
    }

    // On calcule l'unité "après option"
    let u_avec = u
        .avec_equipement(
            &def.patch_equipement,
            &def.retire_equipement,
            &catalogue.equipement,
        )
        .ok()?;

    let base = u.profil(format);
    let avec = u_avec.profil(format).appliquer(&def.patch).ok()?;

    let mut retire: Vec<Texte> = Vec::new();
    let mut ajoute: Vec<Texte> = Vec::new();
    let mut effets: Vec<Texte> = Vec::new();

    let eq_a = &u.equipement;
    let eq_b = &u_avec.equipement;

    // --- Bouclier ---
    if eq_a.bouclier != eq_b.bouclier {
        if let Some(id) = &eq_a.bouclier {
            if let Some(d) = catalogue.equipement.bouclier.get(id) {
                retire.push(d.nom.clone());
            }
        }
        if let Some(id) = &eq_b.bouclier {
            if let Some(d) = catalogue.equipement.bouclier.get(id) {
                ajoute.push(d.nom.clone());
            }
        }
    }

    // --- Arme de mêlée (None = arme_de_base implicite) ---
    let am_a = eq_a.arme_melee.as_deref().unwrap_or("arme_de_base");
    let am_b = eq_b.arme_melee.as_deref().unwrap_or("arme_de_base");
    if am_a != am_b {
        if let Some(d) = catalogue.equipement.arme_melee.get(am_a) {
            retire.push(d.nom.clone());
        }
        if let Some(d) = catalogue.equipement.arme_melee.get(am_b) {
            ajoute.push(d.nom.clone());
        }
    }

    // --- Arme de tir ---
    if eq_a.arme_tir != eq_b.arme_tir {
        if let Some(id) = &eq_a.arme_tir {
            if let Some(d) = catalogue.equipement.arme_tir.get(id) {
                retire.push(d.nom.clone());
            }
        }
        if let Some(id) = &eq_b.arme_tir {
            if let Some(d) = catalogue.equipement.arme_tir.get(id) {
                ajoute.push(d.nom.clone());
            }
        }
    }

    // --- Armure ---
    let arm_a = eq_a.armure.as_deref().unwrap_or("base");
    let arm_b = eq_b.armure.as_deref().unwrap_or("base");
    if arm_a != arm_b {
        if let Some(d) = catalogue.equipement.armure.get(arm_a) {
            retire.push(d.nom.clone());
        }
        if let Some(d) = catalogue.equipement.armure.get(arm_b) {
            ajoute.push(d.nom.clone());
        }
    }

    // --- Delta Défense ---
    let def_a = base.defense.unwrap_or(0) as i32;
    let def_b = avec.defense.unwrap_or(0) as i32;
    if def_a != def_b {
        let delta = def_b - def_a;
        let st = libelles.stat.get("defense").cloned().unwrap_or(Texte {
            fr: "Défense".into(),
            en: Some("Defense".into()),
        });
        effets.push(Texte {
            fr: format!("{} {:+}", st.fr, delta),
            en: st.en.as_ref().map(|s| format!("{s} {delta:+}")),
        });
    }

    // Capacités ajoutées OU modifiées
    for cap in &avec.capacites {
        let ancienne = base
            .capacites
            .iter()
            .find(|c| c.id == cap.id && c.qual == cap.qual);
        let Some(d) = catalogue.capacites.get(&cap.id) else {
            continue;
        };
        let est_nouvelle = match ancienne {
            None => true,
            Some(a) => a.val != cap.val,
        };
        if !est_nouvelle {
            continue;
        }

        // La capacité vient-elle du patch de l'option elle-même (Vol, etc.) ?
        let vient_patch_profil = def
            .patch
            .capacites_ajoutees
            .iter()
            .any(|c| c.id == cap.id && c.qual == cap.qual);

        if vient_patch_profil && !est_additive(cap.id) {
            // → "Ajoute Vol" (au lieu de "**Vol** [Vol]")
            ajoute.push(d.nom.clone());
        } else if est_additive(cap.id) {
            // → "Impact +1" (bloc inchangé)
            let base_val = ancienne.and_then(|a| a.val).unwrap_or(0) as i32;
            let new_val = cap.val.unwrap_or(0) as i32;
            let delta = new_val - base_val;
            if delta != 0 {
                let nom_fr = d.nom.get(Locale::Fr);
                let nom_en = d.nom.get(Locale::En);
                let (s_fr, s_en) = match cap.qual {
                    Some(q) => (
                        format!("{} {:+} ({})", nom_fr, delta, q.nom(Locale::Fr)),
                        format!("{} {:+} ({})", nom_en, delta, q.nom(Locale::En)),
                    ),
                    None => (
                        format!("{} {:+}", nom_fr, delta),
                        format!("{} {:+}", nom_en, delta),
                    ),
                };
                effets.push(Texte {
                    fr: s_fr,
                    en: Some(s_en),
                });
            }
        } else {
            // → "Phalange" (capacité ajoutée par l'arme équipée)
            effets.push(Texte {
                fr: d.libelle(cap, Locale::Fr),
                en: Some(d.libelle(cap, Locale::En)),
            });
        }
    }

    if retire.is_empty() && ajoute.is_empty() && effets.is_empty() {
        return None;
    }
    Some(OptionEffets {
        retire,
        ajoute,
        effets,
    })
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
    let min_cout = |u: &Unite| -> u32 {
        calculs
            .get(&u.id)
            .and_then(|fmts| fmts.values().map(|c| c.points).min())
            .unwrap_or(u32::MAX)
    };
    let sommaires: BTreeMap<String, Vec<String>> = par_faction
        .into_iter()
        .map(|(f, mut liste)| {
            liste.sort_by(|a, b| (min_cout(a), &a.nom.fr).cmp(&(min_cout(b), &b.nom.fr)));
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

                let mut couts = BTreeMap::new();
                for (fmt, calc) in c {
                    if let Some(co) = calc.couts_options.get(id_opt) {
                        couts.insert(*fmt, *co);
                    }
                }

                // Prend le premier format disponible pour le calcul des effets
                // (les effets d'équipement ne dépendent pas du format sauf le delta Defense)
                let first_format = *u.formats.keys().next().expect("formats non vide");
                let effets_equipement =
                    calculer_effets_equipement(u, first_format, def, catalogue, libelles);

                OptionBundle {
                    id: id_opt.clone(),
                    nom: def.nom.clone(),
                    libelle,
                    couts,
                    effets_equipement,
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
                defense: if u.r#type == TypeUnite::Individuel {
                    None
                } else {
                    Some(u.defense)
                },
                equipement: u.equipement.clone(),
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
        schema_version: 2,
        generated_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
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
        equipement: catalogue.equipement.clone(),
    };

    if let Some(d) = Path::new(chemin).parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(chemin, serde_json::to_string_pretty(&bundle)?)?;
    Ok(())
}
