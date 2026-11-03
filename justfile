# Régénère le bundle JSON
gen:
    cargo run -p regiment-gen

# Compile le livre FR et EN (dépend de gen)
book: gen
    typst compile --root . livre/main.typ build/REGIMENT-fr.pdf
    typst compile --root . livre/main.typ build/REGIMENT-en.pdf --input lang=en

# Lance l'app web (nécessite python)
app: gen
    @echo "→ http://localhost:8000/apps/companion/"
    python3 -m http.server 8000

# Lance les tests Rust
test:
    cargo test
