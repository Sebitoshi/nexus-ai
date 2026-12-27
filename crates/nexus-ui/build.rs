//! Compila la interfaz Slint (`ui/main.slint`) antes de construir el paquete.

fn main() {
    slint_build::compile("ui/main.slint").expect("No se pudo compilar ui/main.slint");
    println!("cargo:rerun-if-changed=ui/main.slint");
}
