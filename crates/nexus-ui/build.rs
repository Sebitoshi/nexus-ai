//! Compila la interfaz Slint (`ui/main.slint`) antes de construir el paquete.

fn main() {
    // La información de depuración permite usar la API de pruebas de Slint.
    let configuracion = slint_build::CompilerConfiguration::new().with_debug_info(true);
    slint_build::compile_with_config("ui/main.slint", configuracion)
        .expect("No se pudo compilar ui/main.slint");
    println!("cargo:rerun-if-changed=ui/main.slint");
}
