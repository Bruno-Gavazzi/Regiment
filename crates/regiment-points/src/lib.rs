//! regiment-points : la formule de coûts. Pure : aucune I/O, aucun format de fichier.
use regiment_model::*;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub formule_version: u32,
    pub taxe_troupe: f64,
    pub poids_meta_defense: [f64; 6],
    pub occurrences_medians: [f64; 7],
    pub etalon: Etalon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Etalon {
    pub mouvement: u32,
    pub combat: u32,
    pub defense: u32,
    pub attaques: u32,
    pub moral: u32,
    pub cout_cible: f64,
}

#[derive(Debug)]
pub enum ErreurPoints {
    SeuilInvalide { champ: &'static str, valeur: u32 },
    MouvementInvalide(u32),
}

impl std::fmt::Display for ErreurPoints {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "erreur de la formule de points : {self:?}")
    }
}
impl std::error::Error for ErreurPoints {}

fn val_de(p: &Profil, id: CapaciteId) -> Option<u32> {
    p.capacites.iter().find(|c| c.id == id).and_then(|c| c.val)
}

/// Somme des chances de survie jusqu'à destruction (dé médian de 3d6, /216)
fn esperance_blessures_moral(moral: u32, meta: &Meta) -> f64 {
    let occ = &meta.occurrences_medians;
    let mut e = 0.0;
    for b in 0..=(moral as i64 + 1) {
        let seuil_max = moral as i64 - b;
        let mut survie = 0.0;
        for de in 1..=6i64 {
            if de <= seuil_max {
                survie += occ[de as usize] / 216.0;
            }
        }
        e += survie;
    }
    e
}

fn esperance_blessures_par_touche(
    def_effective: f64,
    devastateur: bool,
    coup_precis: bool,
    touches_moyennes: f64,
) -> f64 {
    let mut mult = 1.0;
    if devastateur {
        mult += 1.0 / def_effective;
    }
    let mut b = (1.0 / def_effective) * mult;
    if coup_precis && def_effective > 1.0 && touches_moyennes > 0.0 {
        b += ((def_effective - 1.0) / def_effective) / touches_moyennes;
    }
    b
}

/// Coût BRUT (non arrondi). L'arrondi et la taxe de format se font à l'appel (ptain j'en ai chier à trouver mes pb d'arrondi)
pub fn cout_brut(p: &Profil, meta: &Meta) -> Result<f64, ErreurPoints> {
    // Bornes : erreur explicite plutôt que panic
    for (v, champ) in [(p.combat, "combat"), (p.tir, "tir")] {
        if let Some(v) = v {
            if !(2..=6).contains(&v) {
                return Err(ErreurPoints::SeuilInvalide { champ, valeur: v });
            }
        }
    }
    if let Some(d) = p.defense {
        if !(1..=6).contains(&d) {
            return Err(ErreurPoints::SeuilInvalide {
                champ: "defense",
                valeur: d,
            });
        }
    }

    let caps = &p.capacites;

    // 1. facteur mouvement
    let mut f_m = 1.0 + (p.mouvement as f64 - 5.0) * 0.05;
    if caps.iter().any(|c| c.id == CapaciteId::Infiltration) {
        f_m += 0.10;
    }
    if caps.iter().any(|c| c.id == CapaciteId::Vol) {
        f_m += 0.20;
    }
    if f_m <= 0.0 {
        return Err(ErreurPoints::MouvementInvalide(p.mouvement));
    }

    //  2. facteur offensif
    let chance_toucher = |seuil: Option<u32>| seuil.map(|s| (7.0 - s as f64) / 6.0).unwrap_or(0.0);
    let puissant = |phase: Phase| {
        caps.iter()
            .filter(|c| c.id == CapaciteId::Puissant && c.s_applique_a(phase))
            .filter_map(|c| c.val)
            .map(|v| v as f64)
            .sum::<f64>()
    };
    let devastateur = |phase: Phase| {
        caps.iter()
            .any(|c| c.id == CapaciteId::Devastateur && c.s_applique_a(phase))
    };
    let impact: f64 = caps
        .iter()
        .filter(|c| c.id == CapaciteId::Impact)
        .filter_map(|c| c.val)
        .map(|v| v as f64)
        .sum();
    let coup_precis = caps.iter().any(|c| c.id == CapaciteId::CoupPrecis);
    let att = p.attaques.unwrap_or(0) as f64;

    let mut letalite_melee = 0.0;
    if p.combat.is_some() {
        let touches = att * chance_toucher(p.combat);
        let mod_seuil = puissant(Phase::Melee) + impact * 0.5;
        let mut blesser_melee = 0.0;
        for (i, def) in (1..=6).enumerate() {
            let def_eff = (def as f64 - mod_seuil).max(1.0);
            blesser_melee += esperance_blessures_par_touche(
                def_eff,
                devastateur(Phase::Melee),
                coup_precis,
                touches,
            ) * meta.poids_meta_defense[i];
        }
        letalite_melee = touches * blesser_melee;
    }

    let mut letalite_tir = 0.0;
    if p.tir.is_some() {
        let touches = att * chance_toucher(p.tir);
        let mod_seuil = puissant(Phase::Tir); // pas d'Impact au tir
        let mut blesser_tir = 0.0;
        for (i, def) in (1..=6).enumerate() {
            let def_eff = (def as f64 - mod_seuil).max(1.0);
            blesser_tir += esperance_blessures_par_touche(
                def_eff,
                devastateur(Phase::Tir),
                coup_precis,
                touches,
            ) * meta.poids_meta_defense[i];
        }
        // Portée : sans Rechargement, l'unité tire en avançant (M en bonus)
        let portee = val_de(p, CapaciteId::Portee).unwrap_or(0) as f64;
        let rechargement = caps.iter().any(|c| c.id == CapaciteId::Rechargement);
        let portee_efficace = if rechargement {
            portee
        } else {
            portee + p.mouvement as f64
        };
        let ecart = (portee_efficace - p.mouvement as f64).max(0.0);
        let mult_portee = 1.0 + ecart * 0.05;
        letalite_tir = touches * blesser_tir * mult_portee;
        let tir_indirect = caps.iter().any(|c| c.id == CapaciteId::TirIndirect);
        if tir_indirect {
            letalite_tir *= 1.15;
        }
    }

    // Étalonnage offensif (20 att, C4+ sur la même distribution de Défense)
    let mut blesser_etalon = 0.0;
    for (i, def) in (1..=6).enumerate() {
        blesser_etalon += (1.0 / def as f64) * meta.poids_meta_defense[i];
    }
    let letalite_etalon =
        meta.etalon.attaques as f64 * ((7.0 - meta.etalon.combat as f64) / 6.0) * blesser_etalon;

    // j'introduit la notion de att principal et att secondaire et facteur de flexibilité

    const FACTEUR_FLEX: f64 = 0.3;

    let letalite =
        letalite_melee.max(letalite_tir) + FACTEUR_FLEX * letalite_melee.min(letalite_tir);

    let f_o = letalite * (50.0 / letalite_etalon);
    //let f_o = (letalite_melee + letalite_tir) * (50.0 / letalite_etalon);

    // 3. facteur défensif
    let mut f_d = 0.0;
    if let (Some(def), Some(moral)) = (p.defense, p.moral) {
        let phalange = caps.iter().filter(|c| c.id == CapaciteId::Phalange).count() as f64 * 0.5;
        let def_eff = def as f64 + phalange;
        let f_d_brut = esperance_blessures_moral(moral, meta) * def_eff;
        let f_d_etalon =
            esperance_blessures_moral(meta.etalon.moral, meta) * meta.etalon.defense as f64;
        f_d = (50.0 / f_d_etalon) * f_d_brut;
    }

    // 4. Inspiration (val = portée en pouces ; absent = unité seule)
    let mut f_inspiration = 0.0;
    for c in caps.iter().filter(|c| c.id == CapaciteId::Inspiration) {
        f_inspiration += match c.val {
            Some(6) => 60.0,
            Some(9) => 75.0,
            Some(12) => 90.0,
            Some(portee) => 60.0 + (portee as f64 - 6.0) * 5.0,
            None => 15.0,
        };
    }

    Ok(f_m * (f_o + f_d + f_inspiration))
}

// ============================================================
// Interface "format" : taxe Troupe + arrondi à 5

fn arrondi_5(x: f64) -> u32 {
    ((x / 5.0).round() * 5.0) as u32
}

/// Coût jouable d'un profil dans un format : arrondi à 5 du brut,
/// après taxe si taxe
pub fn cout_format(p: &Profil, format: FormatId, meta: &Meta) -> Result<u32, ErreurPoints> {
    let brut = cout_brut(p, meta)?;
    let final_ = match format {
        FormatId::Troupe => brut * meta.taxe_troupe,
        _ => brut,
    };
    Ok(arrondi_5(final_))
}

/// Surcoût d'une option pour un format.
/// Politique v1 (recalibrée) : diff des coûts bruts, puis taxe Troupe,
/// puis UN SEUL arrondi à 5. L'ancien diff-sur-arrondis produisait du bruit
/// d'arrondi (Vétérans +5 en Troupe) : éliminé au lieu d'être conservé.
pub fn cout_option(
    base: &Profil,
    avec_option: &Profil,
    format: FormatId,
    meta: &Meta,
) -> Result<i32, ErreurPoints> {
    let b_opt = cout_brut(avec_option, meta)?;
    let b_base = cout_brut(base, meta)?;
    let diff_brute = b_opt - b_base;
    let taxee = if format == FormatId::Troupe {
        diff_brute * meta.taxe_troupe
    } else {
        diff_brute
    };
    Ok(((taxee / 5.0).round() * 5.0) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta_test() -> Meta {
        Meta {
            formule_version: 1,
            taxe_troupe: 1.3333333333333333,
            poids_meta_defense: [0.05, 0.15, 0.50, 0.15, 0.10, 0.05],
            occurrences_medians: [0.0, 16.0, 40.0, 52.0, 52.0, 40.0, 16.0],
            etalon: Etalon {
                mouvement: 5,
                combat: 4,
                defense: 3,
                attaques: 20,
                moral: 10,
                cout_cible: 100.0,
            },
        }
    }

    fn infanterie_ligne(attaques: u32, moral: u32, combat: u32) -> Profil {
        Profil {
            mouvement: 5,
            tir: None,
            combat: Some(combat),
            defense: Some(3),
            attaques: Some(attaques),
            moral: Some(moral),
            capacites: vec![],
        }
    }

    #[test]
    fn golden_infanterie_de_ligne() {
        let m = meta_test();
        let trp = infanterie_ligne(10, 6, 4);
        let reg = infanterie_ligne(20, 10, 4);
        assert_eq!(cout_format(&trp, FormatId::Troupe, &m).unwrap(), 65);
        assert_eq!(cout_format(&reg, FormatId::Regiment, &m).unwrap(), 100);
    }

    #[test]
    fn golden_option_veterans() {
        let m = meta_test();
        for (att, mrl, format, attendu) in [
            (10, 6, FormatId::Troupe, 10),
            (20, 10, FormatId::Regiment, 15),
        ] {
            let base = infanterie_ligne(att, mrl, 4);
            let avec = infanterie_ligne(att, mrl, 3); // -1 Combat
            assert_eq!(cout_option(&base, &avec, format, &m).unwrap(), attendu);
        }
    }
    #[test]
    fn debug_couts_options_legionnaires() {
        let m = meta_test();
        let base_troupe = infanterie_ligne(10, 6, 4);
        let base_regiment = infanterie_ligne(20, 10, 4);

        let lances = Patch {
            defense: Some(Modif::Delta(-1)),
            capacites_ajoutees: vec![CapaciteRef {
                id: CapaciteId::Phalange,
                val: None,
                qual: None,
            }],
            ..Default::default()
        };
        let armes_deux_mains = Patch {
            defense: Some(Modif::Delta(-1)),
            capacites_ajoutees: vec![CapaciteRef {
                id: CapaciteId::Devastateur,
                val: None,
                qual: None,
            }],
            ..Default::default()
        };

        println!("--- LANCES ---");
        println!(
            "brut troupe base : {}",
            cout_brut(&base_troupe, &m).unwrap()
        );
        println!(
            "brut troupe +lances : {}",
            cout_brut(&base_troupe.appliquer(&lances).unwrap(), &m).unwrap()
        );
        println!(
            "brut regiment base : {}",
            cout_brut(&base_regiment, &m).unwrap()
        );
        println!(
            "brut regiment +lances : {}",
            cout_brut(&base_regiment.appliquer(&lances).unwrap(), &m).unwrap()
        );

        println!("--- ARMES DEUX MAINS ---");
        println!(
            "brut troupe +2mains : {}",
            cout_brut(&base_troupe.appliquer(&armes_deux_mains).unwrap(), &m).unwrap()
        );
        println!(
            "brut regiment +2mains : {}",
            cout_brut(&base_regiment.appliquer(&armes_deux_mains).unwrap(), &m).unwrap()
        );

        // Compare avec cout_option
        println!(
            "cout_option troupe lances : {:?}",
            cout_option(
                &base_troupe,
                &base_troupe.appliquer(&lances).unwrap(),
                FormatId::Troupe,
                &m
            )
        );
        println!(
            "cout_option regiment lances : {:?}",
            cout_option(
                &base_regiment,
                &base_regiment.appliquer(&lances).unwrap(),
                FormatId::Regiment,
                &m
            )
        );
        println!(
            "cout_option troupe 2mains : {:?}",
            cout_option(
                &base_troupe,
                &base_troupe.appliquer(&armes_deux_mains).unwrap(),
                FormatId::Troupe,
                &m
            )
        );
        println!(
            "cout_option regiment 2mains : {:?}",
            cout_option(
                &base_regiment,
                &base_regiment.appliquer(&armes_deux_mains).unwrap(),
                FormatId::Regiment,
                &m
            )
        );
    }
}
