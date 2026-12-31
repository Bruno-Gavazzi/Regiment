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
    Equipement {
        unite: String,
        cause: ErreurEquipement,
    },
    ForcedGroupeConflit {
        unite: String,
        groupe: String,
        option_a: String,
        option_b: String,
    },
    ForcedExclusion {
        unite: String,
        option_a: String,
        option_b: String,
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
            Self::Equipement { unite, cause } => write!(f, "{unite} : {cause}"),
            Self::ForcedGroupeConflit { unite, groupe, option_a, option_b } => write!(
                f,
                "{unite} : options forcées « {option_a} » et « {option_b} » dans le même groupe « {groupe} »"
            ),
            Self::ForcedExclusion { unite, option_a, option_b } => write!(
                f,
                "{unite} : option forcée « {option_a} » exclut « {option_b} »"
            ),
        }
    }
}

impl std::error::Error for ErreurFusion {}

pub fn fusionner(
    p: UnitePartiel,
    archetypes: &BTreeMap<String, Archetype>,
    factions: &BTreeMap<String, Faction>,
    catalogue: &Catalogue,
    defaults: &DefaultsStats,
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

    // Vérifs override/écart (defense : retiré, vient de l'équipement)
    for (champ, o, e) in [
        (
            "mouvement",
            p.mouvement.is_some(),
            p.ecarts.mouvement.is_some(),
        ),
        ("tir", p.tir.is_some(), p.ecarts.tir.is_some()),
        ("combat", p.combat.is_some(), p.ecarts.combat.is_some()),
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

    // === ÉQUIPEMENT : merge archétype < fiche, puis calcul de la défense ===
    let mut eq = merge_equipement(&archetype.equipement, &p.equipement);

    // Retraits explicites (fiche): même sémantique que retire_equipement des options
    for slot in &p.retire_equipement {
        match slot {
            SlotEquipement::Armure => eq.armure = None,
            SlotEquipement::Bouclier => eq.bouclier = None,
            SlotEquipement::ArmeMelee => eq.arme_melee = None,
            SlotEquipement::ArmeTir => eq.arme_tir = None,
        }
    }

    let mut profil = Profil {
        mouvement,
        tir: p.tir.or(archetype.tir),
        combat: p.combat.or(archetype.combat),
        defense: None,
        attaques: None,
        moral: None,
        capacites: archetype.capacites.clone(),
    };
    let mut formats: BTreeMap<FormatId, FormatStats> = if p.formats.is_empty() {
        archetype.formats.clone()
    } else {
        p.formats
            .keys()
            .map(|fmt| {
                let stats = archetype.formats.get(fmt).cloned().unwrap_or_default();
                (*fmt, stats)
            })
            .collect()
    };

    // Override des stats de format par la fiche
    for (fmt, stats) in &p.formats {
        let entry = formats.entry(*fmt).or_default();

        // Bonus d'abord (l'absolu prend precedence plus bas)
        if stats.attaques_bonus.is_some() && stats.attaques.is_none() {
            entry.attaques_bonus = stats.attaques_bonus;
            entry.attaques = None; // le bonus remplace l'absolu de l'archétype
        }
        if stats.moral_bonus.is_some() && stats.moral.is_none() {
            entry.moral_bonus = stats.moral_bonus;
            entry.moral = None;
        }

        // Absolu (prioritaire sur bonus)
        if stats.attaques.is_some() {
            entry.attaques = stats.attaques;
            entry.attaques_bonus = None;
        }
        if stats.moral.is_some() {
            entry.moral = stats.moral;
            entry.moral_bonus = None;
        }
    }

    // Défauts type × format + application des bonus
    if let Some(par_type) = defaults.get(&type_final) {
        for (fmt, stats) in formats.iter_mut() {
            if let Some(d) = par_type.get(fmt) {
                if stats.attaques.is_none() {
                    if let Some(d_att) = d.attaques {
                        let bonus = stats.attaques_bonus.unwrap_or(0);
                        let v = d_att as i32 + bonus;
                        if v < 0 {
                            return Err(ErreurFusion::EcartHorsBornes {
                                unite: id.clone(),
                                champ: "attaques",
                                delta: bonus,
                            });
                        }
                        stats.attaques = Some(v as u32);
                    } else if stats.attaques_bonus.is_some() {
                        return Err(ErreurFusion::EcartHorsBornes {
                            unite: id.clone(),
                            champ: "attaques_bonus",
                            delta: stats.attaques_bonus.unwrap(),
                        });
                    }
                }
                if stats.moral.is_none() {
                    if let Some(d_mrl) = d.moral {
                        let bonus = stats.moral_bonus.unwrap_or(0);
                        let v = d_mrl as i32 + bonus;
                        if v < 0 {
                            return Err(ErreurFusion::EcartHorsBornes {
                                unite: id.clone(),
                                champ: "moral",
                                delta: bonus,
                            });
                        }
                        stats.moral = Some(v as u32);
                    } else if stats.moral_bonus.is_some() {
                        return Err(ErreurFusion::EcartHorsBornes {
                            unite: id.clone(),
                            champ: "moral_bonus",
                            delta: stats.moral_bonus.unwrap(),
                        });
                    }
                }
            }
        }
    }

    // Bonus résolus → on les efface (Unite.formats n'a que des absolus)
    for stats in formats.values_mut() {
        stats.attaques_bonus = None;
        stats.moral_bonus = None;
    }

    // ÉTAPE 1 : Faction
    if let Some(f) = faction {
        for cap in &f.capacites_faction {
            fusionner_capacite(&mut profil, cap);
        }
        // Patch de faction (stats + capacités + bonus par format)
        if f.patch != Patch::default() {
            profil = profil
                .appliquer(&f.patch)
                .map_err(|e| ErreurFusion::Equipement {
                    unite: id.clone(),
                    cause: ErreurEquipement::PatchHorsBornes {
                        cause: e.to_string(),
                    },
                })?;
            appliquer_bonus_formats(&mut formats, &f.patch, &id)?;
        }
    }

    // ÉTAPE 2 : Options forcées (profile patch + equipment patch + retire)
    verifier_conflits_forced(&p.options_forcees, catalogue, &id)?;
    for opt_id in &p.options_forcees {
        let def = catalogue
            .options
            .get(opt_id)
            .ok_or_else(|| ErreurFusion::OptionInconnue {
                unite: id.clone(),
                option: opt_id.clone(),
            })?;
        // Equipment
        eq = merge_equipement(&eq, &def.patch_equipement);
        for slot in &def.retire_equipement {
            match slot {
                SlotEquipement::Armure => eq.armure = None,
                SlotEquipement::Bouclier => eq.bouclier = None,
                SlotEquipement::ArmeMelee => eq.arme_melee = None,
                SlotEquipement::ArmeTir => eq.arme_tir = None,
            }
        }
        // Profile
        profil = profil
            .appliquer(&def.patch)
            .map_err(|e| ErreurFusion::Equipement {
                unite: id.clone(),
                cause: ErreurEquipement::PatchHorsBornes {
                    cause: e.to_string(),
                },
            })?;
        appliquer_bonus_formats(&mut formats, &def.patch, &id)?;
    }

    // ÉTAPE 3 : Écarts
    let patch_ecarts = p.ecarts.to_patch();
    profil = profil
        .appliquer(&patch_ecarts)
        .map_err(|e| ErreurFusion::Equipement {
            unite: id.clone(),
            cause: ErreurEquipement::PatchHorsBornes {
                cause: e.to_string(),
            },
        })?;
    appliquer_bonus_formats(&mut formats, &patch_ecarts, &id)?;

    // ÉTAPE 4 : Capacités directes (écrasent l'héritée)
    if !standalone {
        for cap in &p.capacites {
            profil
                .capacites
                .retain(|c| !(c.id == cap.id && c.qual == cap.qual));
            profil.capacites.push(cap.clone());
        }
    }

    // === Snapshot pré-armes pour avec_equipement ===
    let capacites_sans_armes = profil.capacites.clone();

    // === Defense + mains + armes ===
    let defense =
        calculer_defense(&eq, &catalogue.equipement).map_err(|c| ErreurFusion::Equipement {
            unite: id.clone(),
            cause: c,
        })?;
    verifier_mains(&eq, &catalogue.equipement).map_err(|c| ErreurFusion::Equipement {
        unite: id.clone(),
        cause: c,
    })?;
    profil.defense = Some(defense);
    appliquer_armes(&eq, &catalogue.equipement, &mut profil).map_err(|c| {
        ErreurFusion::Equipement {
            unite: id.clone(),
            cause: c,
        }
    })?;
    // Re-applique les écarts de retrait (les patches d'armes peuvent ré-ajouter
    // des caps retirées, ex. rechargement ajouté par l'arme "lourd")
    for retiree in &p.ecarts.capacites_retirees {
        profil
            .capacites
            .retain(|c| !(c.id == retiree.id && c.qual == retiree.qual));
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
        defense,
        equipement: eq,
        capacites: profil.capacites,
        capacites_sans_armes, // AJOUT
        options: p.options.clone(),
        formats,
    })
}

fn verifier_conflits_forced(
    forced: &[String],
    catalogue: &Catalogue,
    unite_id: &str,
) -> Result<(), ErreurFusion> {
    for (i, o1) in forced.iter().enumerate() {
        let def1 = catalogue
            .options
            .get(o1)
            .ok_or_else(|| ErreurFusion::OptionInconnue {
                unite: unite_id.to_string(),
                option: o1.clone(),
            })?;
        if let Some(g1) = &def1.groupe {
            for o2 in &forced[i + 1..] {
                let def2 =
                    catalogue
                        .options
                        .get(o2)
                        .ok_or_else(|| ErreurFusion::OptionInconnue {
                            unite: unite_id.to_string(),
                            option: o2.clone(),
                        })?;
                if def2.groupe.as_ref() == Some(g1) {
                    return Err(ErreurFusion::ForcedGroupeConflit {
                        unite: unite_id.to_string(),
                        groupe: g1.clone(),
                        option_a: o1.clone(),
                        option_b: o2.clone(),
                    });
                }
            }
        }
        for exclu in &def1.exclut {
            if forced.contains(exclu) {
                return Err(ErreurFusion::ForcedExclusion {
                    unite: unite_id.to_string(),
                    option_a: o1.clone(),
                    option_b: exclu.clone(),
                });
            }
        }
    }
    Ok(())
}

fn appliquer_bonus_formats(
    formats: &mut BTreeMap<FormatId, FormatStats>,
    patch: &Patch,
    unite: &str,
) -> Result<(), ErreurFusion> {
    // Bonus "tous" — appliqué à tous les formats qui ont déjà la stat
    if let Some(b) = patch.attaques_bonus_tous {
        for stats in formats.values_mut() {
            if let Some(base) = stats.attaques {
                let v = base as i64 + b as i64;
                if v < 0 {
                    return Err(ErreurFusion::EcartHorsBornes {
                        unite: unite.to_string(),
                        champ: "attaques",
                        delta: b,
                    });
                }
                stats.attaques = Some(v as u32);
            }
        }
    }
    if let Some(b) = patch.moral_bonus_tous {
        for stats in formats.values_mut() {
            if let Some(base) = stats.moral {
                let v = base as i64 + b as i64;
                if v < 0 {
                    return Err(ErreurFusion::EcartHorsBornes {
                        unite: unite.to_string(),
                        champ: "moral",
                        delta: b,
                    });
                }
                stats.moral = Some(v as u32);
            }
        }
    }

    // Bonus par format (spécifique, écrase "tous" pour ce format)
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
    fn txt(s: &str) -> Texte {
        Texte {
            fr: s.to_string(),
            en: None,
        }
    }
    fn def_armure(d: u32) -> DefArmure {
        DefArmure {
            nom: txt("Armure"),
            defense: d,
        }
    }
    fn def_bouclier(d: u32) -> DefBouclier {
        DefBouclier {
            nom: txt("Bouclier"),
            defense: d,
        }
    }
    fn def_arme_melee(mains: u32) -> DefArmeMelee {
        DefArmeMelee {
            nom: txt("Arme"),
            mains,
            patch: Patch::default(),
        }
    }
    fn def_arme_tir(mains: u32, portee: u32) -> DefArmeTir {
        DefArmeTir {
            nom: txt("Arme"),
            mains,
            portee: Some(portee),
            patch: Patch::default(),
        }
    }

    fn arch_base() -> Archetype {
        Archetype {
            r#type: Some(TypeUnite::Infanterie),
            mouvement: Some(5),
            combat: Some(4),
            formats: {
                let mut m = BTreeMap::new();
                m.insert(
                    FormatId::Troupe,
                    FormatStats {
                        attaques: Some(10),
                        moral: Some(6),
                        ..Default::default()
                    },
                );
                m.insert(
                    FormatId::Regiment,
                    FormatStats {
                        attaques: Some(20),
                        moral: Some(10),
                        ..Default::default()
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
            patch: Patch::default(),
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
        let mut c = Catalogue::default();
        c.equipement
            .armure
            .insert("base".to_string(), def_armure(2));
        c.equipement
            .arme_melee
            .insert("arme_de_base".to_string(), def_arme_melee(1));
        c
    }

    fn catalogue_avec_lances() -> Catalogue {
        let mut c = catalogue_vide();
        c.options.insert(
            "lances".to_string(),
            DefOption {
                nom: Texte {
                    fr: "Lances".to_string(),
                    en: None,
                },
                patch: Patch {
                    capacites_ajoutees: vec![CapaciteRef {
                        id: CapaciteId::Phalange,
                        val: None,
                        qual: None,
                    }],
                    ..Default::default()
                },
                patch_equipement: Equipement::default(),
                retire_equipement: vec![],
                groupe: None,
                exclut: vec![],
            },
        );
        c
    }

    fn defaults_vide() -> DefaultsStats {
        BTreeMap::new()
    }

    #[test]
    fn fusion_simple() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let u = fusionner(fiche("u1"), &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u.id, "u1");
        assert_eq!(u.mouvement, 5);
        assert_eq!(u.defense, 2);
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
        let u = fusionner(fiche("u1"), &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::Inspiration));
    }

    #[test]
    fn fusion_ecart_et_override_conflit() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.combat = Some(5);
        p.ecarts.combat = Some(1);
        let err = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap_err();
        assert!(matches!(err, ErreurFusion::EcartEtOverride { .. }));
    }

    #[test]
    fn fusion_options_preservees() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.options = vec!["lances".to_string(), "arme_deux_mains".to_string()];
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u.options, vec!["lances", "arme_deux_mains"]);
    }

    #[test]
    fn fusion_ecart_applique() {
        let (arch, fac) = maps();
        let cat = catalogue_vide();
        let mut p = fiche("u1");
        p.ecarts.combat = Some(-1);
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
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
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::CoupPrecis));
    }

    #[test]
    fn fusion_option_forcee() {
        let (arch, fac) = maps();
        let cat = catalogue_avec_lances();
        let mut p = fiche("u1");
        p.options_forcees = vec!["lances".to_string()];
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u.defense, 2);
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::Phalange));
    }

    #[test]
    fn fusion_option_forcee_inconnue() {
        let (arch, fac) = maps();
        let cat = catalogue_vide(); // pas de lances dans le catalogue
        let mut p = fiche("u1");
        p.options_forcees = vec!["lances".to_string()];
        let err = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap_err();
        assert!(matches!(err, ErreurFusion::OptionInconnue { .. }));
    }

    #[test]
    fn fusion_remplit_defaults_et_fiche_override() {
        // Archétype avec Troupe vide, fiche qui override attaques
        let mut arch = BTreeMap::new();
        arch.insert(
            "inf_vide".to_string(),
            Archetype {
                r#type: Some(TypeUnite::Infanterie),
                mouvement: Some(5),
                combat: Some(4),
                formats: {
                    let mut m = BTreeMap::new();
                    m.insert(FormatId::Troupe, FormatStats::default());
                    m.insert(FormatId::Regiment, FormatStats::default());
                    m
                },
                capacites: vec![],
                ..Default::default()
            },
        );
        let mut fac = BTreeMap::new();
        fac.insert("f1".to_string(), faction_vide());

        let mut defaults = BTreeMap::new();
        defaults.insert(TypeUnite::Infanterie, {
            let mut m = BTreeMap::new();
            m.insert(
                FormatId::Troupe,
                FormatStats {
                    attaques: Some(12),
                    moral: Some(6),
                    ..Default::default()
                },
            );
            m.insert(
                FormatId::Regiment,
                FormatStats {
                    attaques: Some(20),
                    moral: Some(10),
                    ..Default::default()
                },
            );
            m
        });

        let p = UnitePartiel {
            id: Some("u1".to_string()),
            faction: Some("f1".to_string()),
            archetype: Some("inf_vide".to_string()),
            nom: Some(Texte {
                fr: "u1".to_string(),
                en: None,
            }),
            formats: {
                let mut m = BTreeMap::new();
                m.insert(
                    FormatId::Troupe,
                    FormatStats {
                        attaques: Some(15),
                        moral: None,
                        ..Default::default()
                    },
                );
                m
            },
            ..Default::default()
        };
        let u = fusionner(p, &arch, &fac, &catalogue_vide(), &defaults).unwrap();

        // Fiche override attaques, defaults fill moral
        let t = u.formats.get(&FormatId::Troupe).unwrap();
        assert_eq!(t.attaques, Some(15));
        assert_eq!(t.moral, Some(6));

        // Régiment : rien dans la fiche, tout du default
        let r = u.formats.get(&FormatId::Regiment).unwrap();
        assert_eq!(r.attaques, Some(20));
        assert_eq!(r.moral, Some(10));
    }
    #[test]
    fn fusion_defense_depuis_armure() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .armure
            .insert("lourde".to_string(), def_armure(3));
        cat.equipement
            .bouclier
            .insert("bouclier".to_string(), def_bouclier(1));

        // Armure lourde seule → 3
        let mut p = fiche("u1");
        p.equipement.armure = Some("lourde".to_string());
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u.defense, 3);

        // Armure lourde + bouclier → 4
        let mut p2 = fiche("u2");
        p2.equipement.armure = Some("lourde".to_string());
        p2.equipement.bouclier = Some("bouclier".to_string());
        let u2 = fusionner(p2, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u2.defense, 4);

        // Armure lourde + bouclier + bonus 1 → 5
        let mut p3 = fiche("u3");
        p3.equipement.armure = Some("lourde".to_string());
        p3.equipement.bouclier = Some("bouclier".to_string());
        p3.equipement.bonus_defense = Some(1);
        let u3 = fusionner(p3, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u3.defense, 5);

        // Armure lourde + bouclier + bonus 3 → 7 → erreur
        let mut p4 = fiche("u4");
        p4.equipement.armure = Some("lourde".to_string());
        p4.equipement.bouclier = Some("bouclier".to_string());
        p4.equipement.bonus_defense = Some(3);
        let err = fusionner(p4, &arch, &fac, &cat, &defaults_vide()).unwrap_err();
        assert!(matches!(
            err,
            ErreurFusion::Equipement {
                cause: ErreurEquipement::DefenseHorsBornes { valeur: 7 },
                ..
            }
        ));
    }

    #[test]
    fn fusion_mains_deux_mains_plus_bouclier() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .arme_melee
            .insert("tranchant_deux_mains".to_string(), def_arme_melee(2));
        cat.equipement
            .bouclier
            .insert("bouclier".to_string(), def_bouclier(1));

        let mut p = fiche("u1");
        p.equipement.arme_melee = Some("tranchant_deux_mains".to_string());
        p.equipement.bouclier = Some("bouclier".to_string());
        let err = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap_err();
        assert!(matches!(
            err,
            ErreurFusion::Equipement {
                cause: ErreurEquipement::MainsDepassees {
                    budget: "mêlée",
                    utilisees: 3
                },
                ..
            }
        ));
    }

    #[test]
    fn fusion_portee_arme_tir() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .arme_tir
            .insert("arc".to_string(), def_arme_tir(2, 18));

        let mut p = fiche("u1");
        p.equipement.arme_tir = Some("arc".to_string());
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();

        let portee = u
            .capacites
            .iter()
            .find(|c| c.id == CapaciteId::Portee)
            .expect("Portee manquante");
        assert_eq!(portee.val, Some(18));
    }

    #[test]
    fn fusion_arme_tir_patch_applique() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement.arme_tir.insert(
            "lourd".to_string(),
            DefArmeTir {
                nom: Texte {
                    fr: "Lourd".into(),
                    en: None,
                },
                mains: 2,
                portee: Some(12),
                patch: Patch {
                    capacites_ajoutees: vec![
                        CapaciteRef {
                            id: CapaciteId::Puissant,
                            val: Some(1),
                            qual: Some(Qualification::Tir),
                        },
                        CapaciteRef {
                            id: CapaciteId::Rechargement,
                            val: None,
                            qual: None,
                        },
                    ],
                    ..Default::default()
                },
            },
        );

        let mut p = fiche("u1");
        p.equipement.arme_tir = Some("lourd".to_string());
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();

        assert!(u
            .capacites
            .iter()
            .any(|c| c.id == CapaciteId::Puissant && c.qual == Some(Qualification::Tir)));
        assert!(u.capacites.iter().any(|c| c.id == CapaciteId::Rechargement));
    }
    #[test]
    fn fusion_mains_arme_de_base_plus_bouclier() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .bouclier
            .insert("bouclier".to_string(), def_bouclier(1));

        // Implicite + bouclier
        let mut p = fiche("u1");
        p.equipement.bouclier = Some("bouclier".to_string());
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert_eq!(u.defense, 3); // base 2 + bouclier 1

        // Explicite + bouclier
        let mut p2 = fiche("u2");
        p2.equipement.arme_melee = Some("arme_de_base".to_string());
        p2.equipement.bouclier = Some("bouclier".to_string());
        let _ = fusionner(p2, &arch, &fac, &cat, &defaults_vide()).unwrap();
    }

    #[test]
    fn fusion_mains_tir_deux_mains_plus_bouclier() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .arme_tir
            .insert("arc_lourd".to_string(), def_arme_tir(2, 12));
        cat.equipement
            .bouclier
            .insert("bouclier".to_string(), def_bouclier(1));

        let mut p = fiche("u1");
        p.equipement.arme_tir = Some("arc_lourd".to_string());
        p.equipement.bouclier = Some("bouclier".to_string());
        let err = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap_err();
        assert!(matches!(
            err,
            ErreurFusion::Equipement {
                cause: ErreurEquipement::MainsDepassees {
                    budget: "tir",
                    utilisees: 3
                },
                ..
            }
        ));
    }
    #[test]
    fn fusion_mains_deux_mains_melee_et_tir_ok() {
        let (arch, fac) = maps();
        let mut cat = catalogue_vide();
        cat.equipement
            .arme_melee
            .insert("tranchant_deux_mains".to_string(), def_arme_melee(2));
        cat.equipement
            .arme_tir
            .insert("arc_lourd".to_string(), def_arme_tir(2, 12));

        let mut p = fiche("u1");
        p.equipement.arme_melee = Some("tranchant_deux_mains".to_string());
        p.equipement.arme_tir = Some("arc_lourd".to_string());
        let u = fusionner(p, &arch, &fac, &cat, &defaults_vide()).unwrap();
        assert!(u
            .capacites
            .iter()
            .any(|c| c.id == CapaciteId::Portee && c.val == Some(12)));
    }
}
