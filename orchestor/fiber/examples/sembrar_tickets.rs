// Herramienta de desarrollo: crea el repo desechable de tickets en WEIR_DATA_DIR/live-projects e imprime id, ruta y commit base.
// Uso: WEIR_DATA_DIR=<dir> cargo run -p fiber --example sembrar_tickets -- nombre
use fiber::live_projects::LiveProjects;
fn main() {
    let dir = fiber::config::default_data_dir().join("live-projects");
    std::fs::create_dir_all(&dir).unwrap();
    let lp = LiveProjects::new(&dir).unwrap();
    let name = std::env::args().nth(1).unwrap_or("tickets-app".into());
    let p = lp.create_tickets_project(&name).unwrap();
    println!(
        "id={}\nrepo={}\nhead={}",
        p.id,
        p.repo_path.display(),
        p.head
    );
}
