use clap::Parser;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use walkdir::WalkDir;

#[derive(Parser, Debug)]
#[command(author, version, about = "Calculateur automatique REGIMENT v0.1.4")]
struct Args {
    #[arg(short, long)]
    faction: Option<String>,
}

fn main() {
    let args = Args::parse();
    let mut chemin_cible = PathBuf::from("Typst");

    if let Some(ref nom_faction) = args.faction {
        println!("🔮 Mode faction : [{}]", nom_faction);
        chemin_cible.push(nom_faction);
    }

    if !chemin_cible.exists() {
        eprintln!("❌ Erreur : Le dossier {:?} n'existe pas !", chemin_cible);
        return;
    }

    for entree in WalkDir::new(chemin_cible).into_iter().filter_map(|e| e.ok()) {
        let path = entree.path();
        if path.is_file() && path.extension().map_or(false, |ext| ext == "typ") {
            traiter_fichier_typ(path.to_path_buf());
        }
    }
}

fn traiter_fichier_typ(chemin: PathBuf) {
    let contenu = match fs::read_to_string(&chemin) {
        Ok(c) => c,
        Err(_) => return,
    };

    if !contenu.contains("profil_unite(") {
        return;
    }

    // --- 1. DETECTION DES ANCIENNES CLEFS ---
    let formats_verifs = [
        ("esc-att:", "esc-pts"),
        ("reg-att:", "reg-pts"),
        ("lrg-att:", "lrg-pts"),
        ("unq-att:", "unq-pts"),
        ("ind-att:", "ind-pts"),
    ];

    let nom = extraire_champ(&contenu, "nom:").unwrap_or_else(|| "Inconnu".to_string());
    let genre = extraire_genre_typst(&contenu).unwrap_or_else(|| "Infanterie".to_string());
    let m = extraire_champ(&contenu, "m:").unwrap_or_else(|| "5".to_string());
    let t = extraire_champ(&contenu, "t:").unwrap_or_else(|| "-".to_string());
    let c = extraire_champ(&contenu, "c:").unwrap_or_else(|| "4+".to_string());
    let d = extraire_champ(&contenu, "d:").unwrap_or_else(|| "4+".to_string());
    let options_texte = extraire_bloc_options(&contenu);

    // Détecte quels formats de points doivent exister (basé sur la présence des attaques)
    let mut types_de_points = Vec::new();
    for (att_key, pts_key) in formats_verifs {
        if contenu.contains(att_key) {
            types_de_points.push(pts_key.to_string());
        }
    }

    // Extraction des capacités pour le calcul
    let mut capacites = Vec::new();
    for cap_nom in &["Force", "Infiltration", "Impact", "Phalange", "Précision", "Endurant"] {
        if contenu.contains(&format!("\"{}\"", cap_nom)) {
            capacites.push(cap_nom.to_string());
        }
    }

    // --- 2. CALCUL DES VALEURS FRAICHES ---
    let profil = regiment_core::ProfilBrut {
        nom: nom.clone(),
        genre, m, t, c, d,
        capacites,
        options_texte,
        types_de_points_presents: types_de_points,
    };

    let points_calcules = regiment_core::calculer_tous_les_points(&profil);

    // --- 3. RECONSTRUCTION ET ECRASEMENT TOTAL DES ANCIENNES VALEURS ---
    let mut nouvelles_lignes = Vec::new();

    for ligne in contenu.lines() {
        // Suppression : on ignore de force l'ancienne ligne s'il s'agit d'un champ de points
        let mut est_ancienne_ligne_points = false;
        for (_, pts_key) in formats_verifs {
            if ligne.contains(&format!("{}:", pts_key)) {
                est_ancienne_ligne_points = true;
                break;
            }
        }
        if est_ancienne_ligne_points {
            continue; // La ligne obsolète est jetée
        }

        // On garde les lignes normales (nom, caractéristiques, capacités)
        nouvelles_lignes.push(ligne.to_string());

        // Injection juste en dessous de la ligne d'attaque correspondante
        for (att_key, pts_key) in formats_verifs {
            if ligne.contains(att_key) {
                if let Some(nouvelle_valeur) = points_calcules.get(pts_key) {
                    nouvelles_lignes.push(format!("  {}: \"{}\",", pts_key, nouvelle_valeur));
                }
            }
        }
    }

    // --- 4. FLUSH SUR DISQUE ---
    let nouveau_contenu = nouvelles_lignes.join("\n");
    if nouveau_contenu != contenu {
        if fs::write(&chemin, nouveau_contenu).is_ok() {
            println!("  🔄 [{}] Points écrasés et recalculés à jour.", nom);
        }
    }
}

fn extraire_champ(contenu: &str, cle: &str) -> Option<String> {
    if let Some(idx) = contenu.find(cle) {
        let reste = &contenu[idx + cle.len()..];
        if let Some(start_quote) = reste.find('"') {
            let apres_quote = &reste[start_quote + 1..];
            if let Some(end_quote) = apres_quote.find('"') {
                return Some(apres_quote[..end_quote].to_string());
            }
        }
    }
    None
}

fn extraire_genre_typst(contenu: &str) -> Option<String> {
    if let Some(idx) = contenu.find("profil_unite(") {
        let reste = &contenu[idx..];
        let lignes: Vec<&str> = reste.lines().collect();
        if lignes.len() > 2 {
            return Some(lignes[1].trim().replace('"', "").replace(',', ""));
        }
    }
    None
}

fn extraire_bloc_options(contenu: &str) -> String {
    if let Some(idx) = contenu.find("options: [") {
        let reste = &contenu[idx + 10..];
        if let Some(end_bracket) = reste.find(']') {
            return reste[..end_bracket].to_string();
        }
    }
    "".to_string()
}