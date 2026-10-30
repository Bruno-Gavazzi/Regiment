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
        match self {
            Self::SeuilInvalide { champ, valeur } => {
                write!(f, "Seuil invalide pour le champ '{champ}': {valeur}")
            }
            Self::MouvementInvalide(m) => {
                write!(f, "Mouvement invalide: {m}")
            }
        }
    }
}
impl std::error::Error for ErreurPoints {}

fn cap<'a>(p: &'a Profil, id: CapaciteId) -> Option<&'a CapaciteRef> {
    p.capacites.iter().find(|c| c.id == id)
}
fn val_de(p: &Profil, id: CapaciteId) -> Option<u32> {
    cap(p, id).and_then(|c| c.val)
}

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

pub fn cout_brut(p: &Profil, meta: &Meta) -> Result<f64, ErreurPoints> {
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

    // 1. Facteur mouvement
    let mut modificateur_mouvement = (p.mouvement as i32 - 5) as f64 * 0.05;
    if caps.iter().any(|c| c.id == CapaciteId::Infiltration) {
        modificateur_mouvement += 0.10;
    }
    let f_m = 1.0 + modificateur_mouvement;
    if f_m <= 0.0 {
        return Err(ErreurPoints::MouvementInvalide(p.mouvement));
    }

    // 2. Facteur offensif
    let chance_toucher = |seuil: Option<u32>| seuil.map(|s| (7.0 - s as f64) / 6.0).unwrap_or(0.0);
    let chance_toucher_melee = chance_toucher(p.combat);
    let chance_toucher_tir = chance_toucher(p.tir);

    let mut valeur_puissant_melee = 0.0;
    let mut valeur_puissant_tir = 0.0;
    let mut a_devastateur_melee = false;
    let mut a_devastateur_tir = false;
    let mut valeur_impact = 0.0;
    let a_coup_precis = caps.iter().any(|c| c.id == CapaciteId::CoupPrecis);

    for c in caps {
        match c.id {
            CapaciteId::Puissant => {
                let v = c.val.unwrap_or(0) as f64;
                match c.qual {
                    Some(Qualification::Tir) => valeur_puissant_tir = v,
                    Some(Qualification::Melee) => valeur_puissant_melee = v,
                    None => {
                        valeur_puissant_melee = v;
                        valeur_puissant_tir = v;
                    }
                }
            }
            CapaciteId::Devastateur => match c.qual {
                Some(Qualification::Tir) => a_devastateur_tir = true,
                Some(Qualification::Melee) => a_devastateur_melee = true,
                None => {
                    a_devastateur_melee = true;
                    a_devastateur_tir = true;
                }
            },
            CapaciteId::Impact => {
                valeur_impact = c.val.unwrap_or(0) as f64;
            }
            _ => {}
        }
    }

    let nb_attaques = p.attaques.unwrap_or(0) as f64;
    let mut chance_blesser_melee_moyenne = 0.0;
    if p.combat.is_some() {
        let modificateur_seuil_melee = valeur_puissant_melee + (valeur_impact * 0.5);
        let touches_moyennes = nb_attaques * chance_toucher_melee;
        for (i, def_adverse) in (1..=6).enumerate() {
            let def_effective = (def_adverse as f64 - modificateur_seuil_melee).max(1.0);
            chance_blesser_melee_moyenne += esperance_blessures_par_touche(
                def_effective,
                a_devastateur_melee,
                a_coup_precis,
                touches_moyennes,
            ) * meta.poids_meta_defense[i];
        }
    }

    let mut chance_blesser_tir_moyenne = 0.0;
    if p.tir.is_some() {
        let touches_moyennes_tir = nb_attaques * chance_toucher_tir;
        for (i, def_adverse) in (1..=6).enumerate() {
            let def_effective = (def_adverse as f64 - valeur_puissant_tir).max(1.0);
            chance_blesser_tir_moyenne += esperance_blessures_par_touche(
                def_effective,
                a_devastateur_tir,
                a_coup_precis,
                touches_moyennes_tir,
            ) * meta.poids_meta_defense[i];
        }
    }

    let mut multiplicateur_portee_tir = 1.0;
    if p.tir.is_some() {
        let portee = val_de(p, CapaciteId::Portee).unwrap_or(0) as f64;
        let a_rechargement = caps.iter().any(|c| c.id == CapaciteId::Rechargement);
        let portee_efficace_tir = if a_rechargement {
            portee
        } else {
            portee + p.mouvement as f64
        };
        let portee_reference_melee = p.mouvement as f64;
        let ecart_portee = (portee_efficace_tir - portee_reference_melee).max(0.0);
        multiplicateur_portee_tir = 1.0 + (ecart_portee * 0.05);
    }

    let letalite_melee = nb_attaques * chance_toucher_melee * chance_blesser_melee_moyenne;
    let letalite_tir =
        nb_attaques * chance_toucher_tir * chance_blesser_tir_moyenne * multiplicateur_portee_tir;

    let etalon_chance_toucher = (7.0 - meta.etalon.combat as f64) / 6.0;
    let mut etalon_chance_blesser_moyenne = 0.0;
    for (i, def_adverse) in (1..=6).enumerate() {
        etalon_chance_blesser_moyenne += (1.0 / def_adverse as f64) * meta.poids_meta_defense[i];
    }
    let letalite_etalon_brute =
        meta.etalon.attaques as f64 * etalon_chance_toucher * etalon_chance_blesser_moyenne;
    let multiplicateur_etalon = 50.0 / letalite_etalon_brute;
    let f_o = (letalite_melee + letalite_tir) * multiplicateur_etalon;

    // 3. Facteur défensif
    let mut f_d = 0.0;
    if let (Some(valeur_defense), Some(valeur_moral)) = (p.defense, p.moral) {
        let mut modificateur_defense_capacites = 0.0;
        if caps.iter().any(|c| c.id == CapaciteId::Phalange) {
            modificateur_defense_capacites += 0.5;
        }

        let esperance_blessures = esperance_blessures_moral(valeur_moral, meta);
        let def_effective = valeur_defense as f64 + modificateur_defense_capacites;
        let chance_passer_defense = 1.0 / def_effective;
        let f_d_brut = esperance_blessures / chance_passer_defense;

        let esperance_blessures_etalon = esperance_blessures_moral(meta.etalon.moral, meta);
        let chance_passer_defense_etalon = 1.0 / meta.etalon.defense as f64;
        let f_d_brut_etalon = esperance_blessures_etalon / chance_passer_defense_etalon;

        f_d = (50.0 / f_d_brut_etalon) * f_d_brut;
    }

    // 4. Facteur inspiration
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

fn arrondi_5(x: f64) -> u32 {
    ((x / 5.0).round() * 5.0) as u32
}

pub fn cout_format(p: &Profil, format: FormatId, meta: &Meta) -> Result<u32, ErreurPoints> {
    let base = arrondi_5(cout_brut(p, meta)?);
    Ok(match format {
        FormatId::Troupe => arrondi_5(base as f64 * meta.taxe_troupe),
        _ => base,
    })
}

pub fn cout_option(
    base: &Profil,
    avec_option: &Profil,
    format: FormatId,
    meta: &Meta,
) -> Result<i32, ErreurPoints> {
    let b_opt = cout_brut(avec_option, meta)?;
    let b_base = cout_brut(base, meta)?;

    let diff_brute = b_opt - b_base;

    // Application de la taxe Troupe si besoin, puis arrondi global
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
                mouvement: 10,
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
        for (att, mrl, attendu) in [(10, 6, 5), (20, 10, 15)] {
            let base = infanterie_ligne(att, mrl, 4);
            let avec = infanterie_ligne(att, mrl, 3);
            assert_eq!(
                cout_option(&base, &avec, FormatId::Troupe, &m).unwrap(),
                attendu
            );
        }
        let base = infanterie_ligne(20, 10, 4);
        let avec = infanterie_ligne(20, 10, 3);
        assert_eq!(
            cout_option(&base, &avec, FormatId::Regiment, &m).unwrap(),
            15
        );
    }
}
