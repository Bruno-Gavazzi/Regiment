//! Fusion archétypes : héritage < écart.
//! Ordre canonique : Archétype → Faction → Options forcées → Écarts → Capacités directes.
//! Les options (au choix) restent dans `Unite.options` (calculées par le list builder).

use std::collections::BTreeMap;

use regiment_model::*;

#[derive(Debug)]
pub enum ErreurFusion {
    IdManquant,
    ArchetypeInconnu {
        unite: String,
        archetype: String,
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
    OptionInconnue {
        unite: String,
        option: String,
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
            Self::OptionInconnue { unite, option } => {
                write!(
                    f,
                    "{unite} : option « {option} » inconnue dans le catalogue"
                )
            }
            Self::PatchHorsBornes { unite, cause } => {
                write!(f, "{unite} : patch hors bornes ({cause})")
            }
        }
    }
}

impl std::error::Error for ErreurFusion {}

pub fn fusionner(
    p: UnitePartiel,
    archetypes: &BTreeMap<String, Archetype>,
    factions: &BTreeMap<String, Faction>,
    catalogue: &Catalogue,
) -> Result<Unite, ErreurFusion> {
    let id = p.id.clone().ok_or(ErreurFusion::IdManquant)?;
    let standalone = p.archetype.is_none();
    let archetype_owned = if standalone {
        p.to_archetype()
    } else {
        Archetype::default()
    };
    let archetype = match &p.archetype {
        Some(a) => archetypes.get(a).ok_or(ErreurFusion::ArchetypeInconnu {
            unite: id.clone(),
            archetype: a.clone(),
        })?,
        None => &archetype_owned,
    };

    let faction_id = p.faction.clone().ok_or_else(|| ErreurFusion::ChampRequis {
        unite: id.clone(),
        champ: "faction",
    })?;
    let faction = factions.get(&faction_id);

    // Type
    if let (Some(tf), Some(ta)) = (p.r#type, archetype.r#type) {
        if tf != ta {
            return Err(ErreurFusion::TypeDifferent {
                unite: id.clone(),
                fiche: tf,
                archetype: ta,
            });
        }
    }
    let type_final = p
        .r#type
        .or(archetype.r#type)
        .ok_or_else(|| ErreurFusion::ChampRequis {
            unite: id.clone(),
            champ: "type",
        })?;

    // Vérifs override/écart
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
                unite: id.clone(),
                champ,
            });
        }
    }

    let mouvement =
        p.mouvement
            .or(archetype.mouvement)
            .ok_or_else(|| ErreurFusion::ChampRequis {
                unite: id.clone(),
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

    // ÉTAPE 1 : Faction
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

    // ÉTAPE 2 : Options forcées
    for opt_id in &p.options_forcees {
        let def = catalogue
            .options
            .get(opt_id)
            .ok_or_else(|| ErreurFusion::OptionInconnue {
                unite: id.clone(),
                option: opt_id.clone(),
            })?;
        profil = profil
            .appliquer(&def.patch)
            .map_err(|e| ErreurFusion::PatchHorsBornes {
                unite: id.clone(),
                cause: e.to_string(),
            })?;
        appliquer_bonus_formats(&mut formats, &def.patch, &id)?;
    }

    // ÉTAPE 3 : Écarts
    let patch_ecarts = p.ecarts.to_patch();
    profil = profil
        .appliquer(&patch_ecarts)
        .map_err(|e| ErreurFusion::PatchHorsBornes {
            unite: id.clone(),
            cause: e.to_string(),
        })?;
    appliquer_bonus_formats(&mut formats, &patch_ecarts, &id)?;

    // ÉTAPE 4 : Capacités directes (sauf en standalone)
    if !standalone {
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
    }

    let nom = p.nom.clone().ok_or_else(|| ErreurFusion::ChampRequis {
        unite: id.clone(),
        champ: "nom",
    })?;

    Ok(Unite {
        id,
        faction: faction_id,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn arch_base() -> Archetype {
        Archetype {
            r#type: Some(TypeUnite::Infanterie),
            mouvement: Some(5),
            combat: Some(4),
            defense: Some(3),
            formats: {
                let mut m = BTreeMap::new();
                m.insert(
                    FormatId::Troupe,
                    FormatStats {
                        attaques: Some(10),
                        moral: Some(6),
                    },
                );
                m.insert(
                    FormatId::Regiment,
                    FormatStats {
                        attaques: Some(20),
                        moral: Some(10),
                    },
                );
                m
            },
            capacites: vec![],
            ..Default::default()
        }
    }

    fn faction_vide() -> Faction {
        Faction {
            id: "f1".to_string(),
            nom: Texte {
                fr: "F1".to_string(),
                en: None,
            },
            lore: None,
            capacites_faction: vec![],
        }
    }

    fn maps() -> (BTreeMap<String, Archetype>, BTreeMap<String, Faction>) {
        let mut arch = BTreeMap::new();
        arch.insert("inf".to_string(), arch_base());
        let mut fac = BTreeMap::new();
        fac.insert("f1".to_string(), faction_vide());
        (arch, fac)
    }

    fn fiche(id: &str) -> UnitePartiel {
        UnitePartiel {
            id: Some(id.to_string()),
            faction: Some("f1".to_string()),
            archetype: Some("inf".to_string()),
            nom: Some(Texte {
                fr: id.to_string(),
                en: None,
            }),
            ..Default::default()
        }
    }

    fn catalogue_vide() -> Catalogue {
        Catalogue::default()
    }

    fn catalogue_avec_lances() -> Catalogue {
        let mut c = Catalogue::default();
        c.options.insert(
            "lances".to_string(),
            DefOption {
                nom: Texte {
                    fr: "Lances".to_string(),
                    en: None,
                },
                patch: Patch {
                    defense: Some(Modif::Delta(-1)),
                    capacites_ajoutees: vec![CapaciteRef {
                        id: CapaciteId::Phalange,
                        val: None,
                        qual: None,
                    }],
                    ..Default::default()
                },
                groupe: None,
                exclut: vec![],
            },
        );
        c
    }

    #[test]
    fn fusion_simple() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let u = fusionner(fiche("u1"), &arch, &fac, &cat).unwrap();
        assert_eq!(u.id, "u1");
        assert_eq!(u.mouvement, 5);
        assert_eq!(u.defense, Some(3));
        assert!(u.capacites.is_empty());
        assert!(u.options.is_empty());
    }

    #[test]
    fn fusion_capacite_faction() {
        let (arch, mut fac) = maps();
        fac.get_mut("f1").unwrap().capacites_faction = vec![CapaciteRef {
            id: CapaciteId::Inspiration,
            val: Some(6),
            qual: None,
        }];
        let cat = catalogue_vide();
        let u = fusionner(fiche("u1"), &arch, &fac, &cat).unwrap();
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::Inspiration));
    }

    #[test]
    fn fusion_ecart_et_override_conflit() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.combat = Some(5);
        p.ecarts.combat = Some(1);
        let err = fusionner(p, &arch, &fac, &cat).unwrap_err();
        assert!(matches!(err, ErreurFusion::EcartEtOverride { .. }));
    }

    #[test]
    fn fusion_options_preservees() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.options = vec!["lances".to_string(), "armes_deux_mains".to_string()];
        let u = fusionner(p, &arch, &fac, &cat).unwrap();
        assert_eq!(u.options, vec!["lances", "armes_deux_mains"]);
    }

    #[test]
    fn fusion_ecart_applique() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.ecarts.combat = Some(-1);
        let u = fusionner(p, &arch, &fac, &cat).unwrap();
        assert_eq!(u.combat, Some(3));
    }

    #[test]
    fn fusion_capacite_locale() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.capacites = vec![CapaciteRef {
            id: CapaciteId::CoupPrecis,
            val: None,
            qual: None,
        }];
        let u = fusionner(p, &arch, &fac, &cat).unwrap();
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::CoupPrecis));
    }

    #[test]
    fn fusion_option_forcee() {
        let (arch, fac) = maps();
        let cat = catalogue_avec_lances();
        let mut p = fiche("u1");
        p.options_forcees = vec!["lances".to_string()];
        let u = fusionner(p, &arch, &fac, &cat).unwrap();
        assert_eq!(u.defense, Some(2)); // -1 appliqué par le patch lances
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::Phalange));
    }

    #[test]
    fn fusion_option_forcee_inconnue() {
        let (arch, fac) = maps();
        let cat = catalogue_vide(); // pas de lances dans le catalogue
        let mut p = fiche("u1");
        p.options_forcees = vec!["lances".to_string()];
        let err = fusionner(p, &arch, &fac, &cat).unwrap_err();
        assert!(matches!(err, ErreurFusion::OptionInconnue { .. }));
    }
}
