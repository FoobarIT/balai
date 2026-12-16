//! Donne à l'exécutable son icône et sa description dans l'Explorateur.

fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/icon.ico")
        .set("FileDescription", "Balai")
        .set("ProductName", "Balai")
        .compile()
        .expect("intégration de l'icône");
}
