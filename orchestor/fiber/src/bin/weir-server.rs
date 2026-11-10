use fiber::server::{run_server_from_env, ServerConfig};

fn main() {
    let config = ServerConfig::from_env();
    if let Err(e) = run_server_from_env(config) {
        eprintln!("[WEIR-SERVER ERROR] {e}");
        std::process::exit(1);
    }
}
