//! Fusion archétypes : héritage < écart < override.
//! Ordre canonique : Archétype → Faction → Équipement → Écarts.
//! Une unité avec `equipements_disponibles` produit N variantes dans le bundle.

use std::collections::BTreeMap;

use regiment_model::*;

#[derive(Debug)]
pub enum ErreurFusion {
    IdManquant,
    ArchetypeInconnu {
        unite: String,
        archetype: String,
    },
    EcartSansArchetype {
        unite: String,
    },
    TypeDifferent {
        unite: String,
        fiche: TypeUnite,
        archetype: TypeUnite,
    },
    EcartEtOverride {
        unite: String,
        champ: &'static str,
    },
    EcartHorsBornes {
        unite: String,
        champ: &'static str,
        delta: i32,
    },
    ChampRequis {
        unite: String,
        champ: &'static str,
    },
    EquipementInconnu {
        unite: String,
        equipement: String,
    },
    EquipementForceEtDisponibles {
        unite: String,
    },
    PatchHorsBornes {
        unite: String,
        cause: String,
    },
}

impl std::fmt::Display for ErreurFusion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IdManquant => write!(f, "fiche sans `id`"),
            Self::ArchetypeInconnu { unite, archetype } => {
                write!(f, "{unite} : archétype inconnu « {archetype} »")
            }
            Self::EcartSansArchetype { unite } => {
                write!(f, "{unite} : [ecarts] sans archétype")
            }
            Self::TypeDifferent {
                unite,
                fiche,
                archetype,
            } => write!(
                f,
                "{unite} : type {fiche:?} ≠ type {archetype:?} de l'archétype"
            ),
            Self::EcartEtOverride { unite, champ } => {
                write!(f, "{unite} : {champ} à la fois surchargé ET en écart")
            }
            Self::EcartHorsBornes {
                unite,
                champ,
                delta,
            } => {
                write!(f, "{unite} : écart {delta:+} sur {champ} hors bornes")
            }
            Self::ChampRequis { unite, champ } => {
                write!(f, "{unite} : champ requis « {champ} » manquant")
            }
            Self::EquipementInconnu { unite, equipement } => write!(
                f,
                "{unite} : équipement « {equipement} » inconnu dans l'archétype"
            ),
            Self::EquipementForceEtDisponibles { unite } => write!(
                f,
                "{unite} : `equipement` et `equipements_disponibles` sont exclusifs"
            ),
            Self::PatchHorsBornes { unite, cause } => {
                write!(f, "{unite} : patch hors bornes ({cause})")
            }
        }
    }
}

impl std::error::Error for ErreurFusion {}

/// Fusionne une fiche d'unité avec son archétype, sa faction et son équipement.
/// Retourne un `Vec<Unite>` car `equipements_disponibles` produit N variantes.
pub fn fusionner(
    p: UnitePartiel,
    archetypes: &BTreeMap<String, Archetype>,
    factions: &BTreeMap<String, Faction>,
) -> Result<Vec<Unite>, ErreurFusion> {
    let id = p.id.clone().ok_or(ErreurFusion::IdManquant)?;

    let archetype_vide = Archetype::default();
    let archetype = match &p.archetype {
        Some(a) => archetypes.get(a).ok_or(ErreurFusion::ArchetypeInconnu {
            unite: id.clone(),
            archetype: a.clone(),
        })?,
        None => {
            if !ecarts_vides(&p.ecarts) {
                return Err(ErreurFusion::EcartSansArchetype { unite: id });
            }
            &archetype_vide
        }
    };

    let faction_id = p.faction.clone().ok_or_else(|| ErreurFusion::ChampRequis {
        unite: id.clone(),
        champ: "faction",
    })?;
    let faction = factions.get(&faction_id);

    if p.equipement.is_some() && p.equipements_disponibles.is_some() {
        return Err(ErreurFusion::EquipementForceEtDisponibles { unite: id });
    }

    // Déterminer les équipements à appliquer
    let equipements_a_appliquer: Vec<Option<String>> =
        if let Some(dispo) = &p.equipements_disponibles {
            dispo.iter().map(|e| Some(e.clone())).collect()
        } else if let Some(forced) = &p.equipement {
            vec![Some(forced.clone())]
        } else {
            vec![archetype.equipement_defaut.clone()]
        };

    let multi = equipements_a_appliquer.len() > 1;
    let mut resultats = Vec::with_capacity(equipements_a_appliquer.len());
    for equip_opt in &equipements_a_appliquer {
        let unite = construire_unite(
            &p,
            &id,
            &faction_id,
            archetype,
            faction,
            equip_opt.as_deref(),
            multi,
        )?;
        resultats.push(unite);
    }
    Ok(resultats)
}

fn construire_unite(
    p: &UnitePartiel,
    id: &str,
    faction_id: &str,
    archetype: &Archetype,
    faction: Option<&Faction>,
    equipement: Option<&str>,
    multi: bool,
) -> Result<Unite, ErreurFusion> {
    let id_final = if multi {
        let suffixe = equipement.unwrap_or("defaut");
        format!("{}_{}", id, suffixe)
    } else {
        id.to_string()
    };

    // Type
    if let (Some(tf), Some(ta)) = (p.r#type, archetype.r#type) {
        if tf != ta {
            return Err(ErreurFusion::TypeDifferent {
                unite: id_final.clone(),
                fiche: tf,
                archetype: ta,
            });
        }
    }
    let type_final = p
        .r#type
        .or(archetype.r#type)
        .ok_or_else(|| ErreurFusion::ChampRequis {
            unite: id_final.clone(),
            champ: "type",
        })?;

    // Vérifs d'override/écart
    for (champ, o, e) in [
        (
            "mouvement",
            p.mouvement.is_some(),
            p.ecarts.mouvement.is_some(),
        ),
        ("tir", p.tir.is_some(), p.ecarts.tir.is_some()),
        ("combat", p.combat.is_some(), p.ecarts.combat.is_some()),
        ("defense", p.defense.is_some(), p.ecarts.defense.is_some()),
    ] {
        if o && e {
            return Err(ErreurFusion::EcartEtOverride {
                unite: id_final.clone(),
                champ,
            });
        }
    }

    // Statline de base
    let mouvement =
        p.mouvement
            .or(archetype.mouvement)
            .ok_or_else(|| ErreurFusion::ChampRequis {
                unite: id_final.clone(),
                champ: "mouvement",
            })?;

    let mut profil = Profil {
        mouvement,
        tir: p.tir.or(archetype.tir),
        combat: p.combat.or(archetype.combat),
        defense: p.defense.or(archetype.defense),
        attaques: None,
        moral: None,
        capacites: archetype.capacites.clone(),
    };
    let mut formats = archetype.formats.clone();

    // ETAPE 1 : Faction
    if let Some(f) = faction {
        for cap in &f.capacites_faction {
            if let Some(existing) = profil
                .capacites
                .iter_mut()
                .find(|c| c.id == cap.id && c.qual == cap.qual)
            {
                *existing = existing.fusionner(cap);
            } else {
                profil.capacites.push(cap.clone());
            }
        }
    }

    // ETAPE 2 : Équipement
    if let Some(equip_id) = equipement {
        let equip =
            archetype
                .equipements
                .get(equip_id)
                .ok_or_else(|| ErreurFusion::EquipementInconnu {
                    unite: id_final.clone(),
                    equipement: equip_id.to_string(),
                })?;
        profil = profil
            .appliquer(&equip.patch)
            .map_err(|e| ErreurFusion::PatchHorsBornes {
                unite: id_final.clone(),
                cause: e.to_string(),
            })?;
        appliquer_bonus_formats(&mut formats, &equip.patch, &id_final)?;
    }

    // ETAPE 3 : Écarts
    let patch_ecarts = p.ecarts.to_patch();
    profil = profil
        .appliquer(&patch_ecarts)
        .map_err(|e| ErreurFusion::PatchHorsBornes {
            unite: id_final.clone(),
            cause: e.to_string(),
        })?;
    appliquer_bonus_formats(&mut formats, &patch_ecarts, &id_final)?;

    // ETAPE 4 : Capacités directes de la fiche (`capacites = [...]` à la racine)
    for cap in &p.capacites {
        if let Some(existing) = profil
            .capacites
            .iter_mut()
            .find(|c| c.id == cap.id && c.qual == cap.qual)
        {
            *existing = existing.fusionner(cap);
        } else {
            profil.capacites.push(cap.clone());
        }
    }

    let nom = p.nom.clone().ok_or_else(|| ErreurFusion::ChampRequis {
        unite: id_final.clone(),
        champ: "nom",
    })?;

    Ok(Unite {
        id: id_final,
        faction: faction_id.to_string(),
        r#type: type_final,
        nom,
        lore: p.lore.clone(),
        mouvement: profil.mouvement,
        tir: profil.tir,
        combat: profil.combat,
        defense: profil.defense,
        capacites: profil.capacites,
        options: p.options.clone(),
        formats,
    })
}

fn appliquer_bonus_formats(
    formats: &mut BTreeMap<FormatId, FormatStats>,
    patch: &Patch,
    unite: &str,
) -> Result<(), ErreurFusion> {
    for (format, bonus) in &patch.attaques_bonus {
        if let Some(stats) = formats.get_mut(format) {
            let base = stats.attaques.unwrap_or(0) as i64;
            let v = base + *bonus as i64;
            if v < 0 {
                return Err(ErreurFusion::EcartHorsBornes {
                    unite: unite.to_string(),
                    champ: "attaques",
                    delta: *bonus,
                });
            }
            stats.attaques = Some(v as u32);
        }
    }
    for (format, bonus) in &patch.moral_bonus {
        if let Some(stats) = formats.get_mut(format) {
            let base = stats.moral.unwrap_or(0) as i64;
            let v = base + *bonus as i64;
            if v < 0 {
                return Err(ErreurFusion::EcartHorsBornes {
                    unite: unite.to_string(),
                    champ: "moral",
                    delta: *bonus,
                });
            }
            stats.moral = Some(v as u32);
        }
    }
    Ok(())
}

fn ecarts_vides(e: &Ecarts) -> bool {
    e.mouvement.is_none()
        && e.tir.is_none()
        && e.combat.is_none()
        && e.defense.is_none()
        && e.formats.is_empty()
}
