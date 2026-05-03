fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Se o arquivo estiver em proto/helloworld.proto:
    tonic_build::compile_protos("proto/calculus.proto")?;
    Ok(())
}
