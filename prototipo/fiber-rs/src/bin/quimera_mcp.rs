fn main() {
    if let Err(error) = fiber_rs::mcp::ejecutar_stdio() {
        eprintln!("Quimera MCP: {error}");
        std::process::exit(1);
    }
}
