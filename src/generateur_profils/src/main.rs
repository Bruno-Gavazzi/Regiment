// On importe la fonction de test de notre bibliothèque locale
use regiment_core::tester_liaison;

fn main() {
    println!("=== Générateur de Profils REGIMENT ===");
    
    // On appelle le calculateur pour vérifier que la liaison du workspace fonctionne
    tester_liaison();
}