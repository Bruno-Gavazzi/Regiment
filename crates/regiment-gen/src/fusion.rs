//! Fusion archétypes (§4.4) : héritage < écart < override.
//! Les lints vivent ICI (ils voient les structs partiels),
//! pas dans `valider` (qui ne voit que le résultat fusionné).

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
    EcartSansBase {
        unite: String,
        champ: &'static str,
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
    CapaciteDupliquee {
        unite: String,
        capacite: CapaciteId,
    },
    ChampRequis {
        unite: String,
        champ: &'static str,
    },
    EcartSurFormatNonListe {
        unite: String,
        format: FormatId,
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
            } => {
                write!(
                    f,
                    "{unite} : type {fiche:?} ≠ type {archetype:?} de l'archétype"
                )
            }
            Self::EcartSansBase { unite, champ } => {
                write!(f, "{unite} : écart sur {champ} sans valeur de base")
            }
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
            Self::CapaciteDupliquee { unite, capacite } => {
                write!(
                    f,
                    "{unite} : capacité {capacite:?} dupliquée dans la même liste"
                )
            }
            Self::ChampRequis { unite, champ } => {
                write!(f, "{unite} : champ requis « {champ} » manquant")
            }
            Self::EcartSurFormatNonListe { unite, format } => write!(
                f,
                "{unite} : écart sur le format {format:?} mais ce format n'est pas listé dans [formats]"
            ),
        }
    }
}

impl std::error::Error for ErreurFusion {}

/// Fusionne une fiche avec son archétype — ou la promeut
/// (archétype vide) si elle n'en a pas. Une seule fonction :
/// « sans archétype » = « fusionner avec rien ».
pub fn fusionner(
    p: UnitePartiel,
    archetypes: &BTreeMap<String, UnitePartiel>,
) -> Result<Unite, ErreurFusion> {
    let id = p.id.clone().ok_or(ErreurFusion::IdManquant)?;
    let vide = UnitePartiel::default();

    let base = match &p.archetype {
        Some(a) => archetypes.get(a).ok_or(ErreurFusion::ArchetypeInconnu {
            unite: id.clone(),
            archetype: a.clone(),
        })?,
        None => {
            if !ecarts_vides(&p.ecarts) {
                return Err(ErreurFusion::EcartSansArchetype { unite: id });
            }
            &vide
        }
    };

    // Le type ne s'hérite jamais SILENCIEUSEMENT en cas de conflit.
    if let (Some(tf), Some(ta)) = (p.r#type, base.r#type) {
        if tf != ta {
            return Err(ErreurFusion::TypeDifferent {
                unite: id,
                fiche: tf,
                archetype: ta,
            });
        }
    }

    let requis = |champ: &'static str| ErreurFusion::ChampRequis {
        unite: id.clone(),
        champ,
    };

    let r#type = p.r#type.or(base.r#type).ok_or_else(|| requis("type"))?;
    let faction = p
        .faction
        .clone()
        .or_else(|| base.faction.clone())
        .ok_or_else(|| requis("faction"))?;
    let nom = p
        .nom
        .clone()
        .or_else(|| base.nom.clone())
        .ok_or_else(|| requis("nom"))?;
    let lore = p.lore.clone().or_else(|| base.lore.clone());

    // Stats racine : fiche > archétype, puis écarts par-dessus.
    let mouvement = ecart(
        Some(
            p.mouvement
                .or(base.mouvement)
                .ok_or_else(|| requis("mouvement"))?,
        ),
        p.ecarts.mouvement,
        p.mouvement.is_some(),
        &id,
        "mouvement",
    )?
    .expect("Some vérifié");
    let tir = ecart(
        p.tir.or(base.tir),
        p.ecarts.tir,
        p.tir.is_some(),
        &id,
        "tir",
    )?;
    let combat = ecart(
        p.combat.or(base.combat),
        p.ecarts.combat,
        p.combat.is_some(),
        &id,
        "combat",
    )?;
    let defense = ecart(
        p.defense.or(base.defense),
        p.ecarts.defense,
        p.defense.is_some(),
        &id,
        "defense",
    )?;

    // Tout écart sur format doit viser un format explicitement listé dans la fiche.
    for fmt in p.ecarts.formats.keys() {
        if !p.formats.contains_key(fmt) {
            return Err(ErreurFusion::EcartSurFormatNonListe {
                unite: id.clone(),
                format: *fmt,
            });
        }
    }

    // Formats : la LISTE vient de la fiche (jamais héritée),
    // les stats s'héritent format par format, puis écarts.
    let mut formats = BTreeMap::new();
    for (fmt, fs) in &p.formats {
        let inh = base.formats.get(fmt);
        let attaques = ecart(
            fs.attaques.or(inh.and_then(|s| s.attaques)),
            p.ecarts.formats.get(fmt).and_then(|e| e.attaques),
            fs.attaques.is_some(),
            &id,
            "attaques",
        )?;
        let moral = ecart(
            fs.moral.or(inh.and_then(|s| s.moral)),
            p.ecarts.formats.get(fmt).and_then(|e| e.moral),
            fs.moral.is_some(),
            &id,
            "moral",
        )?;
        formats.insert(*fmt, FormatStats { attaques, moral });
    }

    // Capacités : concaténation ; même id+qual avec val => somme.
    // Doublon dans la MÊME liste de la fiche = erreur.
    for (i, c) in p.capacites.iter().enumerate() {
        if p.capacites[..i]
            .iter()
            .any(|v| v.id == c.id && v.qual == c.qual)
        {
            return Err(ErreurFusion::CapaciteDupliquee {
                unite: id,
                capacite: c.id,
            });
        }
    }
    let mut capacites = base.capacites.clone();
    for c in &p.capacites {
        if let Some(ex) = capacites
            .iter_mut()
            .find(|e| e.id == c.id && e.qual == c.qual)
        {
            if let (Some(a), Some(b)) = (ex.val, c.val) {
                ex.val = Some(a + b);
            }
        } else {
            capacites.push(c.clone());
        }
    }

    Ok(Unite {
        id,
        faction,
        r#type,
        nom,
        lore,
        mouvement,
        tir,
        combat,
        defense,
        capacites,
        options: p.options.clone(),
        formats,
    })
}

/// Applique un delta signé : écart sur champ surchargé = erreur ;
/// écart sans valeur de base = erreur ; résultat négatif = hors bornes.
fn ecart(
    base: Option<u32>,
    delta: Option<i32>,
    surcharge: bool,
    unite: &str,
    champ: &'static str,
) -> Result<Option<u32>, ErreurFusion> {
    let Some(d) = delta else { return Ok(base) };
    if surcharge {
        return Err(ErreurFusion::EcartEtOverride {
            unite: unite.into(),
            champ,
        });
    }
    let Some(b) = base else {
        return Err(ErreurFusion::EcartSansBase {
            unite: unite.into(),
            champ,
        });
    };
    let v = b as i64 + d as i64;
    if v < 0 {
        return Err(ErreurFusion::EcartHorsBornes {
            unite: unite.into(),
            champ,
            delta: d,
        });
    }
    Ok(Some(v as u32))
}

fn ecarts_vides(e: &Ecarts) -> bool {
    e.mouvement.is_none()
        && e.tir.is_none()
        && e.combat.is_none()
        && e.defense.is_none()
        && e.formats.is_empty()
}
