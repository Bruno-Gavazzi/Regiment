# Régénère le bundle JSON
gen:
    cargo run -p regiment-gen

# Compile le livre FR et EN (dépend de gen)
book: gen
    typst compile --root . livre/main.typ "build/REGIMENT-fr-v$(jq -r .version_livre bundle/regiment.json).pdf"
    typst compile --root . livre/main.typ "build/REGIMENT-en-v$(jq -r .version_livre bundle/regiment.json).pdf" --input lang=en

# Lance l'app web (nécessite python)
app: gen
    @echo "→ http://localhost:8000/apps/companion/"
    python3 -m http.server 8000

# Lance les tests Rust
test:
    cargo test
