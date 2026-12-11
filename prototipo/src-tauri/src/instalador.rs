//! Integración del motor aparte `instalador-rs` entre fases del proyecto.
//!
//! Corre sobre el repositorio principal después de integrar una fase y antes de
//! despachar la siguiente, únicamente cuando `QUIMERA_INSTALADOR_APARTE=1`.

use fiber_rs::safe_git::{es_sha_git, git_seguro};
use instalador_rs::{MENSAJE_COMMIT, OpcionesInstalacion, ResultadoInstalacion};
use std::path::Path;

pub(crate) const ENV_ACTIVAR: &str = "QUIMERA_INSTALADOR_APARTE";

pub(crate) fn activo() -> bool {
    activo_desde(std::env::var(ENV_ACTIVAR).ok().as_deref())
}

fn activo_desde(valor: Option<&str>) -> bool {
    valor == Some("1")
}

/// Ejecuta la instalación de dependencias en el repositorio principal entre fases
/// solo si la bandera `QUIMERA_INSTALADOR_APARTE=1` está activada.
pub(crate) fn instalar_entre_fases(
    repo: &Path,
    data: &Path,
) -> Result<Option<ResultadoInstalacion>, String> {
    if !activo() {
        return Ok(None);
    }
    instalar_en_repo(repo, data, &OpcionesInstalacion::default())
}

/// Ejecuta `instalador-rs` sobre el repositorio principal respetando el permiso
/// de instalación automática guardado por `dependencias::ruta_permiso`.
pub(crate) fn instalar_en_repo(
    repo: &Path,
    data: &Path,
    opciones: &OpcionesInstalacion,
) -> Result<Option<ResultadoInstalacion>, String> {
    if !crate::dependencias::permiso_automatico(repo, data)? {
        return Ok(None);
    }
    let Some(plan) = instalador_rs::planificar(repo)? else {
        return Ok(None);
    };
    instalador_rs::instalar(repo, &plan, opciones).map(Some)
}

/// Si `actual` es un commit de lockfiles creado por `instalador-rs`, devuelve su commit padre
/// para que las fases pendientes actualicen su base integrada.
pub(crate) fn padre_instalacion(repo: &Path, actual: &str) -> Result<Option<String>, String> {
    if !es_sha_git(actual) {
        return Ok(None);
    }
    if git_seguro(repo, &["rev-parse", "--verify", "refs/quimera/dependencias"]).ok().as_deref() != Some(actual) {
        return Ok(None);
    }
    let registro = git_seguro(repo, &["show", "-s", "--format=%P%n%s", actual])?;
    let Some((base, asunto)) = registro.split_once('\n') else {
        return Ok(None);
    };
    if asunto != MENSAJE_COMMIT || !es_sha_git(base) {
        return Ok(None);
    }
    Ok(Some(base.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use instalador_rs::{ComandoInstalacion, EjecutorComando, SalidaComando};
    use std::{
        fs,
        path::PathBuf,
        process::Command,
        sync::atomic::{AtomicU64, Ordering},
    };

    static CONTADOR: AtomicU64 = AtomicU64::new(0);

    struct EntornoTemporal {
        base: PathBuf,
        repo: PathBuf,
        data: PathBuf,
    }

    impl EntornoTemporal {
        fn nuevo(nombre: &str) -> Self {
            let id = CONTADOR.fetch_add(1, Ordering::Relaxed);
            let base = std::env::temp_dir().join(format!(
                "quimera-tauri-instalador-{}-{}-{id}",
                std::process::id(),
                nombre
            ));
            let _ = fs::remove_dir_all(&base);
            let repo = base.join("repo");
            let data = base.join("data");
            fs::create_dir_all(&repo).unwrap();
            fs::create_dir_all(&data).unwrap();
            let repo = repo.canonicalize().unwrap();
            let data = data.canonicalize().unwrap();
            git(&repo, &["init", "-b", "main"]);
            git(&repo, &["config", "user.name", "Prueba Quimera"]);
            git(&repo, &["config", "user.email", "prueba@quimera.local"]);
            fs::write(
                repo.join("package.json"),
                "{\n  \"name\": \"app-tauri-test\",\n  \"version\": \"0.1.0\"\n}\n",
            )
            .unwrap();
            git(&repo, &["add", "-A"]);
            git(&repo, &["commit", "--no-verify", "-m", "inicial"]);
            Self { base, repo, data }
        }

        fn habilitar_permiso_automatico(&self) {
            let ruta = crate::dependencias::ruta_permiso(&self.repo, &self.data).unwrap();
            if let Some(padre) = ruta.parent() {
                fs::create_dir_all(padre).unwrap();
            }
            fs::write(ruta, r#"{"automatico":true,"hash_generado":null}"#).unwrap();
        }
    }

    impl Drop for EntornoTemporal {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.base);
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

    struct EjecutorLock;

    impl EjecutorComando for EjecutorLock {
        fn ejecutar(&self, comando: &ComandoInstalacion) -> Result<SalidaComando, String> {
            fs::write(
                comando.repo.join("bun.lock"),
                "{\n  \"lockfileVersion\": 1\n}\n",
            )
            .map_err(|e| e.to_string())?;
            Ok(SalidaComando {
                exito: true,
                codigo: Some(0),
                stdout: String::new(),
                stderr: String::new(),
            })
        }
    }

    #[test]
    fn opcion_apagada_por_defecto_no_hace_nada() {
        assert!(!activo_desde(None));
        assert!(!activo_desde(Some("")));
        assert!(!activo_desde(Some("0")));
        assert!(activo_desde(Some("1")));

        let env = EntornoTemporal::nuevo("apagada");
        env.habilitar_permiso_automatico();
        let head_antes = git(&env.repo, &["rev-parse", "HEAD"]);

        if std::env::var(ENV_ACTIVAR).as_deref() != Ok("1") {
            let resultado = instalar_entre_fases(&env.repo, &env.data).unwrap();
            assert!(resultado.is_none());
            assert_eq!(git(&env.repo, &["rev-parse", "HEAD"]), head_antes);
            assert!(!env.repo.join("bun.lock").exists());
        }
    }

    #[test]
    fn sin_permiso_automatico_no_instala() {
        let env = EntornoTemporal::nuevo("sin-permiso");
        let head_antes = git(&env.repo, &["rev-parse", "HEAD"]);
        let opciones = OpcionesInstalacion::con_ejecutor(EjecutorLock);

        let resultado = instalar_en_repo(&env.repo, &env.data, &opciones).unwrap();
        assert!(resultado.is_none());
        assert_eq!(git(&env.repo, &["rev-parse", "HEAD"]), head_antes);
    }

    #[test]
    fn con_permiso_automatico_instala_y_confirma_lockfile() {
        let env = EntornoTemporal::nuevo("con-permiso");
        env.habilitar_permiso_automatico();
        let head_antes = git(&env.repo, &["rev-parse", "HEAD"]);
        let opciones = OpcionesInstalacion::con_ejecutor(EjecutorLock);

        let resultado = instalar_en_repo(&env.repo, &env.data, &opciones)
            .unwrap()
            .expect("debe ejecutar la instalación");
        let commit = resultado.commit.expect("debe confirmar bun.lock");
        assert_ne!(commit, head_antes);
        assert_eq!(resultado.lockfiles, vec!["bun.lock".to_owned()]);
        assert_eq!(
            padre_instalacion(&env.repo, &commit).unwrap().as_deref(),
            Some(head_antes.as_str())
        );
    }
}
