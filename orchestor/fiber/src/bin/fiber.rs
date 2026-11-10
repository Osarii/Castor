use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::exit;

use fiber::{canonical_json, sha256_hex, validate_manifest, LiveRunner, LiveRunnerConfig};
use serde_json::Value;

fn print_usage() {
    eprintln!("Uso:");
    eprintln!("  fiber validar <manifiesto>");
    eprintln!("  fiber correr <manifiesto> --repo <ruta> --seco");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        print_usage();
        exit(1);
    }

    match args[1].as_str() {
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
        other => {
            eprintln!("Comando desconocido: {}", other);
            print_usage();
            exit(1);
        }
    }
}
