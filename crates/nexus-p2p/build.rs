//! Compila `proto/nexus.proto` con el `protoc` incluido en `protoc-bin-vendored`.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let protoc = protoc_bin_vendored::protoc_bin_path()?;
    std::env::set_var("PROTOC", protoc);
    println!("cargo:rerun-if-changed=proto/nexus.proto");
    prost_build::Config::new().compile_protos(&["proto/nexus.proto"], &["proto"])?;
    Ok(())
}
