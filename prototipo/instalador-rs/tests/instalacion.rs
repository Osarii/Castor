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
