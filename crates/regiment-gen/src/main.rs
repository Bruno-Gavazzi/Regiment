//! regiment-gen : l'orchestrateur. Aucune règle ne vit ici : il charge, fusionne, valide, calcule, et écrit LE bundle json pour tous les clients.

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

/// Vue de data/meta.toml : la balance  + la version du livre.
/// Deux lecteurs, un fichier, un seul appel, une seule lecture disque.
#[derive(Debug, Deserialize)]
struct MetaVue {
    version_livre: String,
    #[serde(default)]
    credits: Credits,
    #[serde(flatten)]
    balance: regiment_points::Meta,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    //1. Chargement
    let MetaVue {
        version_livre,
        credits,
        balance: meta,
    } = regiment_model::lire_toml::<MetaVue>(Path::new("data/meta.toml"))?;
    let libelles: Libelles = lire_toml(Path::new("data/libelles.toml"))?;
    let catalogue: Catalogue = lire_toml(Path::new("data/catalogue.toml"))?;
    let factions = charger_factions(Path::new("data/factions"))?;
    let glossaire_full: Glossaire = lire_toml(Path::new("data/glossaire.toml"))?;
    let glossaire = glossaire_full.terme;

    // la prose, on peut skip parce que je migrerais le texte plus tard
    let skip_prose = std::env::args().any(|a| a == "--skip-prose");
    let livre = if skip_prose {
        println!("ℹ️  --skip-prose : bundle sans prose");
        livre::Livre::default()
    } else {
        charger_livre(Path::new("content"), &libelles, &glossaire)?
    };

    //2. FUUUUUUUSION
    // A. Génériques (les archétypes)
    let generiques = charger_unites(Path::new("data/unites/generique"))?;

    // B. Construire les héritables
    let mut hereditables: BTreeMap<String, Archetype> = BTreeMap::new();

    // (optionnel) archétypes purs, s'ils existent encore, parce que au début j'avais mis les archétype dans un toml unique et je nettoyerais plus tard
    if Path::new("data/archetypes.toml").exists() {
        let d: ArchetypesFile = lire_toml(Path::new("data/archetypes.toml"))?;
        for (id, partiel) in d.archetype {
            hereditables.insert(id, partiel.to_archetype());
        }
    }

    // Les génériques écrasent les archétypes purs en cas de collision d'id
    for g in &generiques {
        if let Some(id) = &g.id {
            hereditables.insert(id.clone(), g.to_archetype());
        }
    }

    // C. TOUTES les unités (génériques inclus, puisque data/unites/generique
    //     est sous data/unites). Une seule lecture.
    let partiels = charger_unites(Path::new("data/unites"))?;

    // Fusionner : chaque fiche peut produire plusieurs variantes (equipements_disponibles)
    let mut unites = Vec::new();
    let mut erreurs_fusion = Vec::new();
    for p in partiels {
        match fusionner(p, &hereditables, &factions, &catalogue) {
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

    //3. Validation : échec fort, toutes les erreurs d'un coup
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

    // 4. Calcul (points par format, coûts d'options par format)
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

    //5. Émission : LE bundle, et rien d'autre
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
        &credits,
    )?;
    let nb_chapitres = livre.hors_partie.len()
        + livre.partie_regles.len()
        + livre.partie_generique.len()
        + livre.partie_factions.len();
    println!(
        "✅ bundle écrit : {} unités, FR+EN, points précalculés, {} chapitres",
        unites.len(),
        nb_chapitres
    );
    Ok(())
}
