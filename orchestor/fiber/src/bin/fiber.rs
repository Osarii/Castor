use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use fiber::{
    canonical_json, run_mutaciones_check, sha256_hex, validate_manifest, CastorBridge,
    CastorConfig, HttpCastorBridge, LiveRunner, LiveRunnerConfig,
};
use serde_json::Value;

fn print_usage() {
    eprintln!("Uso:");
    eprintln!("  fiber validar <manifiesto>");
    eprintln!("  fiber correr <manifiesto> --repo <ruta> --seco");
    eprintln!("  fiber mutaciones-check [--castor] [--json] <carpeta>");
    eprintln!("  fiber castor-consultar <mision> <salida-prueba.txt>");
    eprintln!("  fiber uso <directorio-evidencia> [otro-directorio...]");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        exit(1);
    }

    match args[1].as_str() {
        "uso" => {
            if args.len() < 3 {
                print_usage();
                exit(1);
            }
            let dirs: Vec<_> = args[2..].iter().map(Path::new).collect();
            let rows = fiber::uso::resumir_directorios(&dirs).unwrap_or_else(|e| {
                eprintln!("Error al leer evidencia: {e}");
                exit(1)
            });
            println!("PERIODO | MISION | PROVEEDOR | ROL | ENTRADA | SALIDA | COSTO USD | LIMITE | REINICIO");
            for r in rows {
                println!(
                    "{} | {} | {} | {} | {} | {} | {} | {} | {}",
                    r.periodo,
                    r.mision,
                    r.proveedor,
                    r.rol,
                    r.entrada.map_or("sin dato".into(), |v| v.to_string()),
                    r.salida.map_or("sin dato".into(), |v| v.to_string()),
                    r.costo_usd.map_or("sin dato".into(), |v| format!("{v:.4}")),
                    r.limite.map_or("sin dato".into(), |v| v.to_string()),
                    r.reinicio.unwrap_or_else(|| "sin dato".into())
                );
            }
        }
        "castor-consultar" => {
            if args.len() != 4 {
                print_usage();
                exit(1);
            }
            let output = fs::read_to_string(&args[3]).unwrap_or_else(|e| {
                eprintln!("Error al leer prueba: {e}");
                exit(1)
            });
            let config = CastorConfig {
                url: env::var("CASTOR_URL")
                    .unwrap_or_else(|_| fiber::FIBER_CASTOR_DEFAULT_URL.to_string()),
                reranker: env::var("CASTOR_RERANKER").ok(),
                ..Default::default()
            };
            let result = HttpCastorBridge::new(config)
                .consult(&args[2], 1, &output)
                .unwrap();
            println!(
                "{}",
                serde_json::to_string(&result.to_event_value()).unwrap()
            );
        }
        "validar" => {
            if args.len() < 3 {
                eprintln!("Error: falta la ruta al manifiesto.");
                print_usage();
                exit(1);
            }
            let manifest_path = Path::new(&args[2]);
            let content = match fs::read_to_string(manifest_path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!(
                        "Error al leer manifiesto {}: {}",
                        manifest_path.display(),
                        e
                    );
                    exit(1);
                }
            };
            let val: Value = match serde_json::from_str(&content) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Error: JSON inválido: {}", e);
                    exit(1);
                }
            };

            match validate_manifest(&val) {
                Ok(contract) => {
                    let hash = sha256_hex(canonical_json(&val));
                    println!("MANIFIESTO VÁLIDO");
                    println!(
                        "Esquema: {}",
                        val.get("schema").and_then(Value::as_str).unwrap_or("")
                    );
                    println!(
                        "Nombre: {}",
                        val.get("name").and_then(Value::as_str).unwrap_or("")
                    );
                    println!("Objetivo: {}", contract.objective);
                    println!("SHA-256 canónico: {}", hash);
                }
                Err(e) => {
                    eprintln!("Error de validación del manifiesto: {}", e);
                    exit(1);
                }
            }
        }
        "correr" => {
            if args.len() < 3 {
                eprintln!("Error: falta la ruta al manifiesto.");
                print_usage();
                exit(1);
            }
            let manifest_path = Path::new(&args[2]);
            let mut repo_path: Option<PathBuf> = None;
            let mut seco = false;

            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--repo" => {
                        if i + 1 < args.len() {
                            repo_path = Some(PathBuf::from(&args[i + 1]));
                            i += 2;
                        } else {
                            eprintln!("Error: --repo requiere una ruta.");
                            exit(1);
                        }
                    }
                    "--seco" => {
                        seco = true;
                        i += 1;
                    }
                    other => {
                        eprintln!("Opción desconocida: {}", other);
                        print_usage();
                        exit(1);
                    }
                }
            }

            if !seco {
                eprintln!("Modo no admitido en esta etapa: solo se soporta --seco.");
                exit(1);
            }

            let content = match fs::read_to_string(manifest_path) {
                Ok(c) => c,
                Err(e) => {
                    eprintln!(
                        "Error al leer manifiesto {}: {}",
                        manifest_path.display(),
                        e
                    );
                    exit(1);
                }
            };
            let val: Value = match serde_json::from_str(&content) {
                Ok(v) => v,
                Err(e) => {
                    eprintln!("Error: JSON inválido: {}", e);
                    exit(1);
                }
            };

            let repo = match repo_path {
                Some(r) => r,
                None => {
                    if let Some(r) = val
                        .get("project")
                        .and_then(|p| p.get("repo"))
                        .and_then(Value::as_str)
                    {
                        PathBuf::from(r)
                    } else {
                        eprintln!(
                            "Error: --repo es requerido cuando el manifiesto no especifica project.repo."
                        );
                        exit(1);
                    }
                }
            };

            let runner = match LiveRunner::new(LiveRunnerConfig::default()) {
                Ok(r) => r,
                Err(e) => {
                    eprintln!("Error al inicializar LiveRunner: {:?}", e);
                    exit(1);
                }
            };

            match runner.dry_run_manifest(&val, &repo) {
                Ok(dry_run) => {
                    println!("PREFLIGHT: OK");
                    println!("Plan de ejecución (modo seco):");
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&dry_run).unwrap_or_default()
                    );
                }
                Err(e) => {
                    eprintln!("Preflight RECHAZADO: {}", e.code);
                    if let Some(detail) = e.detail {
                        eprintln!(
                            "Detalle: {}",
                            serde_json::to_string_pretty(&detail).unwrap_or_default()
                        );
                    }
                    exit(1);
                }
            }
        }
        "mutaciones-check" => {
            let mut with_castor = false;
            let mut as_json = false;
            let mut folder_path: Option<PathBuf> = None;

            for arg in &args[2..] {
                if arg == "--castor" {
                    with_castor = true;
                } else if arg == "--json" {
                    as_json = true;
                } else if !arg.starts_with("--") && folder_path.is_none() {
                    folder_path = Some(PathBuf::from(arg));
                }
            }

            let folder = folder_path.unwrap_or_else(|| {
                if Path::new("experiments/mutaciones-006").exists() {
                    PathBuf::from("experiments/mutaciones-006")
                } else if Path::new("../experiments/mutaciones-006").exists() {
                    PathBuf::from("../experiments/mutaciones-006")
                } else {
                    PathBuf::from("experiments/mutaciones-006")
                }
            });

            let default_repo_str = env::var("ORCHESTOR_EXPERIMENT_REPO").unwrap_or_else(|_| {
                let candidate1 = PathBuf::from(".data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo");
                let candidate2 = PathBuf::from("../.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo");
                let candidate3 = PathBuf::from("/Users/osariii/Documents/ORCHESTOR_MVP_REAL_001/orchestor/.data/live-projects/project-b75e95d7-8b7a-4ed2-9149-a94103ddd84b/repo");
                if candidate1.exists() {
                    candidate1.to_string_lossy().to_string()
                } else if candidate2.exists() {
                    candidate2.to_string_lossy().to_string()
                } else if candidate3.exists() {
                    candidate3.to_string_lossy().to_string()
                } else {
                    candidate1.to_string_lossy().to_string()
                }
            });
            let repo = PathBuf::from(default_repo_str);
            let commit = env::var("ORCHESTOR_EXPERIMENT_REPLAY")
                .unwrap_or_else(|_| "7a4fe1b3bdc968f9ee61c372677f1b4026081483".to_string());

            let castor_config = CastorConfig {
                url: fiber::resolver_castor_url(Some(&fiber::config::default_data_dir())).0,
                reranker: env::var("ORCHESTOR_FIBER_CASTOR_RERANKER")
                    .or_else(|_| env::var("CASTOR_RERANKER"))
                    .ok()
                    .or_else(|| Some("http://192.168.1.145:11435/v1/rerank".to_string())),
                ..Default::default()
            };

            match run_mutaciones_check(
                &folder,
                &repo,
                &commit,
                with_castor,
                if with_castor {
                    Some(&castor_config)
                } else {
                    None
                },
            ) {
                Ok(result) => {
                    if as_json {
                        println!(
                            "{}",
                            serde_json::to_string_pretty(&result).unwrap_or_default()
                        );
                    } else {
                        let short_commit = if result.commit.len() >= 7 {
                            &result.commit[..7]
                        } else {
                            &result.commit
                        };
                        let castor_part = if let Some(ref c) = result.castor {
                            format!(" · Castor {c}")
                        } else {
                            String::new()
                        };
                        println!("Commit {short_commit} de {}{castor_part}", result.repo);
                        for row in &result.rows {
                            let icon = if row.ok { "✔" } else { "✘" };
                            let expect_part = if let Some(ref exp) = row.expect {
                                format!(" [{exp}]")
                            } else {
                                String::new()
                            };
                            let kind_part = if let Some(ref k) = row.kind {
                                format!("; Fiber: {k}")
                            } else {
                                String::new()
                            };
                            println!(
                                "{icon} {}{expect_part}: pruebas {}{kind_part}",
                                row.name, row.tests
                            );
                            if let Some(ref q) = row.query {
                                println!("    consulta: {q}");
                            }
                            if let Some(ref c) = row.castor {
                                let details = if !c.accepted.is_empty() {
                                    format!("; guía: {}", c.accepted.join(" | "))
                                } else if let Some(ref b) = c.best {
                                    format!("; mejor: {b}")
                                } else {
                                    String::new()
                                };
                                let lat = c.latency_ms.unwrap_or(0);
                                println!("    Castor: {} ({} ms){details}", c.reason, lat);
                            }
                            for problem in &row.problems {
                                println!("    ✘ {problem}");
                            }
                        }
                    }
                    if !result.all_ok {
                        exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("Error en mutaciones-check: {e}");
                    exit(1);
                }
            }
        }
        other => {
            eprintln!("Comando desconocido: {}", other);
            print_usage();
            exit(1);
        }
    }
}
