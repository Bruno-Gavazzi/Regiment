# REGIMENT

Le projet REGIMENT regroupe le moteur de règles, la génération des fiches d'unités et le livre de règles, ainsi que l'application compagnon (web et native).

## Philosophie
- **une seule source de vérité** : les TOML(data/) et le Markdown (content/). Le bundle json, les pdf et l'app sont des artefacts générés
- **échec bruyant** : toute référence invalide (option inconnue, capacité manquante, archétype introuvable) est une erreur de build
- **i18n dès le départ** : tout le texte est bilingue fr et en avec fallback FR si EN manquant (à peut être changer sur erreur) maj message d'erreur implémenté sur les pdf
- **rien à générer** : mise à dispo du bundle `bundle/regiment.json` et des PDF `build/REGIMENT-*.pdf` qui sont versionnés dans le repo.

## Licence & Crédits
Licence principale du dépôt : **CC BY-NC-SA 4.0** (`LICENSE`).  
Détails par périmètre (règles, application, univers/lore, crédits et tiers) : [`LICENSES.md`](LICENSES.md).

## Je veux jouer, comment je récupère les règles ?

La dernière version publiée se trouve à la racine sous le format `REGIMENT-lg-version.pdf`, où `lg` est la langue (`fr` pour le français, `en` pour l'anglais). Le dossier `archives/` contient toutes les anciennes versions publiées.


## Architecture

- **`crates/`** : Le code source Rust (moteur de calcul, générateur, modèle).
- **`data/`** : Les données sources du jeu (unités, factions, catalogue).
- **`content/`** : La prose du livre (règles, lore) en Markdown.
- **`apps/companion/`** : L'application web (HTML/JS/CSS pur).
- **`bundle/`** : (Généré) Le fichier `regiment.json` contenant toutes les données résolues pour le livre et l'app.
- **`build/`** : (Généré) Les PDF du livre. Version de dev (non stable)

## Prérequis

- [Rust](https://rustup.rs/) (dernière version stable)
- [Typst](https://typst.app/) (pour compiler le livre)
- [just](https://github.com/casey/just) (optionnel, pour faciliter les commandes)
- Python 3 (pour servir l'app web en local)
- Un navigateur web

## Commandes (just)

Le projet utilise [`just`](https://github.com/casey/just) pour simplifier les commandes.

### Liste toutes les commandes disponibles
just --list

### Régénérer le bundle depuis les TOML et Markdown
just gen

### Compiler les 2 PDF (FR et EN) (régénère aussi le bundle)
just book

### Lancer l'app web locale (http://localhost:8000)
just app

### Lancer les tests Rust
just test

## Commandes (sans just)
### Régénérer le bundle
cargo run -p regiment-gen

### Compiler les PDF
typst compile --root . livre/main.typ build/REGIMENT-fr.pdf
typst compile --root . livre/main.typ build/REGIMENT-en.pdf --input lang=en

### Lancer l'app web
python3 -m http.server 8000
### puis ouvrir http://localhost:8000/apps/companion/
