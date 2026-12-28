use instalador_rs::{
    ComandoInstalacion, EjecutorComando, MENSAJE_COMMIT, OpcionesInstalacion, SalidaComando,
    ProyectoCargo, instalar, instalar_proyecto_con_cargo, planificar,
};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::atomic::{AtomicU64, Ordering},
};

static CONTADOR: AtomicU64 = AtomicU64::new(0);

struct RepoTemporal {
    ruta: PathBuf,
}

impl RepoTemporal {
    fn nuevo(nombre: &str) -> Self {
        let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
        let base = std::env::temp_dir().join(format!(
            "quimera-instalador-test-{}-{}-{id}",
            std::process::id(),
            nombre
        ));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).unwrap();
        let ruta = base.canonicalize().unwrap();
        git(&ruta, &["init", "-b", "main"]);
        git(&ruta, &["config", "user.name", "Prueba Quimera"]);
        git(&ruta, &["config", "user.email", "prueba@quimera.local"]);
        Self { ruta }
    }

    fn escribir(&self, relativa: &str, contenido: &str) {
        let destino = self.ruta.join(relativa);
        if let Some(padre) = destino.parent() {
            fs::create_dir_all(padre).unwrap();
        }
        fs::write(destino, contenido).unwrap();
    }

    fn confirmar_todo(&self, mensaje: &str) -> String {
        git(&self.ruta, &["add", "-A"]);
        git(&self.ruta, &["commit", "--no-verify", "-m", mensaje]);
        git(&self.ruta, &["rev-parse", "HEAD"])
    }
}

impl Drop for RepoTemporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.ruta);
    }
}

fn git(repo: &Path, args: &[&str]) -> String {
    let salida = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"])
        .args(args)
        .output()
        .unwrap();
    assert!(
        salida.status.success(),
        "git {:?} falló: {}",
        args,
        String::from_utf8_lossy(&salida.stderr)
    );
    String::from_utf8_lossy(&salida.stdout).trim().to_owned()
}

struct EjecutorSimulado<F> {
    accion: F,
}

impl<F> EjecutorComando for EjecutorSimulado<F>
where
    F: Fn(&ComandoInstalacion) -> Result<SalidaComando, String> + Send + Sync,
{
    fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String> {
        (self.accion)(comando)
    }
}

fn exito() -> SalidaComando {
    SalidaComando {
        exito: true,
        codigo: Some(0),
        stdout: String::new(),
        stderr: String::new(),
    }
}

const MANIFIESTO_CARGO: &str = "[package]\nname = \"app-prueba\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

fn crear_lock_cargo_ajeno(repo: &RepoTemporal) -> String {
    repo.escribir("Cargo.toml", MANIFIESTO_CARGO);
    repo.escribir("src/lib.rs", "");
    let salida = Command::new("cargo")
        .args(["generate-lockfile", "--offline"])
        .current_dir(&repo.ruta)
        .output()
        .unwrap();
    assert!(salida.status.success(), "{}", String::from_utf8_lossy(&salida.stderr));
    let lock = fs::read_to_string(repo.ruta.join("Cargo.lock")).unwrap();
    repo.escribir("Cargo.lock", &format!("{lock}# Comentario ajeno\n"));
    repo.confirmar_todo("lock creado fuera de Quimera");
    lock
}

fn comprobar_lock_cargo_regenerado(repo: &RepoTemporal, lock: &str) {
    assert_eq!(fs::read_to_string(repo.ruta.join("Cargo.lock")).unwrap(), lock);
    assert_eq!(git(&repo.ruta, &["show", "HEAD:Cargo.lock"]), lock.trim_end());
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn cargo_lock_ajeno_se_regenera_y_la_segunda_instalacion_no_cambia_head() {
    let repo = RepoTemporal::nuevo("cargo-lock-ajeno");
    let lock = crear_lock_cargo_ajeno(&repo);
    let opciones = OpcionesInstalacion::default();

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    assert!(plan.pasos[0].comando.ends_with("cargo fetch --locked"));
    let resultado = instalar(&repo.ruta, &plan, &opciones).unwrap();
    let commit = resultado.commit.unwrap();
    comprobar_lock_cargo_regenerado(&repo, &lock);

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let resultado = instalar(&repo.ruta, &plan, &opciones).unwrap();
    assert!(resultado.commit.is_none());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit);
    comprobar_lock_cargo_regenerado(&repo, &lock);
}

#[test]
fn cargo_lock_ajeno_se_regenera_al_instalar_proyecto_sin_dependencias_nuevas() {
    let repo = RepoTemporal::nuevo("proyecto-cargo-lock-ajeno");
    let lock = crear_lock_cargo_ajeno(&repo);
    let cargo = ProyectoCargo::desde_fases([["src/lib.rs"]]);
    let opciones = OpcionesInstalacion::default();

    let resultado = instalar_proyecto_con_cargo(&repo.ruta, &[], Some(&cargo), &opciones)
        .unwrap()
        .unwrap();
    assert!(resultado.commit.is_some());
    comprobar_lock_cargo_regenerado(&repo, &lock);
}

#[test]
fn cargo_lock_ajeno_solo_cambia_el_comando_de_su_carpeta_y_ecosistema() {
    let repo = RepoTemporal::nuevo("cargo-lock-por-paso");
    for carpeta in ["propio", "x --locked"] {
        repo.escribir(&format!("{carpeta}/Cargo.toml"), MANIFIESTO_CARGO);
        repo.escribir(&format!("{carpeta}/src/lib.rs"), "");
    }
    repo.escribir("propio/Cargo.lock", "# lock propio\n");
    let propio = repo.confirmar_todo(MENSAJE_COMMIT);
    git(&repo.ruta, &["update-ref", "refs/quimera/dependencias", &propio]);
    repo.escribir("x --locked/Cargo.lock", "# lock ajeno\n");
    repo.escribir("propio/go.mod", "module ejemplo.local/prueba\n");
    repo.escribir("propio/go.sum", "# sum ajeno\n");
    repo.confirmar_todo("locks creados fuera de Quimera");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    assert_eq!(plan.pasos.len(), 3);
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |c: &ComandoInstalacion| {
            match (c.ecosistema.as_str(), c.carpeta.as_str()) {
                ("Cargo", "propio") => {
                    assert_eq!(
                        c.comando,
                        r#"cd './propio' && CARGO_HOME="$PWD/.quimera-deps/cargo" cargo fetch --locked"#,
                    );
                    assert_eq!(fs::read_to_string(c.repo.join("propio/Cargo.lock")).unwrap(), "# lock propio\n");
                }
                ("Go", "propio") => {
                    assert!(c.comando.ends_with("go mod download all"));
                    assert!(!c.repo.join("propio/go.sum").exists());
                    fs::write(c.repo.join("propio/go.sum"), "# sum regenerado\n").unwrap();
                }
                ("Cargo", "x --locked") => {
                    assert_eq!(c.comando, "cd './x --locked' && cargo fetch");
                    assert!(!c.repo.join("x --locked/Cargo.lock").exists());
                    fs::write(c.repo.join("x --locked/Cargo.lock"), "# lock regenerado\n").unwrap();
                }
                _ => panic!("Paso inesperado: {} en {}", c.ecosistema, c.carpeta),
            }
            Ok(exito())
        },
    });
    instalar(&repo.ruta, &plan, &opciones).unwrap();
}

#[test]
fn cargo_lock_ajeno_se_restaura_si_falla_la_regeneracion() {
    let repo = RepoTemporal::nuevo("cargo-lock-restaurado");
    crear_lock_cargo_ajeno(&repo);
    let ruta = repo.ruta.join("Cargo.lock");
    let lock_ajeno = fs::read(&ruta).unwrap();
    repo.escribir(
        "Cargo.toml",
        &format!("{MANIFIESTO_CARGO}\n[dependencies]\nfalla = {{ path = \"inexistente\" }}\n"),
    );
    let head = repo.confirmar_todo("dependencia local ausente");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let error = instalar(&repo.ruta, &plan, &OpcionesInstalacion::default()).unwrap_err();
    assert!(error.contains("Falló la instalación de Cargo") && error.contains("inexistente"), "{error}");
    assert_eq!(fs::read(ruta).unwrap(), lock_ajeno);
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head);
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn plan_instala_manifiesto_y_lock_en_un_commit_y_rechaza_paquetes_antes_de_escribir() {
    let repo = RepoTemporal::nuevo("plan-transaccion");
    repo.escribir("README.md", "Mini Tickets");
    repo.confirmar_todo("base");
    let dep = instalador_rs::Dependencia { nombre: "react".into(), version: "^19.0.0".into(), desarrollo: false, ecosistema: String::new() };
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado { accion: |c: &ComandoInstalacion| {
        assert!(fs::read_to_string(c.repo.join("package.json")).unwrap().contains("react"));
        fs::write(c.repo.join("bun.lock"), "resuelto por gestor").unwrap();
        Ok(exito())
    }});
    let res = instalador_rs::instalar_proyecto(&repo.ruta, &[dep], &opciones).unwrap().unwrap();
    assert!(res.commit.is_some());
    let archivos = git(&repo.ruta, &["show", "--format=", "--name-only", "HEAD"]);
    assert!(archivos.contains("package.json") && archivos.contains("bun.lock"));
    let head = git(&repo.ruta, &["rev-parse", "HEAD"]);
    let invalida = instalador_rs::Dependencia { nombre:"zod".into(), version:"git+https://invalido".into(), desarrollo:false, ecosistema: String::new() };
    assert!(instalador_rs::instalar_proyecto(&repo.ruta, &[invalida], &opciones).is_err());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head);
}

#[test]
fn lock_ajeno_se_elimina_antes_de_resolver_y_lock_propio_se_conserva() {
    let repo = RepoTemporal::nuevo("procedencia-lock");
    repo.escribir("package.json", "{\"name\":\"procedencia\"}");
    repo.escribir("bun.lock", "contenido ajeno");
    repo.confirmar_todo("lock no confiable");
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado { accion: |c: &ComandoInstalacion| {
        assert!(!c.repo.join("bun.lock").exists(), "No debe consumir un lock ajeno");
        fs::write(c.repo.join("bun.lock"), "resuelto seguro").unwrap();
        Ok(exito())
    }});
    instalar(&repo.ruta, &planificar(&repo.ruta).unwrap().unwrap(), &opciones).unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado { accion: |c: &ComandoInstalacion| {
        assert_eq!(fs::read_to_string(c.repo.join("bun.lock")).unwrap(), "resuelto seguro");
        Ok(exito())
    }});
    instalar(&repo.ruta, &planificar(&repo.ruta).unwrap().unwrap(), &opciones).unwrap();
    repo.escribir("bun.lock", "lock manipulado");
    repo.confirmar_todo("edición fuera del instalador");
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado { accion: |c: &ComandoInstalacion| {
        assert!(!c.repo.join("bun.lock").exists());
        fs::write(c.repo.join("bun.lock"), "resuelto otra vez").unwrap();
        Ok(exito())
    }});
    instalar(&repo.ruta, &planificar(&repo.ruta).unwrap().unwrap(), &opciones).unwrap();
}

#[test]
fn app_bun_nueva_crea_commit_solo_con_bun_lock_y_no_toca_gitignore() {
    let repo = RepoTemporal::nuevo("bun-simulado");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    repo.escribir(".gitignore", "dist/\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta)
        .unwrap()
        .expect("debe detectar plan Bun");
    assert_eq!(plan.pasos.len(), 1);
    assert_eq!(plan.pasos[0].ecosistema, "Bun");
    assert!(plan.pasos[0].comando.contains("--ignore-scripts"));
    assert!(plan.lockfiles_permitidos.contains(&"bun.lock".to_owned()));

    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            fs::write(cmd.repo.join("bun.lock"), "{\n  \"lockfileVersion\": 1\n}\n")
                .map_err(|e| e.to_string())?;
            fs::create_dir_all(cmd.repo.join("node_modules/pkg")).map_err(|e| e.to_string())?;
            fs::write(cmd.repo.join("node_modules/pkg/index.js"), "export {};\n")
                .map_err(|e| e.to_string())?;
            fs::create_dir_all(cmd.repo.join(".quimera-deps/bun")).map_err(|e| e.to_string())?;
            fs::write(cmd.repo.join(".quimera-deps/bun/cache.txt"), "ok\n")
                .map_err(|e| e.to_string())?;
            Ok(exito())
        },
    });

    let resultado = instalar(&repo.ruta, &plan, &opciones).unwrap();
    let commit = resultado.commit.expect("debe crear commit de lockfile");
    assert_ne!(commit, head_antes);
    assert_eq!(resultado.lockfiles, vec!["bun.lock".to_owned()]);

    // Mensaje y archivos del commit
    assert_eq!(
        git(&repo.ruta, &["show", "-s", "--format=%s", &commit]),
        MENSAJE_COMMIT
    );
    assert_eq!(
        git(&repo.ruta, &["diff", "--name-only", &head_antes, &commit]),
        "bun.lock"
    );

    // .gitignore intacto
    assert_eq!(
        fs::read_to_string(repo.ruta.join(".gitignore")).unwrap(),
        "dist/\n"
    );

    // .git/info/exclude contiene node_modules/ y .quimera-deps/
    let exclude = fs::read_to_string(repo.ruta.join(".git/info/exclude")).unwrap();
    assert!(exclude.lines().any(|l| l == "node_modules/"));
    assert!(exclude.lines().any(|l| l == ".quimera-deps/"));

    // Árbol limpio tras el commit
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn ejecutor_que_cambia_archivo_ajeno_falla_y_revierte_el_repo() {
    let repo = RepoTemporal::nuevo("archivo-ajeno");
    let pkg_original = "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n";
    repo.escribir("package.json", pkg_original);
    repo.escribir("src/app.ts", "export const ok = true;\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            // Crea lockfile válido, modifica archivo rastreado y crea uno ajeno
            fs::write(cmd.repo.join("bun.lock"), "{}\n").map_err(|e| e.to_string())?;
            fs::write(cmd.repo.join("src/app.ts"), "export const ok = false;\n")
                .map_err(|e| e.to_string())?;
            fs::write(cmd.repo.join("intruso.txt"), "no autorizado\n")
                .map_err(|e| e.to_string())?;
            Ok(exito())
        },
    });

    let err = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert!(err.contains("intruso.txt") || err.contains("src/app.ts"));

    // El repo quedó exactamente igual que antes
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
    assert_eq!(
        fs::read_to_string(repo.ruta.join("src/app.ts")).unwrap(),
        "export const ok = true;\n"
    );
    assert!(!repo.ruta.join("intruso.txt").exists());
    assert!(!repo.ruta.join("bun.lock").exists());
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn sin_manifiestos_planificar_devuelve_none_y_nada_cambia() {
    let repo = RepoTemporal::nuevo("sin-manifiesto");
    repo.escribir("README.md", "# Solo texto\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap();
    assert!(plan.is_none());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn segunda_instalacion_sin_cambios_no_crea_commit() {
    let repo = RepoTemporal::nuevo("segunda-instalacion");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            fs::write(cmd.repo.join("bun.lock"), "{\n  \"lockfileVersion\": 1\n}\n")
                .map_err(|e| e.to_string())?;
            Ok(exito())
        },
    });

    let primero = instalar(&repo.ruta, &plan, &opciones).unwrap();
    let commit_primero = primero.commit.expect("primera corrida debe confirmar");

    let segundo = instalar(&repo.ruta, &plan, &opciones).unwrap();
    assert!(segundo.commit.is_none());
    assert!(segundo.lockfiles.is_empty());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit_primero);
}

#[test]
fn instalacion_real_con_bun_sin_dependencias() {
    let bun_disponible = Command::new("bun")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !bun_disponible {
        eprintln!("SALTADA: `bun` no está disponible en PATH.");
        return;
    }

    let repo = RepoTemporal::nuevo("bun-real");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-sin-deps\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    repo.escribir(".gitignore", "dist/\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta)
        .unwrap()
        .expect("debe detectar Bun");
    assert_eq!(plan.pasos[0].ecosistema, "Bun");
    assert!(plan.pasos[0].comando.contains("--ignore-scripts"));

    let resultado = instalar(&repo.ruta, &plan, &OpcionesInstalacion::default()).unwrap();

    // .gitignore intacto e info/exclude actualizado
    assert_eq!(
        fs::read_to_string(repo.ruta.join(".gitignore")).unwrap(),
        "dist/\n"
    );
    let exclude = fs::read_to_string(repo.ruta.join(".git/info/exclude")).unwrap();
    assert!(exclude.lines().any(|l| l == "node_modules/"));
    assert!(exclude.lines().any(|l| l == ".quimera-deps/"));
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());

    // Si bun creó bun.lock, el commit solo incluye lockfiles del catálogo
    if let Some(commit) = resultado.commit {
        assert_ne!(commit, head_antes);
        assert_eq!(
            git(&repo.ruta, &["show", "-s", "--format=%s", &commit]),
            MENSAJE_COMMIT
        );
        for archivo in &resultado.lockfiles {
            assert!(plan.lockfiles_permitidos.contains(archivo));
        }
    }
}

#[test]
fn archivo_nuevo_agregado_al_indice_falla_y_revierte_el_repo() {
    let repo = RepoTemporal::nuevo("archivo-agregado-indice");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    repo.escribir("src/app.ts", "export const ok = true;\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            // Archivo nuevo en estado `A `
            fs::write(cmd.repo.join("extra.txt"), "ajeno en indice\n")
                .map_err(|e| e.to_string())?;
            git(&cmd.repo, &["add", "extra.txt"]);

            // Archivo nuevo en estado `AM`
            fs::write(cmd.repo.join("extra_am.txt"), "v1\n").map_err(|e| e.to_string())?;
            git(&cmd.repo, &["add", "extra_am.txt"]);
            fs::write(cmd.repo.join("extra_am.txt"), "v2\n").map_err(|e| e.to_string())?;

            // Archivo rastreado modificado también
            fs::write(cmd.repo.join("src/app.ts"), "export const ok = false;\n")
                .map_err(|e| e.to_string())?;
            Ok(exito())
        },
    });

    let err = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert!(err.contains("extra.txt"));

    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
    assert!(!repo.ruta.join("extra.txt").exists());
    assert!(!repo.ruta.join("extra_am.txt").exists());
    assert_eq!(
        fs::read_to_string(repo.ruta.join("src/app.ts")).unwrap(),
        "export const ok = true;\n"
    );
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn ejecutor_que_hace_commit_falla_y_vuelve_al_head_inicial() {
    let repo = RepoTemporal::nuevo("ejecutor-commit");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    repo.escribir("src/app.ts", "export const ok = true;\n");
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            fs::write(cmd.repo.join("comprometido.txt"), "no autorizado\n")
                .map_err(|e| e.to_string())?;
            fs::write(cmd.repo.join("src/app.ts"), "export const ok = false;\n")
                .map_err(|e| e.to_string())?;
            git(&cmd.repo, &["add", "-A"]);
            git(&cmd.repo, &["commit", "--no-verify", "-m", "commit intruso"]);
            Ok(exito())
        },
    });

    let err = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert!(err.contains("HEAD"));

    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
    assert_eq!(
        git(&repo.ruta, &["symbolic-ref", "--quiet", "HEAD"]),
        "refs/heads/main"
    );
    assert!(!repo.ruta.join("comprometido.txt").exists());
    assert_eq!(
        fs::read_to_string(repo.ruta.join("src/app.ts")).unwrap(),
        "export const ok = true;\n"
    );
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn ejecutor_que_cambia_de_rama_falla_y_restaura_rama_y_head() {
    let repo = RepoTemporal::nuevo("ejecutor-cambia-rama");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    let head_antes = repo.confirmar_todo("inicial");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            git(&cmd.repo, &["checkout", "-b", "rama-intrusa"]);
            fs::write(cmd.repo.join("en_otra_rama.txt"), "intruso\n")
                .map_err(|e| e.to_string())?;
            git(&cmd.repo, &["add", "en_otra_rama.txt"]);
            git(&cmd.repo, &["commit", "--no-verify", "-m", "en otra rama"]);
            Ok(exito())
        },
    });

    let err = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert!(err.contains("HEAD") || err.contains("rama"));

    assert_eq!(
        git(&repo.ruta, &["symbolic-ref", "--quiet", "HEAD"]),
        "refs/heads/main"
    );
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
    assert!(!repo.ruta.join("en_otra_rama.txt").exists());
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

#[test]
fn comando_sin_bandera_de_no_scripts_es_rechazado() {
    let repo = RepoTemporal::nuevo("sin-bandera-scripts");
    repo.escribir(
        "package.json",
        "{\n  \"name\": \"app-prueba\",\n  \"version\": \"0.1.0\"\n}\n",
    );
    let head_antes = repo.confirmar_todo("inicial");

    let mut plan = planificar(&repo.ruta).unwrap().unwrap();
    plan.pasos[0].comando = "bun install".to_owned();

    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |_cmd: &ComandoInstalacion| Ok(exito()),
    });

    let err = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert!(err.contains("scripts"));
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head_antes);
}

fn comprobar_conversion_lock(
    repo: &RepoTemporal,
    head_antes: &str,
    plan: &instalador_rs::PlanInstalacion,
    opciones: &OpcionesInstalacion,
    anterior: &str,
    nuevo: &str,
) {
    let estado_nuevo = if repo.ruta.join(nuevo).exists() {
        "M"
    } else {
        "A"
    };
    let resultado = instalar(&repo.ruta, plan, opciones).unwrap();
    let commit = resultado.commit.unwrap();
    assert_eq!(resultado.lockfiles, [nuevo]);
    let diff = git(
        &repo.ruta,
        &["diff", "--no-renames", "--name-status", head_antes, &commit],
    );
    let mut cambios: Vec<_> = diff.lines().collect();
    cambios.sort_unstable();
    let mut esperados = [format!("{estado_nuevo}\t{nuevo}"), format!("D\t{anterior}")];
    esperados.sort_unstable();
    assert_eq!(cambios, esperados);
    assert!(!repo.ruta.join(anterior).exists());
    assert!(!fs::read(repo.ruta.join(nuevo)).unwrap().is_empty());
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let segunda = instalar(&repo.ruta, &plan, opciones).unwrap();
    assert!(segunda.commit.is_none());
    assert!(segunda.lockfiles.is_empty());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit);
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

fn opciones_conversion_simulada(
    gestor: &'static str,
    anterior: &'static str,
    nuevo: &'static str,
) -> OpcionesInstalacion {
    OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: move |cmd: &ComandoInstalacion| {
            assert_eq!(cmd.ecosistema, gestor);
            assert!(!cmd.repo.join(anterior).exists());
            fs::write(cmd.repo.join(nuevo), "lock regenerado\n").unwrap();
            Ok(exito())
        },
    })
    .verificar_faltantes(false)
}

#[test]
fn bun_reemplaza_lock_binario_ajeno_por_lock_de_texto() {
    let repo = RepoTemporal::nuevo("bun-cambia-lock");
    repo.escribir("app/package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("app/bun.lockb", "lock binario ajeno");
    let head = repo.confirmar_todo("lock ajeno");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = opciones_conversion_simulada("Bun", "app/bun.lockb", "app/bun.lock");
    comprobar_conversion_lock(
        &repo,
        &head,
        &plan,
        &opciones,
        "app/bun.lockb",
        "app/bun.lock",
    );
}

#[test]
fn bun_borra_un_lock_binario_ignorado_recreado_tras_el_reemplazo() {
    let repo = RepoTemporal::nuevo("bun-lock-binario-recreado");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir(".gitignore", "/bun.lockb\n");
    repo.escribir("bun.lockb", "lock binario ajeno");
    git(&repo.ruta, &["add", "-f", "--", "bun.lockb"]);
    let inicial = repo.confirmar_todo("lock binario ajeno e ignorado");

    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let conversion = opciones_conversion_simulada("Bun", "bun.lockb", "bun.lock");
    let primero = instalar(&repo.ruta, &plan, &conversion).unwrap();
    let commit = primero.commit.unwrap();
    assert_eq!(primero.lockfiles, ["bun.lock"]);
    assert_eq!(
        git(
            &repo.ruta,
            &["diff", "--name-status", &inicial, &commit, "--", "bun.lockb"],
        ),
        "D\tbun.lockb"
    );
    assert!(!repo.ruta.join("bun.lockb").exists());

    repo.escribir("bun.lockb", "lock binario recreado");
    assert_eq!(git(&repo.ruta, &["check-ignore", "bun.lockb"]), "bun.lockb");
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            assert_eq!(cmd.ecosistema, "Bun");
            assert!(!cmd.repo.join("bun.lockb").exists());
            assert_eq!(
                fs::read_to_string(cmd.repo.join("bun.lock")).unwrap(),
                "lock regenerado\n"
            );
            Ok(exito())
        },
    })
    .verificar_faltantes(false);
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    instalar(&repo.ruta, &plan, &opciones).unwrap();
    assert!(!repo.ruta.join("bun.lockb").exists());
    assert_eq!(
        fs::read_to_string(repo.ruta.join("bun.lock")).unwrap(),
        "lock regenerado\n"
    );

    let head = git(&repo.ruta, &["rev-parse", "HEAD"]);
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let tercero = instalar(&repo.ruta, &plan, &opciones).unwrap();
    assert!(tercero.commit.is_none());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head);
}

#[test]
fn npm_reemplaza_shrinkwrap_ajeno_por_package_lock() {
    let repo = RepoTemporal::nuevo("npm-cambia-lock");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("npm-shrinkwrap.json", r#"{"lockfileVersion":3}"#);
    repo.escribir("package-lock.json", r#"{"lockfileVersion":2}"#);
    let head = repo.confirmar_todo("lockfiles ajenos");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    assert_eq!(plan.pasos.len(), 1);
    assert_eq!(plan.pasos[0].ecosistema, "npm");
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            assert_eq!(cmd.ecosistema, "npm");
            assert!(!cmd.repo.join("npm-shrinkwrap.json").exists());
            let package_lock = cmd.repo.join("package-lock.json");
            let regenerado = r#"{"name":"app-prueba","lockfileVersion":3,"packages":{}}"#;
            if package_lock.exists() {
                assert_eq!(fs::read_to_string(&package_lock).unwrap(), regenerado);
            }
            fs::write(package_lock, regenerado).unwrap();
            Ok(exito())
        },
    })
    .verificar_faltantes(false);
    comprobar_conversion_lock(
        &repo,
        &head,
        &plan,
        &opciones,
        "npm-shrinkwrap.json",
        "package-lock.json",
    );
}

#[test]
fn bun_real_reemplaza_lock_binario_con_dependencia_local() {
    let bun_disponible = Command::new("bun")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !bun_disponible {
        eprintln!("SALTADA: `bun` no está disponible en PATH.");
        return;
    }

    let repo = RepoTemporal::nuevo("bun-cambia-lock-real");
    repo.escribir(
        "package.json",
        r#"{"name":"app-prueba","dependencies":{"paquete-local":"file:./paquete"}}"#,
    );
    repo.escribir(
        "paquete/package.json",
        r#"{"name":"paquete-local","version":"1.0.0"}"#,
    );
    fs::write(repo.ruta.join("bun.lockb"), b"lock binario ajeno\0\xff").unwrap();
    let head = repo.confirmar_todo("lock ajeno");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    comprobar_conversion_lock(
        &repo,
        &head,
        &plan,
        &OpcionesInstalacion::default(),
        "bun.lockb",
        "bun.lock",
    );
    let lock = fs::read_to_string(repo.ruta.join("bun.lock")).unwrap();
    assert!(lock.contains("file:./paquete") && lock.contains("paquete-local"));
}

#[test]
fn bun_acepta_como_reemplazo_un_lock_propio_sin_cambios() {
    let repo = RepoTemporal::nuevo("bun-reemplazo-versionado");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("bun.lock", "lock propio\n");
    let propio = repo.confirmar_todo(MENSAJE_COMMIT);
    git(
        &repo.ruta,
        &["update-ref", "refs/quimera/dependencias", &propio],
    );
    repo.escribir("bun.lockb", "lock ajeno");
    let head = repo.confirmar_todo("lock ajeno");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            assert!(!cmd.repo.join("bun.lockb").exists());
            assert_eq!(
                fs::read(cmd.repo.join("bun.lock")).unwrap(),
                b"lock propio\n"
            );
            Ok(exito())
        },
    })
    .verificar_faltantes(false);

    let resultado = instalar(&repo.ruta, &plan, &opciones).unwrap();
    let commit = resultado.commit.unwrap();
    assert!(resultado.lockfiles.is_empty());
    assert_eq!(
        git(&repo.ruta, &["diff", "--name-status", &head, &commit]),
        "D\tbun.lockb"
    );
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
}

fn comprobar_rechazo_conversion(
    repo: &RepoTemporal,
    head: &str,
    accion: impl Fn(&ComandoInstalacion) -> Result<SalidaComando, String> + Send + Sync + 'static,
) {
    let archivos = git(&repo.ruta, &["ls-files"]);
    let originales: Vec<_> = archivos
        .lines()
        .map(|ruta| {
            let bytes = fs::read(repo.ruta.join(ruta)).unwrap();
            (ruta, bytes)
        })
        .collect();
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones =
        OpcionesInstalacion::con_ejecutor(EjecutorSimulado { accion }).verificar_faltantes(false);

    let error = instalar(&repo.ruta, &plan, &opciones).unwrap_err();
    assert_eq!(
        error,
        "La instalación modificó archivos fuera del catálogo de lockfiles y fue revertida: bun.lockb"
    );
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head);
    assert!(git(&repo.ruta, &["status", "--porcelain"]).is_empty());
    assert!(git(&repo.ruta, &["ls-files", "--others"]).is_empty());
    for (ruta, bytes) in originales {
        assert_eq!(fs::read(repo.ruta.join(ruta)).unwrap(), bytes, "{ruta}");
    }
}

#[test]
fn bun_rechaza_reemplazo_ausente_vacio_en_otra_carpeta_o_ignorado() {
    for (nombre, reemplazo) in [
        ("ausente", None),
        ("vacio", Some(("bun.lock", ""))),
        (
            "otra-carpeta",
            Some(("otra/bun.lock", "lock de otra carpeta")),
        ),
        ("ignorado", Some(("bun.lock", "lock ignorado"))),
    ] {
        let repo = RepoTemporal::nuevo(nombre);
        repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
        fs::write(repo.ruta.join("bun.lockb"), b"lock ajeno\0\xff").unwrap();
        if nombre == "otra-carpeta" {
            repo.escribir("otra/package.json", r#"{"name":"otra-app"}"#);
        }
        if nombre == "ignorado" {
            repo.escribir(".gitignore", "/bun.lock\n");
        }
        let head = repo.confirmar_todo("lock ajeno");
        comprobar_rechazo_conversion(&repo, &head, move |cmd| {
            assert!(!cmd.repo.join("bun.lockb").exists());
            if let Some((ruta, contenido)) = reemplazo {
                fs::write(cmd.repo.join(ruta), contenido).unwrap();
            }
            Ok(exito())
        });
    }
}

#[test]
fn bun_rechaza_la_eliminacion_de_un_lock_propio_aunque_haya_reemplazo() {
    let repo = RepoTemporal::nuevo("bun-elimina-lock-propio");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    fs::write(repo.ruta.join("bun.lockb"), b"lock propio\0\xff").unwrap();
    let head = repo.confirmar_todo(MENSAJE_COMMIT);
    git(
        &repo.ruta,
        &["update-ref", "refs/quimera/dependencias", &head],
    );

    comprobar_rechazo_conversion(&repo, &head, |cmd| {
        fs::remove_file(cmd.repo.join("bun.lockb")).unwrap();
        fs::write(cmd.repo.join("bun.lock"), "lock regenerado").unwrap();
        Ok(exito())
    });
}

fn refs_quimera(repo: &RepoTemporal) -> String {
    git(&repo.ruta, &["for-each-ref", "refs/quimera/"])
}

fn bun_simulado(regenerar: bool) -> OpcionesInstalacion {
    OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: move |cmd: &ComandoInstalacion| {
            let lock = cmd.repo.join("bun.lock");
            if regenerar {
                assert!(!lock.exists());
                fs::write(lock, "lock resuelto\n").unwrap();
            } else {
                assert_eq!(fs::read_to_string(lock).unwrap(), "lock resuelto\n");
            }
            Ok(exito())
        },
    })
}

#[test]
fn lock_ajeno_regenerado_identico_se_conserva_hasta_que_otro_commit_lo_toque() {
    let repo = RepoTemporal::nuevo("lock-identico");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("bun.lock", "lock resuelto\n");
    let inicial = repo.confirmar_todo("lock ajeno");
    let plan = planificar(&repo.ruta).unwrap().unwrap();

    let primero = instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap();
    let commit = primero.commit.unwrap();
    assert_ne!(commit, inicial);
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD^"]), inicial);
    assert!(git(&repo.ruta, &["diff-tree", "--no-commit-id", "--name-only", "-r", "HEAD"]).is_empty());
    assert_eq!(git(&repo.ruta, &["rev-parse", "refs/quimera/dependencias"]), commit);
    assert_eq!(git(&repo.ruta, &["cat-file", "-t", "refs/quimera/locks"]), "blob");
    let refs = refs_quimera(&repo);

    for _ in 0..2 {
        assert!(instalar(&repo.ruta, &plan, &bun_simulado(false)).unwrap().commit.is_none());
        assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit);
        assert_eq!(refs_quimera(&repo), refs);
    }

    repo.escribir("bun.lock", "edición ajena\n");
    repo.confirmar_todo("otra persona editó el lock");
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap().commit.is_some());

    repo.escribir("bun.lock", "segunda edición ajena\n");
    repo.confirmar_todo("otra persona volvió a editar el lock");
    repo.escribir("bun.lock", "lock resuelto\n");
    repo.confirmar_todo("otra persona restauró el contenido anterior");
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap().commit.is_some());
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(false)).unwrap().commit.is_none());
}

#[test]
fn lock_ignorado_se_conserva_hasta_que_cambie_su_contenido() {
    let repo = RepoTemporal::nuevo("lock-ignorado");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir(".gitignore", "/bun.lock\n");
    repo.escribir("bun.lock", "lock resuelto\n");
    repo.confirmar_todo("proyecto que ignora el lock");
    let plan = planificar(&repo.ruta).unwrap().unwrap();

    let primero = instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap();
    let commit = primero.commit.unwrap();
    let refs = refs_quimera(&repo);
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(false)).unwrap().commit.is_none());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit);
    assert_eq!(refs_quimera(&repo), refs);

    repo.escribir("bun.lock", "edición sin commit\n");
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap().commit.is_some());
    assert!(instalar(&repo.ruta, &plan, &bun_simulado(false)).unwrap().commit.is_none());
}

#[test]
fn cada_lock_conserva_su_procedencia_si_solo_el_otro_cambia() {
    let repo = RepoTemporal::nuevo("locks-independientes");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("bun.lock", "lock resuelto\n");
    repo.escribir("rust/Cargo.toml", MANIFIESTO_CARGO);
    repo.escribir("rust/src/lib.rs", "");
    repo.escribir("rust/Cargo.lock", "lock ajeno\n");
    repo.confirmar_todo("locks ajenos");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    assert_eq!(plan.pasos.len(), 2);

    let instalar_locks = |regenerar_bun: bool, regenerar_cargo: bool| {
        let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
            accion: move |cmd: &ComandoInstalacion| {
                let (ruta, regenerar) = match cmd.ecosistema.as_str() {
                    "Bun" => ("bun.lock", regenerar_bun),
                    "Cargo" => ("rust/Cargo.lock", regenerar_cargo),
                    otro => panic!("Gestor inesperado: {otro}"),
                };
                let lock = cmd.repo.join(ruta);
                if regenerar {
                    assert!(!lock.exists(), "{ruta}");
                    fs::write(lock, "lock resuelto\n").unwrap();
                } else {
                    assert_eq!(fs::read_to_string(lock).unwrap(), "lock resuelto\n", "{ruta}");
                }
                Ok(exito())
            },
        });
        instalar(&repo.ruta, &plan, &opciones).unwrap()
    };
    let primero = instalar_locks(true, true);
    assert!(primero.commit.is_some());
    assert_eq!(primero.lockfiles, ["rust/Cargo.lock"]);
    assert!(instalar_locks(false, false).commit.is_none());

    repo.escribir("bun.lock", "edición ajena\n");
    repo.confirmar_todo("otra persona editó solo el lock de Bun");
    let regenerado = instalar_locks(true, false);
    assert!(regenerado.commit.is_some());
    assert_eq!(regenerado.lockfiles, ["bun.lock"]);
    assert!(instalar_locks(false, false).commit.is_none());
}

#[test]
fn cargo_real_con_lock_ajeno_identico_solo_crea_un_commit() {
    let repo = RepoTemporal::nuevo("cargo-lock-identico");
    let lock = crear_lock_cargo_ajeno(&repo);
    repo.escribir("Cargo.lock", &lock);
    let inicial = repo.confirmar_todo("lock idéntico al que genera Cargo");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    let opciones = OpcionesInstalacion::default();

    let primero = instalar(&repo.ruta, &plan, &opciones).unwrap();
    let commit = primero.commit.unwrap();
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD^"]), inicial);
    assert!(primero.lockfiles.is_empty());
    comprobar_lock_cargo_regenerado(&repo, &lock);

    let refs = refs_quimera(&repo);
    assert!(instalar(&repo.ruta, &plan, &opciones).unwrap().commit.is_none());
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), commit);
    assert_eq!(refs_quimera(&repo), refs);
}

#[test]
fn una_instalacion_revertida_no_actualiza_el_registro_de_locks() {
    let repo = RepoTemporal::nuevo("registro-lock-fallo");
    repo.escribir("package.json", r#"{"name":"app-prueba"}"#);
    repo.escribir("bun.lock", "lock resuelto\n");
    repo.confirmar_todo("lock ajeno");
    let plan = planificar(&repo.ruta).unwrap().unwrap();
    instalar(&repo.ruta, &plan, &bun_simulado(true)).unwrap();
    let registro = git(&repo.ruta, &["rev-parse", "refs/quimera/locks"]);

    repo.escribir("bun.lock", "edición ajena\n");
    let head = repo.confirmar_todo("lock editado");
    let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
        accion: |cmd: &ComandoInstalacion| {
            let lock = cmd.repo.join("bun.lock");
            assert!(!lock.exists());
            fs::write(lock, "lock resuelto\n").unwrap();
            fs::write(cmd.repo.join("archivo-ajeno"), "fuera del catálogo").unwrap();
            Ok(exito())
        },
    });
    assert!(instalar(&repo.ruta, &plan, &opciones).unwrap_err().contains("fue revertida"));
    assert_eq!(git(&repo.ruta, &["rev-parse", "refs/quimera/locks"]), registro);
    assert_eq!(git(&repo.ruta, &["rev-parse", "HEAD"]), head);
    assert_eq!(fs::read_to_string(repo.ruta.join("bun.lock")).unwrap(), "edición ajena\n");
    assert!(!repo.ruta.join("archivo-ajeno").exists());
}

#[test]
fn cargo_ajeno_usado_como_base_sin_cambios_no_se_registra() {
    for ignorado in [false, true] {
        let repo = RepoTemporal::nuevo("cargo-base-ajena");
        repo.escribir("Cargo.toml", MANIFIESTO_CARGO);
        repo.escribir("src/lib.rs", "");
        if ignorado {
            repo.escribir(".gitignore", "/Cargo.lock\n");
        }
        repo.escribir("Cargo.lock", "lock ajeno\n");
        repo.confirmar_todo("proyecto con lock ajeno");
        let cargo = ProyectoCargo::desde_fases([["src/lib.rs"]]);
        let dep = instalador_rs::Dependencia {
            nombre: "itoa".into(),
            version: "1".into(),
            desarrollo: false,
            ecosistema: "cargo".into(),
        };
        let opciones = OpcionesInstalacion::con_ejecutor(EjecutorSimulado {
            accion: |cmd: &ComandoInstalacion| {
                assert_eq!(fs::read_to_string(cmd.repo.join("Cargo.lock")).unwrap(), "lock ajeno\n");
                if cmd.comando.starts_with("cargo add ") {
                    fs::write(
                        cmd.repo.join("Cargo.toml"),
                        format!("{MANIFIESTO_CARGO}\n[dependencies]\nitoa = \"1\"\n"),
                    )
                    .unwrap();
                } else {
                    assert_eq!(cmd.comando, "cargo fetch");
                }
                Ok(exito())
            },
        });

        let resultado = instalar_proyecto_con_cargo(&repo.ruta, &[dep], Some(&cargo), &opciones)
            .unwrap()
            .unwrap();
        assert!(resultado.commit.is_some());
        assert!(git(&repo.ruta, &["for-each-ref", "refs/quimera/locks"]).is_empty());
    }
}
