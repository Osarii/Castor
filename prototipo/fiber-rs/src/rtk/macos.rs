use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::AtomicBool,
};

use crate::isolation::{Aislamiento, SolicitudAislada};

const CONFIANZA: &str = "--dangerously-bypass-hook-trust";

pub(crate) struct IntentoRtk {
    binario: PathBuf,
    espacio: crate::permisos_proceso::Temporal,
}

impl IntentoRtk {
    pub(crate) fn preparar(
        datos: &Path,
        aislamiento: &dyn Aislamiento,
        sol: &mut SolicitudAislada,
    ) -> Option<Self> {
        if aislamiento.nombre() != "macos-sandbox-exec"
            || sol.modo != crate::isolation::ModoAislamiento::NativoDelAgente
            || !super::activo(datos)
        {
            return None;
        }
        Self::configurar(super::BINARIO.get()?, sol)
    }

    fn configurar(binario: &Path, sol: &mut SolicitudAislada) -> Option<Self> {
        let pos = sol.args.iter().position(|arg| arg == "exec")? + 1;
        let binario = binario.canonicalize().ok()?;
        let worktree = sol.cwd.canonicalize().ok()?;
        let home_codex = Path::new(variable(sol, "CODEX_HOME")?);
        let carpeta_codex = home_codex.canonicalize().ok()?;
        let base_tmp = std::env::temp_dir().canonicalize().ok()?;
        if binario.starts_with(&worktree)
            || binario.starts_with(&carpeta_codex)
            || !binario.is_file()
        {
            return None;
        }

        // Los hooks del proyecto pueden proceder de un ancestro de la carpeta de trabajo.
        // La cuenta conserva su sesión, pero tampoco se cargan sus propios hooks.
        let mut denegadas = Vec::new();
        let git_comun = crate::isolation::git_worktree::directorio_comun(&worktree);
        // Codex también descubre hooks en la raíz original de un worktree enlazado.
        let raiz_git = git_comun.as_deref().and_then(Path::parent);
        if git_comun.is_none() && worktree.join(".git").is_file() {
            return None;
        }
        let ancestros = worktree
            .ancestors()
            .chain(sol.cwd.ancestors())
            .chain(raiz_git.into_iter().flat_map(Path::ancestors));
        for ancestro in ancestros {
            let config = ancestro.join(".codex");
            if config == home_codex || config == carpeta_codex {
                continue;
            }
            for archivo in ["hooks.json", "config.toml"] {
                denegar_tambien_destino(&mut denegadas, config.join(archivo))?;
            }
            denegar_tambien_destino(&mut denegadas, config)?;
        }
        // La ruta histórica utilizada por perfiles sin cuenta explícita puede coincidir
        // con la configuración del propio proyecto. En ese caso el bypass no es seguro.
        if carpeta_codex.starts_with(worktree.join(".codex"))
            || home_codex.starts_with(sol.cwd.join(".codex"))
        {
            return None;
        }
        for archivo in ["hooks.json", "config.toml"] {
            denegar_tambien_destino(&mut denegadas, home_codex.join(archivo))?;
            denegar_tambien_destino(&mut denegadas, carpeta_codex.join(archivo))?;
        }

        if denegadas
            .iter()
            .any(|ruta| carpeta_codex.starts_with(ruta) || binario.starts_with(ruta))
        {
            return None;
        }
        let directorio = binario.parent()?.to_path_buf();
        let path = variable(sol, "PATH")
            .map(std::ffi::OsString::from)
            .or_else(|| std::env::var_os("PATH"));
        let path = crate::objetivo_proveedores::path_para_cli(Some(&binario), path.as_deref())
            .into_string()
            .ok()?;
        let binario_citado = citar_shell(binario.to_str()?);
        let comando = format!(
            "/usr/bin/perl -e {} {} {}",
            citar_shell(include_str!("hook.pl")),
            binario_citado,
            citar_shell(&binario_citado)
        );
        let hook = format!(
            "hooks.PreToolUse=[{{matcher=\"Bash\",hooks=[{{type=\"command\",command={},timeout=5}}]}}]",
            serde_json::to_string(&comando).ok()?,
        );

        let espacio = base_tmp.join(format!("quimera-rtk-{}", uuid::Uuid::new_v4()));
        crate::datos_locales::crear_directorio(&espacio).ok()?;
        let intento = Self {
            binario,
            espacio: crate::permisos_proceso::Temporal(espacio),
        };
        let variables_rtk = [
            ("RTK_DB_PATH", intento.ruta("historial.db")),
            ("RTK_RECALL_DB", intento.ruta("recall.db")),
            ("RTK_CONFIG_DIR", intento.ruta("")),
            ("RTK_TEE_DIR", intento.ruta("salidas")),
            ("RTK_NO_TOML", "1".into()),
            ("RTK_TELEMETRY_DISABLED", "1".into()),
            ("RTK_SUPPRESS_HOOK_WARNING", "1".into()),
        ];
        // El respaldo por API hereda solo el entorno básico para los comandos.
        // Añadir únicamente los valores de RTK mantiene disponible su BD en ambos perfiles.
        let entorno_herramientas: Vec<_> = variables_rtk
            .iter()
            .map(|(k, v)| {
                format!(
                    "shell_environment_policy.set.{k}={}",
                    serde_json::Value::String(v.clone())
                )
            })
            .collect();
        sol.lectura_rx.push(directorio);
        sol.escritura_rw.push(intento.espacio.0.clone());
        for ruta in denegadas {
            if !sol.denegadas.contains(&ruta) {
                sol.denegadas.push(ruta);
            }
        }
        sol.env
            .retain(|(k, _)| k != "PATH" && !k.starts_with("RTK_"));
        sol.env.push(("PATH".into(), path));
        sol.env.extend(variables_rtk.map(|(k, v)| (k.into(), v)));
        let opciones = std::iter::once(CONFIANZA.into()).chain(
            ["features.plugins=false".into(), hook]
                .into_iter()
                .chain(entorno_herramientas)
                .flat_map(|opcion| ["-c".into(), opcion]),
        );
        sol.args.splice(pos..pos, opciones);
        Some(intento)
    }

    fn ruta(&self, nombre: &str) -> String {
        self.espacio.0.join(nombre).to_string_lossy().into_owned()
    }

    pub(crate) fn tokens(&self, sol: &SolicitudAislada) -> Option<u64> {
        // La BD es escribible por el agente. Se analiza con RTK dentro de Seatbelt.
        let mut medir = sol.clone();
        medir.programa = self.binario.to_str()?.into();
        medir.args = ["gain", "--all", "--format", "json"]
            .map(String::from)
            .to_vec();
        medir.cwd = self.espacio.0.clone();
        medir.lectura_rx = vec![self.binario.parent()?.to_path_buf()];
        medir.escritura_rw = vec![self.espacio.0.clone()];
        medir.env.retain(|(k, _)| k.starts_with("RTK_"));
        medir.permitir_red = false;
        medir.timeout_ms = Some(3_000);
        let salida = crate::isolation::macos::AislamientoMacOs
            .ejecutar_cancelable(&medir, &AtomicBool::new(false))
            .ok()?;
        if salida.exit_code != 0 {
            return None;
        }
        tokens_json(&salida.stdout)
    }
}

fn variable<'a>(sol: &'a SolicitudAislada, nombre: &str) -> Option<&'a str> {
    sol.env
        .iter()
        .find(|(k, _)| k == nombre)
        .map(|(_, v)| v.as_str())
}

fn denegar_tambien_destino(denegadas: &mut Vec<PathBuf>, ruta: PathBuf) -> Option<()> {
    match ruta.canonicalize() {
        Ok(destino) if destino != ruta => denegadas.push(destino),
        Ok(_) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if fs::symlink_metadata(&ruta).is_ok_and(|meta| meta.is_symlink()) {
                return None;
            }
        }
        Err(_) => return None,
    }
    denegadas.push(ruta);
    Some(())
}

fn citar_shell(texto: &str) -> String {
    format!("'{}'", texto.replace('\'', "'\\''"))
}

fn tokens_json(salida: &str) -> Option<u64> {
    serde_json::from_str::<serde_json::Value>(salida)
        .ok()?
        .pointer("/summary/total_saved")?
        .as_u64()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::isolation::{macos::AislamientoMacOs, ModoAislamiento};

    fn solicitud() -> (crate::permisos_proceso::Temporal, SolicitudAislada) {
        let base = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("prueba-rtk-{}", uuid::Uuid::new_v4()));
        let repo = base.join("proyecto");
        let cuenta = base.join("cuenta");
        fs::create_dir_all(repo.join(".codex")).unwrap();
        fs::create_dir_all(&cuenta).unwrap();
        let sol = SolicitudAislada {
            programa: "/bin/sh".into(),
            args: vec!["exec".into(), "consigna".into()],
            cwd: repo.clone(),
            lectura_rx: vec![repo.clone()],
            escritura_rw: vec![repo, cuenta.clone()],
            env: vec![
                ("CODEX_HOME".into(), cuenta.to_str().unwrap().into()),
                ("HOME".into(), base.to_str().unwrap().into()),
            ],
            modo: ModoAislamiento::NativoDelAgente,
            permitir_red: false,
            denegadas: vec![],
            limpiar_descendientes: false,
            permitir_llavero_agy: false,
            timeout_ms: Some(5000),
            silence_timeout_ms: None,
        };
        (crate::permisos_proceso::Temporal(base), sol)
    }

    #[test]
    fn apagado_por_defecto_y_binario_ausente_dejan_la_solicitud_intacta() {
        let (base, mut sol) = solicitud();
        assert!(!super::super::activo(&base.0));
        assert!(IntentoRtk::preparar(&base.0, &AislamientoMacOs, &mut sol).is_none());
        assert!(IntentoRtk::configurar(&base.0.join("ausente"), &mut sol).is_none());
        assert_eq!(sol.args, ["exec", "consigna"]);
        assert!(sol.denegadas.is_empty());
    }

    #[test]
    fn hook_efimero_aisla_el_proyecto_la_cuenta_y_las_bases_de_cada_intento() {
        let (base, mut sol) = solicitud();
        let cuenta = PathBuf::from(variable(&sol, "CODEX_HOME").unwrap());
        let hooks_cuenta = cuenta.join("hooks.json");
        let destino = base.0.join("hook-proyecto.json");
        fs::write(&hooks_cuenta, "propio").unwrap();
        fs::write(&destino, "del proyecto").unwrap();
        std::os::unix::fs::symlink(&destino, sol.cwd.join(".codex/hooks.json")).unwrap();
        let mut segundo = sol.clone();
        sol.args.splice(
            0..0,
            ["-c".into(), "shell_environment_policy.inherit=core".into()],
        );
        let intento = IntentoRtk::configurar(Path::new("/usr/bin/true"), &mut sol).unwrap();
        let _otro = IntentoRtk::configurar(Path::new("/usr/bin/true"), &mut segundo).unwrap();

        assert_eq!(
            &sol.args[..4],
            [
                "-c",
                "shell_environment_policy.inherit=core",
                "exec",
                CONFIANZA
            ]
        );
        assert!(sol
            .args
            .iter()
            .any(|arg| arg.starts_with("hooks.PreToolUse=")));
        assert!(sol.denegadas.contains(&destino));
        let perfil = crate::isolation::macos::construir_perfil_seatbelt(&sol);
        assert!(perfil.contains(&format!(
            r#"(deny file-read* file-write* (subpath "{}"))"#,
            sol.cwd.join(".codex").display()
        )));
        assert!(sol.denegadas.contains(&hooks_cuenta));
        assert_eq!(fs::read_to_string(hooks_cuenta).unwrap(), "propio");
        assert_eq!(variable(&sol, "CODEX_HOME"), cuenta.to_str());
        assert_ne!(
            variable(&sol, "RTK_DB_PATH"),
            variable(&segundo, "RTK_DB_PATH")
        );
        assert!(sol.escritura_rw.contains(&intento.espacio.0));
        let ruta = intento.espacio.0.clone();
        drop(intento);
        assert!(!ruta.exists());
    }

    #[test]
    fn hook_limita_tipos_de_comando_y_usa_la_ruta_absoluta_de_rtk() {
        use std::{
            io::Write,
            os::unix::fs::PermissionsExt,
            process::{Command, Stdio},
        };

        let (base, _) = solicitud();
        let binario = base.0.join("rtk de prueba");
        fs::write(
            &binario,
            r#"#!/bin/sh
printf '%s' '{"hookSpecificOutput":{"updatedInput":{"command":"rtk git status"}}}'
"#,
        )
        .unwrap();
        fs::set_permissions(&binario, fs::Permissions::from_mode(0o700)).unwrap();
        for (comando, permitido) in [
            ("git status", true),
            ("bun test", true),
            ("cargo build --release", true),
            ("cat datos", false),
            ("head datos", false),
            ("tail datos", false),
            ("git status && cat datos", false),
            ("bun -e codigo", false),
            ("make deploy", false),
            ("git push", false),
        ] {
            let mut hijo = Command::new("/usr/bin/perl")
                .args(["-e", include_str!("hook.pl")])
                .arg(&binario)
                .arg(citar_shell(binario.to_str().unwrap()))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .unwrap();
            let evento = serde_json::json!({"tool_input": {"command": comando}});
            write!(hijo.stdin.take().unwrap(), "{evento}").unwrap();
            let salida = hijo.wait_with_output().unwrap();
            assert!(salida.status.success(), "{comando}");
            if permitido {
                let evento: serde_json::Value = serde_json::from_slice(&salida.stdout).unwrap();
                assert_eq!(
                    evento["hookSpecificOutput"]["updatedInput"]["command"],
                    format!("{} git status", citar_shell(binario.to_str().unwrap()))
                );
            } else {
                assert!(salida.stdout.is_empty(), "{comando}");
            }
        }
    }

    #[test]
    fn bloquea_los_hooks_de_la_raiz_original_de_un_worktree() {
        let (base, mut sol) = solicitud();
        let repo = base.0.join("original");
        let datos = base.0.join("datos");
        let commit = crate::safe_git::inicializar_repo_desechable(&repo).unwrap();
        let fase = crate::fases_git::FaseWorktree::crear(
            &datos,
            &repo,
            &uuid::Uuid::new_v4().to_string(),
            &commit,
        )
        .unwrap();
        fs::create_dir(repo.join(".codex")).unwrap();
        fs::write(repo.join(".codex/hooks.json"), "original").unwrap();
        sol.cwd = fase.ruta().into();
        let intento = IntentoRtk::configurar(Path::new("/usr/bin/true"), &mut sol);
        let denegada = sol.denegadas.contains(&repo.join(".codex"));
        fase.eliminar_todo(&datos);
        assert!(intento.is_some() && denegada);
    }

    #[test]
    fn lee_el_ahorro_del_json_y_tolera_resultados_ausentes() {
        assert_eq!(tokens_json(r#"{"summary":{"total_saved":55}}"#), Some(55));
        assert_eq!(tokens_json(r#"{"summary":{"total_saved":0}}"#), Some(0));
        assert_eq!(tokens_json(r#"{"summary":{"total_saved":-1}}"#), None);
        assert_eq!(tokens_json("salida inesperada"), None);
    }

    #[test]
    #[ignore = "requiere sandbox-exec fuera del sandbox anfitrión"]
    fn seatbelt_bloquea_lectura_y_escritura_del_hook_del_worktree() {
        let (_base, mut sol) = solicitud();
        let ruta = sol.cwd.join(".codex/hooks.json");
        fs::write(&ruta, "privado").unwrap();
        let _intento = IntentoRtk::configurar(Path::new("/usr/bin/true"), &mut sol).unwrap();
        sol.args = vec!["-c".into(), "if read x < .codex/hooks.json; then exit 2; fi; if echo x > .codex/hooks.json; then exit 3; fi; echo protegido".into()];
        let salida = AislamientoMacOs.ejecutar(&sol).unwrap();
        assert_eq!(salida.exit_code, 0, "{}", salida.stderr);
        assert_eq!(salida.stdout.trim(), "protegido");
        assert_eq!(fs::read_to_string(ruta).unwrap(), "privado");
    }
}
