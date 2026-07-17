/// Calcule le coût en points brut pour un profil donné selon la logique de seuil.
/// Seul le mouvement est obligatoire. Tout le reste est optionnel.
pub fn calcul_points(
    mouvement: u32,
    tir: Option<u32>,
    combat: Option<u32>,
    defense: Option<u32>,
    attaques: Option<u32>,
    moral: Option<u32>,
    capacites: Option<&[(&str, Option<u32>, Option<&str>)]>,
) -> u32 {
    // On extrait les capacités ou on utilise une liste vide par défaut
    let liste_caps = capacites.unwrap_or(&[]);

    // ==========================================
    // 1. FACTEUR DE MOUVEMENT (f_m)
    // ==========================================
    let mut modificateur_mouvement = (mouvement as i32 - 10) as f64 * 0.05;

    if liste_caps.iter().any(|(nom, _, _)| *nom == "Infiltration") {
        modificateur_mouvement += 0.1;
    }

    let f_m = 1.0 + modificateur_mouvement;

    if f_m <= 0.0 {
        panic!("Erreur fatale : Valeur de Mouvement non possible.");
    }

    // ==========================================
    // 2. FACTEUR OFFENSIF (f_o) - LOGIQUE DE SEUIL & MÉTA PONDÉRÉE
    // ==========================================

    // --- CHANCE DE TOUCHER ---
    let mut chance_toucher_melee = 0.0;
    let mut chance_toucher_tir = 0.0;

    if let Some(valeur_combat) = combat {
        if valeur_combat < 2 || valeur_combat > 6 {
            panic!(
                "Erreur fatale : La valeur de Combat ({}+) est invalide.",
                valeur_combat
            );
        }
        chance_toucher_melee = (7.0 - valeur_combat as f64) / 6.0;
    }

    if let Some(valeur_tir) = tir {
        if valeur_tir < 2 || valeur_tir > 6 {
            panic!(
                "Erreur fatale : La valeur de Tir ({}+) est invalide.",
                valeur_tir
            );
        }
        chance_toucher_tir = (7.0 - valeur_tir as f64) / 6.0;
    }

    // --- CHANCE DE BLESSER & RÈGLES SPÉCIALES OFFENSIVES ---
    let mut chance_blesser_melee_moyenne = 0.0;
    let mut chance_blesser_tir_moyenne = 0.0;

    // Initialisation des modificateurs d'armes
    let mut valeur_puissant_melee = 0.0;
    let mut valeur_puissant_tir = 0.0;
    let mut a_devastateur_melee = false;
    let mut a_devastateur_tir = false;
    let mut valeur_impact = 0.0;

    let a_coup_precis = liste_caps.iter().any(|(nom, _, _)| *nom == "Coup Précis");

    for (nom, valeur, qual) in liste_caps {
        let nom_nettoye = nom.trim().to_lowercase();
        let qual_nettoye = qual.map(|q| q.trim().to_lowercase());

        let valide_melee = qual_nettoye.is_none() || qual_nettoye.as_deref() == Some("mêlée");

        let valide_tir = qual_nettoye.is_none() || qual_nettoye.as_deref() == Some("tir");

        if nom_nettoye == "puissant" {
            if valide_melee {
                if let Some(val) = valeur {
                    valeur_puissant_melee = *val as f64;
                }
            }
            if valide_tir {
                if let Some(val) = valeur {
                    valeur_puissant_tir = *val as f64;
                }
            }
        }
        if nom_nettoye == "dévastateur" {
            if valide_melee {
                a_devastateur_melee = true;
            }
            if valide_tir {
                a_devastateur_tir = true;
            }
        }
        if nom_nettoye == "impact" {
            if let Some(val) = valeur {
                valeur_impact = *val as f64;
            }
        }
    }

    // Distribution arbitraire méta : Def 1 (5%), Def 2 (15%), Def 3 (50%), Def 4 (15%), Def 5 (10%), Def 6 (5%)
    let poids_meta_defense: [f64; 6] = [0.05, 0.15, 0.50, 0.15, 0.10, 0.05];
    let nb_attaques = attaques.unwrap_or(0) as f64;

    // Calcul de la Mêlée
    if combat.is_some() {
        let modificateur_seuil_melee = valeur_puissant_melee + (valeur_impact * 0.5);
        let touches_moyennes = nb_attaques * chance_toucher_melee;

        for def_adverse in 1..=6 {
            let def_effective = (def_adverse as f64 - modificateur_seuil_melee).max(1.0);

            // Calcul du multiplicateur dévastateur dynamique f(def)
            let mut multiplicateur_devastateur = 1.0;
            if a_devastateur_melee {
                multiplicateur_devastateur += 1.0 / def_effective;
            }

            // Dégâts de base divisés par le seuil, multipliés par l'effet Dévastateur
            let mut blessures_par_touche = (1.0 / def_effective) * multiplicateur_devastateur;

            // Application linéaire de Coup Précis
            if a_coup_precis && def_effective > 1.0 && touches_moyennes > 0.0 {
                let esperance_blessure_bonus = (def_effective - 1.0) / def_effective;
                blessures_par_touche += esperance_blessure_bonus / touches_moyennes;
            }

            chance_blesser_melee_moyenne +=
                blessures_par_touche * poids_meta_defense[def_adverse - 1];
        }
    }

    // Calcul du Tir
    if tir.is_some() {
        let touches_moyennes_tir = nb_attaques * chance_toucher_tir;

        for def_adverse in 1..=6 {
            let def_effective = (def_adverse as f64 - valeur_puissant_tir).max(1.0);

            let mut multiplicateur_devastateur = 1.0;
            if a_devastateur_tir {
                multiplicateur_devastateur += 1.0 / def_effective;
            }

            let mut blessures_par_touche = (1.0 / def_effective) * multiplicateur_devastateur;

            if a_coup_precis && def_effective > 1.0 && touches_moyennes_tir > 0.0 {
                let esperance_blessure_bonus = (def_effective - 1.0) / def_effective;
                blessures_par_touche += esperance_blessure_bonus / touches_moyennes_tir;
            }

            chance_blesser_tir_moyenne +=
                blessures_par_touche * poids_meta_defense[def_adverse - 1];
        }
    }

    // --- PORTÉE DE TIR ---
    let mut multiplicateur_portee_tir = 1.0;
    if tir.is_some() {
        let mut p = 0.0;
        for (nom, valeur, _) in liste_caps {
            if *nom == "Portée" {
                if let Some(val) = valeur {
                    p = *val as f64;
                }
            }
        }
        let a_rechargement = liste_caps.iter().any(|(nom, _, _)| *nom == "Rechargement");
        let portee_efficace_tir = if a_rechargement {
            p
        } else {
            p + (mouvement as f64 / 2.0)
        };
        let portee_reference_melee = mouvement as f64 + 1.0;
        let ecart_portee = (portee_efficace_tir - portee_reference_melee).max(0.0);
        multiplicateur_portee_tir = 1.0 + (ecart_portee * 0.05);
    }

    let letalite_melee = nb_attaques * chance_toucher_melee * chance_blesser_melee_moyenne;
    let letalite_tir =
        nb_attaques * chance_toucher_tir * chance_blesser_tir_moyenne * multiplicateur_portee_tir;

    // --- CALIBRAGE ETALON OFFENSIF ---
    let etalon_attaques = 20.0;
    let etalon_combat = 4.0;
    let etalon_chance_toucher = (7.0 - etalon_combat) / 6.0;

    let mut etalon_chance_blesser_moyenne = 0.0;
    for def_adverse in 1..=6 {
        etalon_chance_blesser_moyenne +=
            (1.0 / def_adverse as f64) * poids_meta_defense[def_adverse - 1];
    }

    let letalite_etalon_brute =
        etalon_attaques * etalon_chance_toucher * etalon_chance_blesser_moyenne;
    let multiplicateur_etalon = 50.0 / letalite_etalon_brute;

    let f_o = (letalite_melee + letalite_tir) * multiplicateur_etalon;

    // ==========================================
    // 3. FACTEUR DÉFENSIF (f_d) - LOGIQUE DE SEUIL
    // ==========================================
    let mut f_d = 0.0;
    if let (Some(valeur_defense), Some(valeur_moral)) = (defense, moral) {
        if valeur_defense < 1 || valeur_defense > 6 {
            panic!(
                "Erreur fatale : La valeur de Défense de seuil ({}) est invalide.",
                valeur_defense
            );
        }

        let mut modificateur_defense_capacites = 0.0;
        for (nom, _, _) in liste_caps.iter() {
            if *nom == "Phalange" {
                modificateur_defense_capacites += 0.5;
            }
        }

        //let occurrences_medians: [f64; 13] = [
        //    0.0, 0.0, 1.0, 4.0, 19.0, 52.0, 126.0, 204.0, 271.0, 276.0, 214.0, 110.0, 19.0
        //];
        //
        let occurrences_medians: [f64; 7] = [0.0, 16.0, 40.0, 52.0, 52.0, 40.0, 16.0];

        let mut esperance_blessures = 0.0;
        for b in 0..=(valeur_moral as i32 + 1) {
            let seuil_max_des = valeur_moral as i32 - b;
            let mut chance_survie = 0.0;

            for de_retenu in 1..=6 {
                if de_retenu <= seuil_max_des {
                    chance_survie += occurrences_medians[de_retenu as usize] / 216.0;
                }
            }
            // for somme_des in 2..=12 {
            //     if somme_des <= seuil_max_des {
            //         chance_survie += occurrences_medians[somme_des as usize] / 1296.0;
            //     }
            // }
            esperance_blessures += chance_survie;
        }

        let def_effective = valeur_defense as f64 + modificateur_defense_capacites;
        let chance_passer_defense = 1.0 / def_effective;

        let f_d_brut = esperance_blessures / chance_passer_defense;

        // --- ETALONNAGE DU MODÈLE DÉFENSIF ---
        let etalon_def = 3.0;
        let etalon_moral = 10;

        let mut esperance_blessures_etalon = 0.0;
        for b in 0..=(etalon_moral + 1) {
            let seuil_max_des = etalon_moral - b;
            let mut chance_survie = 0.0;
            for somme_des in 1..=6 {
                if somme_des <= seuil_max_des {
                    chance_survie += occurrences_medians[somme_des as usize] / 216.0;
                }
            }
            esperance_blessures_etalon += chance_survie;
        }

        let chance_passer_defense_etalon = 1.0 / etalon_def;
        let f_d_brut_etalon = esperance_blessures_etalon / chance_passer_defense_etalon;

        f_d = (50.0 / f_d_brut_etalon) * f_d_brut;
    }

    // ==========================================
    // 4. FACTEUR INSPIRATION (f_inspiration)
    // ==========================================
    let mut f_inspiration = 0.0;
    for (nom, valeur, _) in liste_caps.iter() {
        if *nom == "Inspiration" {
            match valeur {
                Some(portee) => {
                    if *portee == 6 {
                        f_inspiration += 60.0;
                    } else if *portee == 9 {
                        f_inspiration += 75.0;
                    } else if *portee == 12 {
                        f_inspiration += 90.0;
                    } else {
                        f_inspiration += 60.0 + (*portee as f64 - 6.0) * 5.0;
                    }
                }
                None => {
                    f_inspiration += 15.0;
                }
            }
        }
    }

    let cout_brut = f_m * (f_o + f_d + f_inspiration);
    let cout_final = (cout_brut / 5.0).round() * 5.0;

    cout_final as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_nouvel_profil_etalon() {
        let cout = calcul_points(10, None, Some(4), Some(3), Some(20), Some(13), None);
        println!("Coût de l'étalon calibré : {} points", cout);
        assert_eq!(cout, 100);
    }

    #[test]
    fn test_unite_elfique_coup_precis() {
        let liste_capacites = [("Coup Précis", None, None)];
        let cout = calcul_points(
            10,
            None,
            Some(4),
            Some(3),
            Some(20),
            Some(13),
            Some(&liste_capacites),
        );
        println!("Coût de l'unité avec Coup Précis : {} points", cout);
        assert!(cout > 0);
    }

    #[test]
    fn test_monstre_puissant_et_devastateur() {
        let liste_capacites = [("Puissant", Some(2), None), ("Dévastateur", None, None)];
        let cout = calcul_points(
            12,
            None,
            Some(3),
            Some(4),
            Some(6),
            Some(15),
            Some(&liste_capacites),
        );
        println!("Coût du monstre Dévastateur : {} points", cout);
        assert!(cout > 0);
    }
}
