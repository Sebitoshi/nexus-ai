//! Compila la interfaz Slint (`ui/editor.slint`) antes de construir el paquete.

fn main() {
    slint_build::compile("ui/editor.slint").expect("No se pudo compilar ui/editor.slint");
    println!("cargo:rerun-if-changed=ui/editor.slint");
}
