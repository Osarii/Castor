//! Preferencia de llavero y comprobación aislada de la sesión de Antigravity.

use super::{construir_solicitud_rol, ConfigAgentes, RolAgente};
use crate::isolation::{Aislamiento, CanalSalida, SalidaAislada, SolicitudAislada};
use crate::objetivo_proveedores as proveedores;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering::SeqCst},
    time::Duration,
};

const ARCHIVO: &str = "llavero_antigravity.json";
const VARIABLE: &str = "ORCHESTOR_AGY_KEYCHAIN_CLI";
const AUTH: &str = "AGY_AUTH_REQUIRED";
const PERMISO_DESACTIVADO: &str = "Quimera no le permite a Antigravity leer el llavero. Activa el permiso en Ajustes → Cuentas para usar tu sesión.";
const LLAVERO_BLOQUEADO: &str =
    "El llavero de Antigravity está bloqueado. Desbloquéalo y vuelve a pulsar «Comprobar».";

pub(super) fn directorio_datos(env: &HashMap<String, String>) -> Option<&Path> {
    env.get("ORCHESTOR_DATA_DIR")
        .or_else(|| env.get("CASTOR_DATA_DIR"))
        .map(Path::new)
}

pub(super) fn binario(env: &HashMap<String, String>, home: &Path) -> Option<String> {
    env.get("ORCHESTOR_AGY_BIN")
        .map(|v| v.trim().to_owned())
        .filter(|v| !v.is_empty())
        .or_else(|| {
            proveedores::resolver_binario("agy", Some(env))
                .or_else(|| {
                    proveedores::candidatos_instalacion("agy", Some(home), None)
                        .into_iter()
                        .find(|p| proveedores::es_archivo_ejecutable(p))
                })
                .map(|p| p.to_string_lossy().into_owned())
        })
}

#[derive(serde::Serialize)]
pub struct PermisoLlavero {
    pub activo: bool,
    pub fijado_por_entorno: bool,
}

pub fn ajuste_llavero(env: &HashMap<String, String>) -> PermisoLlavero {
    let home = env
        .get("HOME")
        .map(|s| Path::new(s.as_str()))
        .unwrap_or(Path::new(""));
    permiso_llavero(env, &binario(env, home).unwrap_or_default())
}

pub fn guardar_ajuste_llavero(
    env: &HashMap<String, String>,
    activo: bool,
) -> Result<PermisoLlavero, String> {
    let data =
        directorio_datos(env).ok_or("No se pudo resolver la carpeta de ajustes de Antigravity.")?;
    crate::objetivos_store::JsonObjetivosStore::escribir_atomico(
        &data.join(ARCHIVO),
        if activo { b"true" } else { b"false" },
    )?;
    Ok(ajuste_llavero(env))
}

pub(super) fn permiso_llavero(env: &HashMap<String, String>, agy_bin: &str) -> PermisoLlavero {
    let forzado = env.get(VARIABLE);
    let activo = forzado.map(|valor| valor == "1").unwrap_or_else(|| {
        cfg!(target_os = "macos")
            && permiso_guardado(
                directorio_datos(env),
                proveedores::es_archivo_ejecutable(Path::new(agy_bin)),
            )
    });
    PermisoLlavero {
        activo,
        fijado_por_entorno: forzado.is_some(),
    }
}

fn permiso_guardado(data: Option<&Path>, predeterminado: bool) -> bool {
    let Some(data) = data else {
        return predeterminado;
    };
    match std::fs::read(data.join(ARCHIVO)) {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or(false),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => predeterminado,
        Err(_) => false,
    }
}

fn diagnostico_auth(permitir_llavero: bool, llavero_bloqueado: bool, mac: bool) -> String {
    if mac && !permitir_llavero {
        format!("{AUTH}: {PERMISO_DESACTIVADO}")
    } else if mac && llavero_bloqueado {
        format!("{AUTH}: {LLAVERO_BLOQUEADO}")
    } else {
        format!(
            "{AUTH}: Antigravity no tiene sesión iniciada. Inicia sesión y vuelve a intentarlo."
        )
    }
}

pub(crate) fn ejecutar_con_autenticacion(
    aislamiento: &dyn Aislamiento,
    sol: &SolicitudAislada,
    cancelado: &AtomicBool,
    emitir: &(dyn Fn(&str) + Send + Sync),
) -> Result<SalidaAislada, String> {
    let aborto = AtomicBool::new(cancelado.load(SeqCst));
    let autenticacion = AtomicBool::new(false);
    let avisos = AtomicBool::new(false);
    let bloqueado = AtomicBool::new(false);
    let revisar = |canal, linea: &str| {
        if linea.contains("Authentication required. Please visit the URL to log in:")
            || linea.contains("Waiting for authentication (timeout 60s)...")
            || linea.contains("Or, paste the authorization code here and press Enter:")
        {
            avisos.store(true, SeqCst);
        }
        if cfg!(target_os = "macos")
            && canal == CanalSalida::Stderr
            && indica_llavero_bloqueado(linea)
        {
            bloqueado.store(true, SeqCst);
        }
        if linea.contains(AUTH)
            || (avisos.load(SeqCst)
                && (linea.starts_with("http") || linea.contains("oauth-callback")))
        {
            autenticacion.store(true, SeqCst);
            aborto.store(true, SeqCst);
        }
        if !avisos.load(SeqCst) && !autenticacion.load(SeqCst) {
            emitir(linea);
        }
    };
    let salida = std::thread::scope(|scope| {
        let (fin, esperar) = std::sync::mpsc::channel::<()>();
        let aborto = &aborto;
        scope.spawn(move || {
            while matches!(
                esperar.recv_timeout(Duration::from_millis(50)),
                Err(std::sync::mpsc::RecvTimeoutError::Timeout)
            ) {
                if cancelado.load(SeqCst) {
                    aborto.store(true, SeqCst);
                }
            }
        });
        let salida = aislamiento.ejecutar_cancelable_con_lineas(sol, aborto, &revisar);
        let _ = fin.send(());
        salida
    });
    if cancelado.load(SeqCst) {
        return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
    }
    let auth = autenticacion.load(SeqCst)
        || avisos.load(SeqCst)
        || salida
            .as_ref()
            .is_ok_and(|s| s.stderr.contains(AUTH) || s.stdout.contains(AUTH));
    let bloqueado = bloqueado.load(SeqCst)
        || salida
            .as_ref()
            .is_ok_and(|s| s.exit_code != 0 && indica_llavero_bloqueado(&s.stderr));
    if auth
        || (cfg!(target_os = "macos")
            && bloqueado
            && !salida.as_ref().is_ok_and(|s| s.exit_code == 0))
    {
        Err(diagnostico_auth(
            sol.permitir_llavero_agy,
            bloqueado,
            cfg!(target_os = "macos"),
        ))
    } else {
        salida
    }
}

fn indica_llavero_bloqueado(linea: &str) -> bool {
    let linea = linea.to_ascii_lowercase();
    [
        "agy_keychain_locked",
        "errsecinteractionnotallowed",
        "user interaction is not allowed",
        "keychain is locked",
        "-25308",
    ]
    .iter()
    .any(|marca| linea.contains(marca))
}

pub fn comprobar_sesion(env: &HashMap<String, String>) -> (&'static str, String) {
    let comprobar = || {
        let dir =
            std::env::temp_dir().join(format!("quimera-comprobar-agy-{}", uuid::Uuid::new_v4()));
        let cfg = ConfigAgentes::desde_env(env, dir.clone())?;
        super::verificar_agentes_instalados(&cfg, &["agy".into()])?;
        crate::datos_locales::crear_directorio(&dir).map_err(|e| e.to_string())?;
        let salida =
            comprobar_con_aislamiento(&cfg, crate::isolation::aislamiento_nativo().as_ref());
        let _ = std::fs::remove_dir_all(dir);
        salida
    };
    match comprobar() {
        Ok(()) => (
            proveedores::SESION_ACTIVA,
            "Sesión de Antigravity disponible.".into(),
        ),
        Err(e) if e.starts_with("AGENT_NOT_INSTALLED:") => (
            proveedores::NO_INSTALADO,
            "Antigravity no está instalado.".into(),
        ),
        Err(e) if e.starts_with(AUTH) => {
            let detalle = e.strip_prefix("AGY_AUTH_REQUIRED: ").unwrap_or(&e);
            let estado = if detalle == PERMISO_DESACTIVADO || detalle == LLAVERO_BLOQUEADO {
                proveedores::ERROR_DE_EJECUCION
            } else {
                proveedores::SIN_SESION
            };
            (estado, detalle.to_owned())
        }
        Err(_) => (
            proveedores::ERROR_DE_EJECUCION,
            "Antigravity no completó la comprobación de sesión. Vuelve a pulsar «Comprobar»."
                .into(),
        ),
    }
}

fn comprobar_con_aislamiento(
    cfg: &ConfigAgentes,
    aislamiento: &dyn Aislamiento,
) -> Result<(), String> {
    let mut sol = construir_solicitud_rol(
        cfg,
        "agy",
        RolAgente::Revision,
        "Responde solo OK. No uses herramientas.",
    )?;
    sol.timeout_ms = Some(12_000);
    let salida = ejecutar_con_autenticacion(aislamiento, &sol, &AtomicBool::new(false), &|_| {})?;
    if crate::proveedor_real::evento_terminal::analizar("agy", &salida).es_exito()
        && crate::proveedor_real::texto_final("agy", &salida.stdout)
            .trim()
            .trim_end_matches('.')
            .eq_ignore_ascii_case("ok")
    {
        Ok(())
    } else {
        Err("AGY_CHECK_FAILED".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn preferencia_persistente_con_predeterminado_y_prioridad_del_entorno() {
        let data = std::env::temp_dir().join(uuid::Uuid::new_v4().to_string());
        let mut env = HashMap::from([
            (
                "ORCHESTOR_DATA_DIR".into(),
                data.to_string_lossy().into_owned(),
            ),
            ("ORCHESTOR_AGY_BIN".into(), "/usr/bin/true".into()),
        ]);
        assert!(ajuste_llavero(&env).activo);
        assert!(!permiso_llavero(&env, "agy (no encontrado)").activo);
        assert!(!guardar_ajuste_llavero(&env, false).unwrap().activo);
        assert!(!ajuste_llavero(&env.clone()).activo);
        env.insert(VARIABLE.into(), "1".into());
        let ajuste = ajuste_llavero(&env);
        assert!(ajuste.activo && ajuste.fijado_por_entorno);
        env.insert(VARIABLE.into(), "0".into());
        let ajuste = guardar_ajuste_llavero(&env, true).unwrap();
        assert!(!ajuste.activo && ajuste.fijado_por_entorno);
        env.remove(VARIABLE);
        assert!(ajuste_llavero(&env).activo);
        std::fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn distingue_permiso_desactivado_login_y_llavero_bloqueado() {
        let desactivado = diagnostico_auth(false, false, true);
        assert!(desactivado.contains("no le permite a Antigravity leer el llavero"));
        assert!(desactivado.contains("Ajustes → Cuentas"));
        assert!(diagnostico_auth(true, false, true).contains("Inicia sesión"));
        assert!(diagnostico_auth(false, false, false).contains("Inicia sesión"));
        assert!(indica_llavero_bloqueado(
            "security: User interaction is not allowed."
        ));
        assert!(!indica_llavero_bloqueado(
            "security: The specified item could not be found in the keychain."
        ));
        assert!(
            diagnostico_auth(true, true, true).contains("llavero de Antigravity está bloqueado")
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn comprobar_hace_una_sola_llamada_con_el_aislamiento_del_auditor() {
        struct AgyFalso(std::sync::atomic::AtomicUsize, &'static str);
        impl Aislamiento for AgyFalso {
            fn nombre(&self) -> &'static str {
                "agy-falso"
            }

            fn ejecutar(&self, sol: &SolicitudAislada) -> Result<SalidaAislada, String> {
                self.0.fetch_add(1, SeqCst);
                assert_eq!(
                    sol.modo,
                    crate::isolation::ModoAislamiento::TokenRestringidoAgy
                );
                assert!(sol
                    .args
                    .windows(2)
                    .any(|a| a[0] == "--mode" && a[1] == "plan"));
                assert!(!sol.escritura_rw.contains(&sol.cwd));
                assert_eq!(sol.timeout_ms, Some(12_000));
                assert!(sol.permitir_llavero_agy);
                Ok(SalidaAislada {
                    exit_code: i32::from(!self.1.is_empty()),
                    stdout: if self.1.is_empty() {
                        r#"{"type":"result","result":"OK"}"#.into()
                    } else {
                        String::new()
                    },
                    stderr: self.1.into(),
                })
            }
        }
        let mut env: HashMap<String, String> = std::env::vars().collect();
        for clave in ["ORCHESTOR_DATA_DIR", "CASTOR_DATA_DIR"] {
            env.remove(clave);
        }
        env.insert(VARIABLE.into(), "1".into());
        let cfg =
            ConfigAgentes::desde_env(&env, std::env::temp_dir().join("comprobar-agy")).unwrap();
        for (stderr, mensaje) in [
            ("", None),
            (AUTH, Some("Inicia sesión")),
            (
                "security: errSecInteractionNotAllowed",
                Some(LLAVERO_BLOQUEADO),
            ),
        ] {
            let agy = AgyFalso(std::sync::atomic::AtomicUsize::new(0), stderr);
            let salida = comprobar_con_aislamiento(&cfg, &agy);
            match mensaje {
                Some(mensaje) => assert!(salida.unwrap_err().contains(mensaje)),
                None => assert!(salida.is_ok()),
            }
            assert_eq!(agy.0.load(SeqCst), 1);
        }
    }
}
