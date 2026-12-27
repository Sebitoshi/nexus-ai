//! Compila la interfaz Slint (`src/ui/main.slint`) antes de construir el binario.

fn main() {
    slint_build::compile("src/ui/main.slint").expect("No se pudo compilar src/ui/main.slint");
}
