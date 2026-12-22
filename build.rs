//! Intègre l'icône à l'application. GPUI lit la ressource 1 pour ses fenêtres, l'Explorateur la
//! première.

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/power-plan-sync.ico");
    let result = embed_resource::compile_for(
        "assets/icons/power-plan-sync.rc",
        ["power-plan-sync"],
        embed_resource::NONE,
    );
    // Clippy pour Windows depuis Linux n'a pas de compilateur de ressources.
    if cfg!(windows) {
        result.manifest_required().unwrap();
    } else {
        result.manifest_optional().unwrap();
    }
}
