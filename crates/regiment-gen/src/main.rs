//! regiment-gen : l'orchestrateur. Aucune règle ne vit ici —
//! il charge, fusionne, valide, calcule, et écrit LE bundle.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use regiment_model::*;
use regiment_points::{cout_format, cout_option};

mod bundle;
mod fusion;
mod livre;

use bundle::{ecrire_bundle, CalculFormat};
use fusion::fusionner;
use livre::charger_livre;

/// Vue de data/meta.toml : la balance (Meta, §6) + la version du livre.
/// Deux lecteurs, un fichier — un seul appel, une seule lecture disque.
#[derive(Debug, Deserialize)]
struct MetaVue {
    version_livre: String,
    #[serde(flatten)]
    balance: regiment_points::Meta,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // ---------- 1. Chargement ----------
    let MetaVue {
        version_livre,
        balance: meta,
    } = regiment_model::lire_toml::<MetaVue>(Path::new("data/meta.toml"))?;
    let libelles: Libelles = lire_toml(Path::new("data/libelles.toml"))?;
    let catalogue: Catalogue = lire_toml(Path::new("data/catalogue.toml"))?;
    let factions = charger_factions(Path::new("data/factions"))?;
    let glossaire_full: Glossaire = lire_toml(Path::new("data/glossaire.toml"))?;
    let glossaire = glossaire_full.terme;
    let partiels = charger_unites(Path::new("data/unites"))?; // UnitePartiel
    let archetypes_data: Archetypes = lire_toml(Path::new("data/archetypes.toml"))?;
    let archetypes = archetypes_data.archetype;

    // ---------- 1bis. Prose : content/ -> arbre de Noeud (étape 6, §4.5) ----------
    // `--skip-prose` court-circuite : utile pendant la migration (les .typ sont
    // encore la source de vérité du livre, pas content/).
    let skip_prose = std::env::args().any(|a| a == "--skip-prose");
    let livre = if skip_prose {
        println!("ℹ️  --skip-prose : bundle sans prose");
        livre::Livre::default()
    } else {
        charger_livre(Path::new("content"), &libelles, &catalogue, &glossaire)?
    };
    // ---------- 2. Fusion archétypes (§4.4 : héritage < écart < override) ----------
    // Toutes les erreurs d'un coup, comme la validation.
    let mut unites = Vec::new();
    let mut erreurs_fusion = Vec::new();
    for p in partiels {
        match fusionner(p, &archetypes) {
            Ok(u) => unites.push(u),
            Err(e) => erreurs_fusion.push(e),
        }
    }
    if !erreurs_fusion.is_empty() {
        for e in &erreurs_fusion {
            eprintln!("❌ {e}");
        }
        std::process::exit(1);
    }

    // ---------- 3. Validation : échec fort, toutes les erreurs d'un coup ----------
    let erreurs = valider(&unites, &catalogue, &factions);
    if !erreurs.is_empty() {
        for e in &erreurs {
            eprintln!("❌ {e:?}");
        }
        std::process::exit(1);
    }
    for a in avertissements_i18n(&unites, &catalogue) {
        eprintln!("⚠️  {a}");
    }

    // ---------- 4. Calcul (points par format, coûts d'options par format) ----------
    let mut calculs: BTreeMap<String, BTreeMap<FormatId, CalculFormat>> = BTreeMap::new();
    for u in &unites {
        let mut par_format = BTreeMap::new();
        for format in u.formats.keys() {
            let base = u.profil(*format);
            let points = cout_format(&base, *format, &meta)?;
            let mut couts_options = BTreeMap::new();
            for id_opt in &u.options {
                let def = catalogue.options.get(id_opt).expect("validé plus haut");
                let avec = base.appliquer(&def.patch)?;
                couts_options.insert(id_opt.clone(), cout_option(&base, &avec, *format, &meta)?);
            }
            par_format.insert(
                *format,
                CalculFormat {
                    points,
                    couts_options,
                },
            );
        }
        calculs.insert(u.id.clone(), par_format);
    }

    // ---------- 5. Émission : LE bundle, et rien d'autre ----------
    ecrire_bundle(
        "bundle/regiment.json",
        &version_livre,
        &meta,
        &libelles,
        &factions,
        &glossaire,
        &livre,
        &catalogue,
        &unites,
        &calculs,
    )?;
    println!(
        "✅ bundle écrit : {} unités, FR+EN, points précalculés, {} chapitres",
        unites.len(),
        livre.ordre.len()
    );
    Ok(())
}
