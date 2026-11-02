use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

// On importe la fonction de calcul depuis regiment_core
use regiment_core::points::calcul_points;

// =====================================================================
// Structures
// =====================================================================

// struct de trad avec implémentation d'un texte de remplacement si inexistant
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Traduction {
    pub fr: String,
    pub en: String,
}

impl Traduction {
    pub fn new(fr: String, en: Option<String>) -> Self {
        Self {
            en: en.unwrap_or_else(|| "TODO: translation missing".to_string()),
            fr,
        }
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct FicheUnite {
    // Données fixes
    pub nom: String,
    pub nom_en: Option<String>,
    pub type_unite: String,
    pub mouvement: String,
    pub tir: String,
    pub combat: String,
    pub defense: String,
    pub description: String,
    pub description_en: Option<String>,
    pub capacites: Vec<String>,
    pub options: Vec<String>,
    pub formats: Vec<String>,

    // Données variables en fct type/taille
    pub troupe_attaques: Option<String>,
    pub troupe_moral: Option<String>,

    pub regiment_attaques: Option<String>,
    pub regiment_moral: Option<String>,

    pub large_attaques: Option<String>,
    pub large_moral: Option<String>,

    pub unique_attaques: Option<String>,
    pub unique_moral: Option<String>,

    pub individuel_attaques: Option<String>,
    pub individuel_moral: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RacineUniteToml {
    pub unite: FicheUnite,
}

// Structures pour export Json
#[derive(Debug, Serialize)]
pub struct FormatExportJson {
    pub nom: String,
    pub attaques: Option<u32>,
    pub moral: Option<u32>,
    pub points: u32,
}

#[derive(Debug, Serialize)]
pub struct OptionExportJson {
    pub nom: String,
    pub modificateur_texte: String,
    pub couts_par_format: Vec<i32>,
    pub formats: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct CapaciteExportJson {
    pub nom: String,
    pub valeur: Option<u32>,
    pub qualificateur: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProfilUniteJson {
    pub nom: Traduction,
    pub type_unite: String,
    pub mouvement: u32,
    pub tir: Option<u32>,
    pub combat: Option<u32>,
    pub defense: Option<u32>,
    pub description: Traduction,
    pub formats: Vec<FormatExportJson>,
    pub capacites: Vec<CapaciteExportJson>,
    pub options: Vec<OptionExportJson>,
}

// =====================================================================
// Fonctions utilitaires
// =====================================================================
fn extraire_option_u32(valeur: &str) -> Option<u32> {
    let nettoye = valeur.trim().replace("+", "").replace("-", "");
    if nettoye.is_empty() {
        None
    } else {
        nettoye.parse::<u32>().ok()
    }
}

// Renvoie le mouvement, combat, défense modifiée, bonus d'impact éventuel et le texte explicatif
fn appliquer_une_option(
    option: &str,
    mut mvt: u32,
    mut cbt: Option<u32>,
    mut dfn: Option<u32>,
) -> (u32, Option<u32>, Option<u32>, i32, String) {
    let mut modificateur = String::new();
    let mut bonus_impact = 0;

    match option.trim() {
        "Vétérans" => {
            if let Some(valeur) = cbt {
                if valeur > 2 {
                    cbt = Some(valeur - 1);
                    modificateur = "-1 combat".to_string();
                }
            }
        }
        "Boucliers" | "Armures lourdes" => {
            if let Some(valeur) = dfn {
                if valeur < 6 {
                    dfn = Some(valeur + 1);
                    modificateur = "+1 défense".to_string();
                }
            }
        }
        "Lances de cavalerie" => {
            bonus_impact = 1;
            modificateur = "+1 impact".to_string();
        }
        "Monter sur destrier" => {
            mvt = 16;
            modificateur = "Mouvement 16\"".to_string();
        }
        _ => {}
    }
    (mvt, cbt, dfn, bonus_impact, modificateur)
}

struct UniteChargee {
    fiche: FicheUnite,
    chemin_relatif: PathBuf,
}

fn charger_toutes_les_unites<P: AsRef<Path>>(dossier_racine: P) -> Vec<UniteChargee> {
    let mut liste_unites = Vec::new();
    let racine = dossier_racine.as_ref();
    println!("🔍 Scan complet du dossier : {:?}", racine);

    if let Ok(entries) = WalkDir::new(racine)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()
    {
        for entree in entries {
            let chemin = entree.path();
            if chemin.is_file() && chemin.extension().map_or(false, |ext| ext == "toml") {
                if let Ok(contenu_toml) = fs::read_to_string(chemin) {
                    if let Ok(racine_toml) = toml::from_str::<RacineUniteToml>(&contenu_toml) {
                        if let Ok(chemin_relatif) = chemin.strip_prefix(racine) {
                            liste_unites.push(UniteChargee {
                                fiche: racine_toml.unite,
                                chemin_relatif: chemin_relatif.to_path_buf(),
                            });
                        }
                    }
                }
            }
        }
    }
    liste_unites
}

// =====================================================================
// Calcul points et exports Typst et json
// =====================================================================
fn main() {
    const TAXE_TROUPE: f64 = 1.3333;
    let dossier_source = "data";
    let dossier_destination_typst = Path::new("docs/Typst");
    let dossier_destination_json = Path::new("JSON");
    let toutes_les_unites = charger_toutes_les_unites(dossier_source);

    println!("\n=======================================================");
    println!("CALCUL DES COUTS");
    println!("=======================================================");

    for item in toutes_les_unites.iter() {
        let unite = &item.fiche;

        let mut chemin_typst = dossier_destination_typst.join(&item.chemin_relatif);
        chemin_typst.set_extension("typ");

        let mut chemin_json = dossier_destination_json.join(&item.chemin_relatif);
        chemin_json.set_extension("json");

        if let Some(parent) = chemin_typst.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        if let Some(parent) = chemin_json.parent() {
            fs::create_dir_all(parent).unwrap();
        }

        println!("\nUnité : {} [{}]", unite.nom, unite.type_unite);
        println!("  Cible export : {:?}", chemin_typst);

        let mvt = extraire_option_u32(&unite.mouvement).unwrap_or(0);
        let tir = extraire_option_u32(&unite.tir);
        let cbt_de_base = extraire_option_u32(&unite.combat);
        let dfn_de_base = extraire_option_u32(&unite.defense);

        let caps_intermediaires = {
            unite
                .capacites
                .iter()
                .map(|c| {
                    let cap_trim = c.trim();
                    if let (Some(idx_ouvrir), Some(idx_fermer)) =
                        (cap_trim.find('('), cap_trim.find(')'))
                    {
                        let nom = cap_trim[..idx_ouvrir].trim().to_string();
                        let contenu = cap_trim[idx_ouvrir + 1..idx_fermer].trim();

                        // Si le contenu contient une virgule (ex: "1,Tir" ou "1, Tir")
                        if contenu.contains(',') {
                            let mut parties = contenu.split(',');
                            let p1 = parties.next().unwrap_or("").trim();
                            let p2 = parties.next().unwrap_or("").trim().to_lowercase(); // "Tir" devient "tir"

                            let val = p1.parse::<u32>().ok();
                            let qual = if p2.is_empty() { None } else { Some(p2) };
                            (nom, val, qual)
                        } else {
                            // Logique d'origine s'il n'y a pas de virgule (ex: "12" ou "soi-même")
                            if let Ok(chiffre) = contenu.parse::<u32>() {
                                (nom, Some(chiffre), None)
                            } else {
                                (nom, None, Some(contenu.to_string()))
                            }
                        }
                    } else {
                        (cap_trim.to_string(), None, None)
                    }
                })
                .collect::<Vec<_>>()
        };

        let caps_pour_calculateur: Vec<(&str, Option<u32>, Option<&str>)> = caps_intermediaires
            .iter()
            .map(|(nom, val, qual)| (nom.as_str(), *val, qual.as_deref()))
            .collect();

        let mut formats_json = Vec::new();
        let mut options_json = Vec::new();

        let mut t = String::new();
        t.push_str("// Fichier généré automatiquement par le moteur de règles REGIMENT\n");
        t.push_str("#import \"../../template.typ\": profil_unite\n\n");

        t.push_str("#profil_unite(\n");
        t.push_str(&format!("  nom: \"{}\",\n", unite.nom));
        t.push_str(&format!("  \"{}\",\n", unite.type_unite));
        t.push_str(&format!(
            "  m: \"{}\", t: \"{}\", c: \"{}\", d: \"{}\",\n",
            unite.mouvement, unite.tir, unite.combat, unite.defense
        ));

        // Vecteur pour stocker les formats actifs (ordonnés pour les options)
        let mut formats_actifs = Vec::new();
        let mut bloc_formats_typst = String::new();

        // 1. TROUPE (Placée en premier pour avoir le moins de moral au début)
        if let Some(att_str) = &unite.troupe_attaques {
            let att = extraire_option_u32(att_str);
            let mrl = extraire_option_u32(unite.troupe_moral.as_deref().unwrap_or(""));
            let pts_bruts = calcul_points(
                mvt,
                tir,
                cbt_de_base,
                dfn_de_base,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );
            let pts_taxes_bruts = pts_bruts as f64 * TAXE_TROUPE;
            let pts = ((pts_taxes_bruts / 5.0).round() * 5.0) as u32;

            bloc_formats_typst.push_str(&format!(
                "  trp-att: \"{}\", trp-mrl: \"{}\", trp-pts: \"{}\",\n",
                att_str,
                unite.troupe_moral.as_deref().unwrap_or("-"),
                pts
            ));
            formats_actifs.push(("Troupe", att, mrl, pts));
            formats_json.push(FormatExportJson {
                nom: "Troupe".to_string(),
                attaques: att,
                moral: mrl,
                points: pts,
            });

            println!(
                "   -> Format Troupe     | Base : \x1b[1;32m{} pts\x1b[0m",
                pts
            );
        }

        // 2. RÉGIMENT (Placé juste après la Troupe)
        if let Some(att_str) = &unite.regiment_attaques {
            let att = extraire_option_u32(att_str);
            let mrl = extraire_option_u32(unite.regiment_moral.as_deref().unwrap_or(""));
            let pts = calcul_points(
                mvt,
                tir,
                cbt_de_base,
                dfn_de_base,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );

            bloc_formats_typst.push_str(&format!(
                "  reg-att: \"{}\", reg-mrl: \"{}\", reg-pts: \"{}\",\n",
                att_str,
                unite.regiment_moral.as_deref().unwrap_or("-"),
                pts
            ));
            formats_actifs.push(("Régiment", att, mrl, pts));
            formats_json.push(FormatExportJson {
                nom: "Régiment".to_string(),
                attaques: att,
                moral: mrl,
                points: pts,
            });

            println!(
                "   -> Format Régiment   | Base : \x1b[1;32m{} pts\x1b[0m",
                pts
            );
        }

        // 3. LARGE
        if let Some(att_str) = &unite.large_attaques {
            let att = extraire_option_u32(att_str);
            let mrl = extraire_option_u32(unite.large_moral.as_deref().unwrap_or(""));
            let pts = calcul_points(
                mvt,
                tir,
                cbt_de_base,
                dfn_de_base,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );

            bloc_formats_typst.push_str(&format!(
                "  lrg-att: \"{}\", lrg-mrl: \"{}\", lrg-pts: \"{}\",\n",
                att_str,
                unite.large_moral.as_deref().unwrap_or("-"),
                pts
            ));
            formats_actifs.push(("Large", att, mrl, pts));
            formats_json.push(FormatExportJson {
                nom: "Large".to_string(),
                attaques: att,
                moral: mrl,
                points: pts,
            });

            println!(
                "   -> Format Large      | Base : \x1b[1;32m{} pts\x1b[0m",
                pts
            );
        }

        // 4. UNIQUE
        if let Some(att_str) = &unite.unique_attaques {
            let att = extraire_option_u32(att_str);
            let mrl = extraire_option_u32(unite.unique_moral.as_deref().unwrap_or(""));
            let pts = calcul_points(
                mvt,
                tir,
                cbt_de_base,
                dfn_de_base,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );

            bloc_formats_typst.push_str(&format!(
                "  unq-att: \"{}\", unq-mrl: \"{}\", unq-pts: \"{}\",\n",
                att_str,
                unite.unique_moral.as_deref().unwrap_or("-"),
                pts
            ));
            formats_actifs.push(("Unique", att, mrl, pts));
            formats_json.push(FormatExportJson {
                nom: "Unique".to_string(),
                attaques: att,
                moral: mrl,
                points: pts,
            });

            println!(
                "   -> Format Unique     | Base : \x1b[1;32m{} pts\x1b[0m",
                pts
            );
        }

        // 5. INDIVIDUEL
        if unite.formats.contains(&"Individuel".to_string()) {
            // Un individuel n'a pas d'attaques ni de moral de combat, on passe des valeurs neutres (None ou Some(0))
            let att = None;
            let mrl = None;

            let pts = calcul_points(
                mvt,
                tir,
                cbt_de_base,
                dfn_de_base,
                att,
                mrl,
                Some(&caps_pour_calculateur[..]),
            );

            bloc_formats_typst.push_str(&format!("  ind-pts: \"{}\",\n", pts));
            formats_actifs.push(("Individuel", att, mrl, pts));
            formats_json.push(FormatExportJson {
                nom: "Individuel".to_string(),
                attaques: att,
                moral: mrl,
                points: pts,
            });

            println!(
                "   -> Format Individuel | Base : \x1b[1;32m{} pts\x1b[0m",
                pts
            );
        }

        // On injecte les variables de formats calculées dans le bon ordre
        t.push_str(&bloc_formats_typst);

        // FORMATTAGE DES CAPACITÉS
        t.push_str("  capacites: (\n");
        let mut caps_json = Vec::new();

        for (nom, val, qual) in &caps_intermediaires {
            caps_json.push(CapaciteExportJson {
                nom: nom.clone(),
                valeur: *val,
                qualificateur: qual.clone(),
            });

            if val.is_none() && qual.is_none() {
                t.push_str(&format!("    \"{}\",\n", nom));
            } else {
                t.push_str(&format!("    (\"{}\", (", nom));
                if let Some(v) = val {
                    t.push_str(&format!("val: {}", v));
                }
                if let Some(q) = qual {
                    if val.is_some() {
                        t.push_str(", ");
                    }
                    t.push_str(&format!("type: \"{}\"", q));
                }
                t.push_str(")),\n");
            }
        }
        t.push_str("  ),\n");

        // Options
        if !unite.options.is_empty() {
            t.push_str("  options: [\n");
            for opt in &unite.options {
                // On passe le mvt d'origine et on récupère le mvt_mod
                let (mvt_mod, cbt_mod, dfn_mod, bonus_impact, texte_mod) =
                    appliquer_une_option(opt, mvt, cbt_de_base, dfn_de_base);

                // Si l'option donne un bonus d'impact, on crée une liste de capacités temporaire pour le calcul
                let mut caps_temporaires = caps_pour_calculateur.clone();
                let extension_impact; // Garder la string en vie dans le scope

                if bonus_impact > 0 {
                    // On vérifie si l'unité a déjà Impact, sinon on le rajoute
                    let mut trouve = false;
                    for cap in caps_temporaires.iter_mut() {
                        if cap.0 == "Impact" {
                            cap.1 = Some(cap.1.unwrap_or(0) + bonus_impact as u32);
                            trouve = true;
                            break;
                        }
                    }
                    if !trouve {
                        extension_impact = ("Impact", Some(bonus_impact as u32), None);
                        caps_temporaires.push(extension_impact);
                    }
                }

                let mut l_couts = Vec::new();
                let mut l_formats = Vec::new();

                let mut couts_num_json = Vec::new();
                for (nom_format, att, mrl, _) in &formats_actifs {
                    // 1. Calcul du coût de l'option brut (sans taxe ni arrondi)
                    let pts_opt_bruts = calcul_points(
                        mvt_mod,
                        tir,
                        cbt_mod,
                        dfn_mod,
                        *att,
                        *mrl,
                        Some(&caps_temporaires[..]),
                    );

                    // 2. Récupération du coût de base brut correspondant au format (sans taxe ni arrondi)
                    let pts_base_bruts = calcul_points(
                        mvt,
                        tir,
                        cbt_de_base,
                        dfn_de_base,
                        *att,
                        *mrl,
                        Some(&caps_pour_calculateur[..]),
                    );

                    // 3. Calcul de la différence brute
                    let diff_brute = pts_opt_bruts as i32 - pts_base_bruts as i32;

                    // 4. Application de la taxe de Troupe, puis arrondi à 5 pour TOUS les formats
                    let diff = if *nom_format == "Troupe" {
                        let diff_taxee = diff_brute as f64 * TAXE_TROUPE;
                        ((diff_taxee / 5.0).round() * 5.0) as i32
                    } else {
                        ((diff_brute as f64 / 5.0).round() * 5.0) as i32
                    };

                    l_couts.push(format!("{}", diff));
                    l_formats.push(nom_format.to_string());
                    couts_num_json.push(diff);
                }
                options_json.push(OptionExportJson {
                    nom: opt.clone(),
                    modificateur_texte: texte_mod.clone(),
                    couts_par_format: couts_num_json,
                    formats: l_formats.clone(),
                });
                let string_couts = l_couts.join("/");
                let string_formats = l_formats.join("/");
                let ligne_option = format!(
                    "{} ({}) pour +{} pts ({})",
                    opt, texte_mod, string_couts, string_formats
                );

                t.push_str(&format!("    - {}\n", ligne_option));
                println!("     + Option: \x1b[1;36m{}\x1b[0m", ligne_option);
            }
            t.push_str("  ],\n");
        }

        // DESCRIPTION
        t.push_str(&format!(
            "  description: \"{}\"\n",
            unite.description.replace("\"", "\\\"")
        ));
        t.push_str(")\n");

        // Écriture du fichier .typ (écrase le précédent)
        let mut fichier = File::create(&chemin_typst).unwrap();
        fichier.write_all(t.as_bytes()).unwrap();

        // écriture des fichiers json
        let profil_json = ProfilUniteJson {
            nom: Traduction::new(unite.nom.clone(), unite.nom_en.clone()),
            type_unite: unite.type_unite.clone(),
            mouvement: mvt,
            tir,
            combat: cbt_de_base,
            defense: dfn_de_base,
            description: Traduction::new(unite.description.clone(), unite.description_en.clone()),
            formats: formats_json,
            capacites: caps_json,
            options: options_json,
        };

        let json_str = serde_json::to_string_pretty(&profil_json).unwrap();
        let mut fichier_json = File::create(&chemin_json).unwrap();
        fichier_json.write_all(json_str.as_bytes()).unwrap();
    }

    println!("\n=======================================================");
    println!("✅ FICHES .typ EXPORTÉ DANS docs/Typst/ !");
    println!("=======================================================");
}
