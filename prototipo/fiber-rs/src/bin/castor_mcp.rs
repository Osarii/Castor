fn main() {
    if let Err(error) = fiber_rs::mcp::ejecutar_stdio() {
        eprintln!("castor-mcp: {error}");
        std::process::exit(1);
    }
}
