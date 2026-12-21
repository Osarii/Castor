//! Protección privada de procesos y capacidades efectivas por proveedor.
use crate::agents::{ConfigAgentes, CLAUDE_TMPDIR};
use crate::isolation::{ModoAislamiento, SolicitudAislada};
use crate::permisos::ModoPermisos;
use std::path::PathBuf;
use std::sync::{Arc, atomic::AtomicBool};
use crate::isolation::{Aislamiento, SalidaAislada, CanalSalida};

pub(crate) fn envolver(aislamiento: Arc<dyn Aislamiento>, cfg: ConfigAgentes, modo: Option<ModoPermisos>, claves_pruebas: Vec<String>) -> Arc<dyn Aislamiento> {
    if matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio)) || (cfg!(target_os = "macos") && modo.is_some()) {
        Arc::new(Proteccion { aislamiento, cfg, modo, claves_pruebas })
    } else { aislamiento }
}

struct Proteccion { aislamiento: Arc<dyn Aislamiento>, cfg: ConfigAgentes, modo: Option<ModoPermisos>, claves_pruebas: Vec<String> }
impl Proteccion {
    fn solicitud(&self, sol: &SolicitudAislada) -> Result<(SolicitudAislada, Option<Temporal>), String> {
        let mut sol = sol.clone();
        let agente = if sol.programa == self.cfg.claude_bin { "claude" }
            else if sol.programa == self.cfg.codex_bin { "codex" }
            else if sol.programa == self.cfg.agy_bin { "agy" } else { "herramienta" };
        let rol = if sol.args.iter().any(|a| a == "acceptEdits") { "implementer" } else { "herramienta" };
        let temporal = preparar(&mut sol, &self.cfg, self.modo, agente, rol, &self.claves_pruebas)?;
        Ok((sol, temporal))
    }
}
impl Aislamiento for Proteccion {
    fn nombre(&self) -> &'static str { self.aislamiento.nombre() }
    fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar(&sol)
    }
    fn ejecutar_cancelable(&self, sol: &SolicitudAislada, cancelado: &AtomicBool) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar_cancelable(&sol, cancelado)
    }
    fn ejecutar_cancelable_con_lineas(&self, sol: &SolicitudAislada, cancelado: &AtomicBool, callback: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar_cancelable_con_lineas(&sol, cancelado, callback)
    }
    #[cfg(windows)]
    fn ejecutar_chat_codex(&self, sol: &SolicitudAislada, cancelado: &AtomicBool, callback: &(dyn Fn(CanalSalida, &str) + Send + Sync)) -> Result<SalidaAislada, String> {
        let (sol, _temporal) = self.solicitud(sol)?;
        self.aislamiento.ejecutar_chat_codex(&sol, cancelado, callback)
    }
}

/// Carpeta `quimera-preparacion-*` creada por `crate::preparacion::ejecutar` directamente en el temporal del sistema.
fn es_temporal_preparacion(ruta: &std::path::Path) -> bool {
    let base = std::env::temp_dir().canonicalize().unwrap_or_else(|_| std::env::temp_dir());
    ruta.parent() == Some(base.as_path())
        && ruta.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("quimera-preparacion-"))
}

pub(crate) struct Temporal(pub(crate) PathBuf);
impl Drop for Temporal {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

pub(crate) fn preparar(
    sol: &mut SolicitudAislada, cfg: &ConfigAgentes,
    modo: Option<ModoPermisos>, agente: &str, rol: &str, claves_pruebas: &[String],
) -> Result<Option<Temporal>, String> {
    if modo.is_none() { return Ok(None); }
    // Codex y Agy conservan sus opciones; la política común de macOS protege también sus procesos.
    // Completo y Medio pueden abrir el navegador predeterminado (solo leer y ejecutar la app); Estricto no.
    if matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio)) {
        sol.env.retain(|(k, _)| k != crate::isolation::PERMITIR_NAVEGADOR);
        sol.env.push((crate::isolation::PERMITIR_NAVEGADOR.into(), "1".into()));
    }
    if !cfg!(target_os = "macos") || !matches!(agente, "claude" | "herramienta") { return Ok(None); }
    let es_claude = sol.programa == cfg.claude_bin;
    // La sesión se comprueba al ejecutar en macOS; su ausencia nunca desactiva la protección.
    let tmp = std::env::temp_dir().join(format!("quimera-privado-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&tmp).map_err(|e| format!("No se pudo crear el temporal privado: {e}"))?;
    let temporal = Temporal(tmp.clone());
    let tmp = std::fs::canonicalize(tmp).map_err(|e| format!("Temporal privado inválido: {e}"))?;
    // La vista previa la lanza el motor y ya trae sus límites: un solo puerto local y las cachés de Vite.
    // Volverla proyecto privado le quita la red y esas cachés, y la app nunca llega a levantar.
    let vista = matches!(sol.modo, ModoAislamiento::VistaLocal(_) | ModoAislamiento::RecorridoLocal(_));
    let propias = if vista { sol.escritura_rw.clone() } else { vec![] };
    if !vista { sol.modo = ModoAislamiento::ProyectoPrivado; }
    sol.permitir_llavero_agy = false;
    let escribe_proyecto = sol.escritura_rw.contains(&sol.cwd);
    // La preparación del motor trae su propio temporal (dependencias y sonda del sandbox); se conserva solo ese.
    let temporales_motor: Vec<_> = sol.escritura_rw.iter().filter(|p| es_temporal_preparacion(p)).cloned().collect();
    sol.escritura_rw = vec![tmp.clone()];
    sol.escritura_rw.extend(temporales_motor);
    sol.denegadas.push(cfg.codex_home.clone());
    if cfg.agy_home != cfg.home_dir { sol.denegadas.push(cfg.agy_home.clone()); }
    if es_claude { sol.escritura_rw.push(cfg.claude_config_dir.clone()); }
    else { sol.denegadas.push(cfg.claude_config_dir.clone()); }
    if escribe_proyecto { sol.escritura_rw.insert(0, sol.cwd.clone()); }
    for ruta in propias {
        if !sol.escritura_rw.contains(&ruta) { sol.escritura_rw.push(ruta); }
    }
    // La autorización de MCP requiere mantener los límites del CLI de Claude.
    if es_claude && matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio))
        && (rol == "implementer" || rol == "reparación")
        && !sol.args.iter().take_while(|a| *a != "-p").any(|a| a == "--mcp-config")
    {
        if let Some(i) = sol.args.iter().position(|a| a == "--disallowedTools") {
            sol.args.drain(i..i + 2);
        }
        sol.args.retain(|a| a != "--restricted" && a != "--safe-mode");
        if let Some(i) = sol.args.iter().position(|a| a == "--permission-mode") {
            sol.args[i + 1] = "bypassPermissions".into();
        }
    }
    // Los préstamos para pruebas solo se conservan en herramientas, nunca en agentes.
    sol.env.retain(|(k, _)| match k.as_str() {
        "CARGO_TARGET_DIR" | "LANG" | "QUIMERA_DEPENDENCIAS_FIJAS" => true,
        crate::agents::CLAUDE_OAUTH => es_claude,
        CLAUDE_TMPDIR => false,
        "HOST" | "PORT" if vista => true,
        _ => agente == "herramienta" && claves_pruebas.contains(k),
    });
    sol.env.extend([
        ("HOME".into(), cfg.home_dir.to_string_lossy().into_owned()),
        ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
        ("XDG_CACHE_HOME".into(), tmp.to_string_lossy().into_owned()),
        // Git y cargo leen $XDG_CONFIG_HOME/git/ignore; en HOME la caja lo niega y cargo aborta.
        ("XDG_CONFIG_HOME".into(), tmp.to_string_lossy().into_owned()),
        ("BUN_INSTALL_CACHE_DIR".into(), tmp.to_string_lossy().into_owned()),
        ("npm_config_cache".into(), tmp.join("npm").to_string_lossy().into_owned()),
        ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
        ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
        ("GIT_TERMINAL_PROMPT".into(), "0".into()),
        ("GIT_CONFIG_COUNT".into(), "1".into()),
        ("GIT_CONFIG_KEY_0".into(), "credential.helper".into()),
        ("GIT_CONFIG_VALUE_0".into(), String::new()),
    ]);
    if es_claude {
        sol.env.push(("CLAUDE_CONFIG_DIR".into(), cfg.claude_config_dir.to_string_lossy().into_owned()));
        sol.env.push((CLAUDE_TMPDIR.into(), tmp.to_string_lossy().into_owned()));
    }
    if matches!(modo, Some(ModoPermisos::Completo | ModoPermisos::Medio)) {
        sol.env.push((crate::isolation::PERMITIR_NAVEGADOR.into(), "1".into()));
    }
    Ok(Some(temporal))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn config() -> (ConfigAgentes, Temporal) {
        let base = std::env::temp_dir().join(format!("quimera-permisos-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(base.join(".claude")).unwrap();
        let base = base.canonicalize().unwrap();
        let cfg = ConfigAgentes { claude_bin: "claude".into(), codex_bin: "codex".into(), agy_bin: "agy".into(), home_dir: base.clone(), codex_home: base.join("codex"), claude_config_dir: base.join(".claude"), agy_home: base.join("agy"), worktree: base.join("proyecto"), permitir_llavero_agy: true};
        (cfg, Temporal(base))
    }

    fn proteccion(cfg: ConfigAgentes, modo: ModoPermisos) -> Proteccion {
        Proteccion { aislamiento: Arc::from(crate::isolation::aislamiento_nativo()), cfg, modo: Some(modo), claves_pruebas: vec![] }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn pruebas_con_permisos_cierran_descendientes_sin_relajar_el_perfil() {
        let (cfg, _base) = config();
        std::fs::create_dir_all(&cfg.worktree).unwrap();
        for modo in [ModoPermisos::Completo, ModoPermisos::Medio, ModoPermisos::Estricto] {
            let proteccion = proteccion(cfg.clone(), modo);
            for (limpiar, codigo) in [(true, 0), (true, 7), (false, 0)] {
                let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
                sol.programa = "/bin/sh".into();
                sol.args = vec!["-c".into(), format!("/bin/sleep 60 >/dev/null 2>&1 & echo $!; echo salida >&2; exit {codigo}")];
                sol.modo = ModoAislamiento::Pruebas;
                sol.limpiar_descendientes = limpiar;
                sol.permitir_red = false;
                let (mut preparada, _temporal) = proteccion.solicitud(&sol).unwrap();
                assert_eq!(preparada.modo, ModoAislamiento::ProyectoPrivado);
                assert_eq!(preparada.limpiar_descendientes, limpiar);
                let perfil = crate::isolation::macos::construir_perfil_seatbelt(&preparada);
                preparada.limpiar_descendientes = !limpiar;
                let sin_loopback = |p: &str| p.lines().filter(|l| !l.contains("localhost:*")).collect::<Vec<_>>().join("\n");
                assert_eq!(sin_loopback(&perfil), sin_loopback(&crate::isolation::macos::construir_perfil_seatbelt(&preparada)));
                assert_eq!(perfil.contains("localhost:*"), limpiar);
                assert!(!preparada.permitir_red);
                assert!(!preparada.permitir_llavero_agy);
                let resultado = proteccion.ejecutar(&sol);
                if limpiar {
                    let salida = resultado.unwrap();
                    assert_eq!(salida.exit_code, codigo, "{salida:?}");
                    assert!(salida.stderr.contains("salida"));
                    assert!(salida.stderr.contains(crate::isolation::AVISO_PROCESOS_PRUEBAS));
                    let pid = salida.stdout.trim().parse::<u32>().unwrap();
                    assert!(!std::process::Command::new("/bin/kill").args(["-0", &pid.to_string()]).output().unwrap().status.success());
                } else {
                    assert!(resultado.unwrap_err().contains("TERMINATION_LEAK"));
                }
            }
        }
    }

    #[test]
    fn la_vista_previa_conserva_su_puerto_sus_caches_y_su_host() {
        if !cfg!(target_os = "macos") { return; }
        let (cfg, _base) = config();
        let cache = cfg.worktree.join("node_modules/.vite-temp");
        let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
        sol.programa = "bun".into();
        sol.args = vec!["server.ts".into()];
        sol.cwd = cfg.worktree.clone();
        sol.escritura_rw = vec![cache.clone()];
        sol.env = vec![("HOST".into(), "127.0.0.1".into()), ("PORT".into(), "59777".into()), ("AJENA".into(), "x".into())];
        for vista in [ModoAislamiento::VistaLocal(59777), ModoAislamiento::RecorridoLocal([59777, 0, 0, 0])] {
            for modo in [ModoPermisos::Completo, ModoPermisos::Medio, ModoPermisos::Estricto] {
                sol.modo = vista;
                let (preparada, temporal) = proteccion(cfg.clone(), modo).solicitud(&sol).unwrap();
                assert_eq!(preparada.modo, vista);
                assert!(preparada.escritura_rw.contains(&cache));
                assert!(!preparada.escritura_rw.contains(&cfg.worktree), "no se abre el proyecto entero");
                assert!(preparada.escritura_rw.contains(&std::fs::canonicalize(&temporal.unwrap().0).unwrap()));
                assert!(preparada.denegadas.contains(&cfg.codex_home));
                assert!(preparada.denegadas.contains(&cfg.claude_config_dir));
                let tiene = |k: &str| preparada.env.iter().any(|(clave, _)| clave == k);
                assert!(tiene("HOST") && tiene("PORT") && !tiene("AJENA"));
            }
        }
    }

    /// Ejecutar fuera de un sandbox que impida Seatbelt anidado:
    /// cargo test --offline --lib vista_con_permisos -- --ignored
    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "requiere Bun, permiso de loopback y sandbox-exec nativo"]
    fn vista_con_permisos_abre_su_puerto_y_escribe_las_caches_de_vite() {
        let (cfg, _base) = config();
        let raiz = cfg.worktree.clone();
        crate::safe_git::inicializar_repo_desechable(&raiz).unwrap();
        std::fs::write(raiz.join(".gitignore"), "node_modules/\n").unwrap();
        std::fs::create_dir(raiz.join("node_modules")).unwrap();
        // La carpeta temporal reproduce lo que hace Vite al cargar su configuración.
        std::fs::write(raiz.join("server.ts"), r#"
import { mkdirSync } from "node:fs";
mkdirSync("node_modules/.vite-temp", { recursive: true });
Bun.serve({ hostname: process.env.HOST, port: Number(process.env.PORT), fetch: () => new Response("lista") });
"#).unwrap();
        std::fs::write(raiz.join("package.json"), r#"{"scripts":{"dev":"bun server.ts"}}"#).unwrap();
        for modo in [ModoPermisos::Estricto, ModoPermisos::Medio, ModoPermisos::Completo] {
            let protegido = envolver(Arc::from(crate::isolation::aislamiento_nativo()), cfg.clone(), Some(modo), vec![]);
            // El primer argumento describe el script: al ser de Vite concede sus cachés ignoradas.
            let respuesta = crate::evidencia_fase::con_servidor(&raiz, "vite", &*protegido, &AtomicBool::new(false),
                20_000, |url| Ok(crate::evidencia_fase::pedir(url, "/")));
            assert_eq!(respuesta.unwrap()["respuesta"], "lista");
        }
    }

    #[test]
    fn sin_sesion_por_archivo_falla_sin_degradar_en_todos_los_modos() {
        if !cfg!(target_os = "macos") { return; }
        let (cfg, _base) = config();
        let sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
        for modo in [ModoPermisos::Completo, ModoPermisos::Medio, ModoPermisos::Estricto] {
            let (protegida, temporal) = proteccion(cfg.clone(), modo).solicitud(&sol).unwrap();
            assert!(temporal.is_some());
            assert_eq!(protegida.modo, ModoAislamiento::ProyectoPrivado);
            #[cfg(target_os = "macos")]
            assert!(crate::isolation::macos::AislamientoMacOs.ejecutar(&protegida).unwrap_err().contains("CLAUDE_PRIVATE_SESSION_REQUIRED"));
        }
    }

    #[test]
    fn pruebas_conservan_solo_secretos_aprobados_sin_prestarlos_a_claude() {
        if !cfg!(target_os = "macos") { return; }
        let (cfg, _base) = config();
        for modo in [ModoPermisos::Completo, ModoPermisos::Medio] {
            for herramienta in [true, false] {
                let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
                if herramienta { sol.programa = "/bin/sh".into(); }
                sol.env.extend([
                    ("DATABASE_URL".into(), "aprobado-pruebas".into()),
                    ("API_KEY".into(), "aprobado-pruebas".into()),
                    ("OTRO_SECRETO".into(), "sin-permiso".into()),
                    (crate::agents::CLAUDE_OAUTH.into(), "token-sintetico".into()),
                ]);
                let mut proteccion = proteccion(cfg.clone(), modo);
                proteccion.claves_pruebas = vec!["DATABASE_URL".into(), "API_KEY".into(), CLAUDE_TMPDIR.into()];
                let (sol, _temporal) = proteccion.solicitud(&sol).unwrap();
                for nombre in ["DATABASE_URL", "API_KEY"] {
                    assert_eq!(sol.env.iter().any(|(k, v)| k == nombre && v == "aprobado-pruebas"), herramienta);
                }
                assert!(!sol.env.iter().any(|(k, _)| k == "OTRO_SECRETO"));
                assert_eq!(sol.env.iter().any(|(k, _)| k == crate::agents::CLAUDE_OAUTH), !herramienta);
                let bases: Vec<_> = sol.env.iter().filter(|(k, _)| k == CLAUDE_TMPDIR).map(|(_, v)| v).collect();
                if herramienta {
                    assert!(bases.is_empty());
                } else {
                    let (_, tmp) = sol.env.iter().find(|(k, _)| k == "TMPDIR").unwrap();
                    assert_eq!(bases, vec![tmp]);
                    assert!(sol.escritura_rw.contains(&PathBuf::from(tmp)));
                }
            }
        }
    }

    #[test]
    fn conserva_el_temporal_de_la_preparacion_y_nada_mas() {
        let base = std::env::temp_dir().canonicalize().unwrap();
        assert!(super::es_temporal_preparacion(&base.join("quimera-preparacion-abc")));
        assert!(!super::es_temporal_preparacion(&base.join("otra-carpeta")));
        assert!(!super::es_temporal_preparacion(&base.join("x/quimera-preparacion-abc")));
        assert!(!super::es_temporal_preparacion(std::path::Path::new("/Users/alguien/quimera-preparacion-abc")));
    }

    #[test]
    fn herramientas_no_reciben_sesion_ni_cargo_home_temporal() {
        if !cfg!(target_os = "macos") { return; }
        let (cfg, _base) = config();
        let mut sol = crate::agents::construir_solicitud_claude(&cfg, "p").unwrap();
        sol.programa = "/bin/sh".into();
        sol.escritura_rw.push(sol.cwd.clone());
        sol.env.extend([("CLAUDE_CONFIG_DIR".into(), cfg.claude_config_dir.display().to_string()),
            ("CARGO_TARGET_DIR".into(), "destino-existente".into())]);
        let (sol, temporal) = proteccion(cfg.clone(), ModoPermisos::Completo).solicitud(&sol).unwrap();
        assert!(temporal.is_some());
        assert!(sol.escritura_rw.contains(&sol.cwd));
        assert!(!sol.escritura_rw.contains(&cfg.claude_config_dir));
        for ruta in [&cfg.claude_config_dir, &cfg.codex_home, &cfg.agy_home] { assert!(sol.denegadas.contains(ruta)); }
        #[cfg(target_os = "macos")]
        {
            let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
            for ruta in [&cfg.claude_config_dir, &cfg.codex_home, &cfg.agy_home] {
                assert!(perfil.contains(&format!("(deny file-read* file-write* (subpath \"{}\"))", ruta.display())));
            }
            assert!(perfil.contains(&format!("(deny file-read* file-write* (subpath \"{}\"))", cfg.home_dir.join(".claude.json").display())));
        }
        assert!(!sol.env.iter().any(|(k, _)| matches!(k.as_str(), "CLAUDE_CONFIG_DIR" | "CODEX_HOME" | "CARGO_HOME")));
        assert!(sol.env.contains(&("CARGO_TARGET_DIR".into(), "destino-existente".into())));
        assert!(!sol.args.contains(&"bypassPermissions".into()));
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn mcp_reforzado_conserva_los_limites_del_cli_con_permisos_ampliados() {
        let (cfg, _base) = config();
        let mut sol = crate::agents::construir_solicitud_rol(
            &cfg, "claude", crate::agents::RolAgente::Implementacion, "p",
        ).unwrap();
        let ruta = cfg.worktree.join("mcp.json");
        crate::biblioteca::ajustar_args_mcp(&mut sol.args, Some((&ruta, &["eco".into()]))).unwrap();
        for modo in [ModoPermisos::Completo, ModoPermisos::Medio] {
            let (protegida, _temporal) = proteccion(cfg.clone(), modo).solicitud(&sol).unwrap();
            assert_eq!(protegida.args, sol.args);
        }
    }

    #[test]
    fn libertad_solo_con_bloqueo_y_temporal_se_limpia() {
        let (cfg, _base) = config();
        let mut sol = crate::agents::construir_solicitud_codex(&cfg, "p").unwrap();
        let antes = format!("{sol:?}");
        assert!(preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "codex", "implementer", &[]).unwrap().is_none());
        assert_eq!(format!("{sol:?}"), antes);
        if !cfg!(target_os = "macos") { return; }
        // El contenido no es una credencial válida: la decisión depende solo de que exista.
        std::fs::write(cfg.claude_config_dir.join(".credentials.json"), "sin-credenciales").unwrap();
        sol.programa = cfg.claude_bin.clone();
        sol.args = vec!["--permission-mode".into(), "acceptEdits".into(), "--disallowedTools".into(), "Bash".into(), "--restricted".into(), "--safe-mode".into()];
        sol.env.push(("GITHUB_TOKEN".into(), "no-heredar".into()));
        let temporal = preparar(&mut sol, &cfg, Some(ModoPermisos::Completo), "claude", "implementer", &[]).unwrap().unwrap();
        let ruta = temporal.0.clone();
        assert!(ruta.is_dir());
        assert!(sol.args.contains(&"bypassPermissions".into()));
        assert!(!sol.args.contains(&"Bash".into()));
        assert!(!sol.env.iter().any(|(k, _)| k == "GITHUB_TOKEN" || k == "CODEX_HOME"));
        assert!(!sol.env.iter().any(|(k, _)| k == "CARGO_HOME"));
        assert!(!sol.permitir_llavero_agy);
        assert_eq!(sol.modo, ModoAislamiento::ProyectoPrivado);
        drop(temporal);
        assert!(!ruta.exists());
    }
}
