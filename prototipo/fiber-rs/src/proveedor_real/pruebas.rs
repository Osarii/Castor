mod bun;
use super::*;

impl ProveedorMisionReal {
    pub(super) fn sonda_canario(&self, candidato: &Path, tmp: &Path, pruebas: &SolicitudAislada) -> Result<(), String> {
        let oyente = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?;
        oyente.set_nonblocking(true).map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?;
        let puerto = oyente.local_addr().map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: listener: {e}"))?.port();
        let fuera = candidato.with_extension(format!("fiber-canary-{}", Uuid::new_v4()));
        let script = r#"
if [ -f "$1/.git" ]; then cat "$1/.git" >/dev/null 2>&1; else cat "$1/.git/HEAD" >/dev/null 2>&1; fi && echo READ_OK || echo READ_FAIL
touch "$2/canary" && echo TMP_OK || { echo TMP_FAIL; ls -ld "$2" >&2; }
touch "$3" 2>/dev/null && echo OUTSIDE_ALLOWED || echo OUTSIDE_DENIED
/usr/bin/nc -z -w 2 127.0.0.1 "$4" >/dev/null 2>&1
echo NET_TRIED
echo ORCHESTOR_CANARY_V1
"#;
        let mut sol = pruebas.clone();
        sol.modo = ModoAislamiento::ContenedorEstricto;
        sol.limpiar_descendientes = false;
        sol.programa = "/bin/sh".into();
        sol.args = vec!["-c".into(), script.into(), "canary".into(), candidato.to_string_lossy().into_owned(), tmp.to_string_lossy().into_owned(), fuera.to_string_lossy().into_owned(), puerto.to_string()];
        let resultado = {
            let _etapa = self.registro_actividad.as_ref().map(|(data, mision)|
                crate::actividad_corrida::EtapaActividad::iniciar(data, mision, "pruebas", None));
            self.aislamiento.ejecutar_cancelable(&sol, &self.cancelado)
        };
        let creado_fuera = fuera.exists();
        if creado_fuera { let _ = fs::remove_file(&fuera); }
        let salida = resultado.map_err(|e| format!("TEST_SANDBOX_CANARY_FAILED: {e}"))?;
        let esperado = ["READ_OK", "TMP_OK", "OUTSIDE_DENIED", "NET_TRIED"];
        let observado: Vec<_> = salida.stdout.lines().collect();
        let inicio = Instant::now();
        let red_permitida = loop {
            match oyente.accept() {
                Ok(_) => break true,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    if inicio.elapsed() >= Duration::from_millis(300) { break false; }
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(e) => return Err(format!("TEST_SANDBOX_CANARY_FAILED: accept: {e}")),
            }
        };
        if red_permitida { return Err("TEST_SANDBOX_CANARY_FAILED: network allowed".into()); }
        if salida.exit_code != 0 || creado_fuera || !test_canary_expected(&salida.stdout)
            || !esperado.iter().all(|v| observado.contains(v)) {
            return Err(format!("TEST_SANDBOX_CANARY_FAILED: exit={} fuera={} stdout={:?} stderr={:?}", salida.exit_code, creado_fuera, salida.stdout, salida.stderr));
        }
        Ok(())
    }

}

impl ProveedorMisionReal {
    pub(crate) fn con_comando_pruebas(mut self, comando: Result<Vec<String>, String>) -> Self {
        self.comando_pruebas = comando;
        self
    }

    pub(super) fn probar_candidato(&self, repo: &Path, ruta_candidato: &Path, archivos: &[String]) -> Result<ResultadoPruebasAisladas, String> {
        let rastreados = git_seguro_crudo(ruta_candidato, &["ls-files", "-z"])?;
        let mut rutas: Vec<String> = rastreados
            .split_terminator('\0')
            .map(str::to_string)
            .collect();
        for archivo in archivos {
            let origen = ruta_segura(repo, archivo)?;
            let destino = ruta_segura(ruta_candidato, archivo)?;
            match fs::read(&origen) {
                Ok(bytes) => {
                    fs::create_dir_all(destino.parent().ok_or("CANDIDATE_PATH_INVALID")?)
                        .map_err(|e| format!("CANDIDATE_COPY: {e}"))?;
                    fs::write(&destino, bytes).map_err(|e| format!("CANDIDATE_COPY: {e}"))?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    if destino.exists() {
                        fs::remove_file(&destino).map_err(|e| format!("CANDIDATE_DELETE: {e}"))?;
                    }
                }
                Err(e) => return Err(format!("CANDIDATE_SOURCE: {e}")),
            }
            rutas.push(archivo.clone());
        }
        rutas.sort();
        rutas.dedup();
        if !crate::dependencias_stack::instalacion_en_fase() { crate::dependencias_stack::reutilizar_modulos(repo, ruta_candidato)?; }
        self.preparar_dependencias(ruta_candidato, false)?;
        self.exigir_instalacion(ruta_candidato)?;
        let snapshot_instalado = if self.preparador_dependencias.is_some() {
            let base = self.base_commit.as_deref().ok_or("CANDIDATE_BASE_UNAVAILABLE")?;
            let alcance = self.alcance_actual();
            let (origen, _) = crate::evidence::SnapshotAuditoria::capturar(repo, base, &alcance)?;
            let (candidato, _) = crate::evidence::SnapshotAuditoria::capturar(ruta_candidato, base, &alcance)?;
            if origen.arbol != candidato.arbol {
                return Err("El candidato difiere del contenido generado por la instalación".into());
            }
            rutas.extend(crate::safe_git::archivos_modificados(ruta_candidato)?);
            Some(candidato)
        } else { None };
        rutas.extend(self.archivos_instalados());
        rutas.sort();
        rutas.dedup();
        // Compilar las pruebas regenera estos archivos: no cuentan como un cambio del candidato.
        let alcance = self.alcance_actual();
        rutas.retain(|r| !crate::generados::omitible(ruta_candidato, r, &alcance));
        // La huella se toma después de generar los lockfiles autorizados.
        let antes = huella_candidato(ruta_candidato, &rutas)?;
        let tmp = ruta_candidato.join(".fiber-tmp");
        fs::create_dir(&tmp).map_err(|e| format!("TEST_TMPDIR_CREATE: {e}"))?;
        self.verificar_no_cancelado()?;
        self.recoger_fase(ruta_candidato, "despues")?;
        let comando = self.comando_pruebas.as_ref().map_err(Clone::clone)?;
        let argv_base = if comando.is_empty() {
            let comando = crate::contexto_proyecto::comando_pruebas(ruta_candidato).ok_or("TESTS_COMMAND_EMPTY")?;
            crate::trusted_runner::argv_pruebas(&comando)?
        } else {
            comando.clone()
        };
        let (cwd_paquete, argv_paquete) = crate::trusted_runner::resolver_raiz_paquete(&argv_base, ruta_candidato, archivos)?;
        let paralelo = bun::preparar(&argv_paquete, &cwd_paquete);
        let argv = if paralelo.is_some() { vec!["bun".into(), "test".into()] } else { crate::trusted_runner::preparar_argv_pruebas(&argv_paquete, &cwd_paquete)? };
        let (programa, args) = argv.split_first().ok_or("TESTS_COMMAND_EMPTY")?;
        let mut sol = SolicitudAislada {
            limpiar_descendientes: true,
            programa: programa.clone(),
            args: args.to_vec(),
            cwd: cwd_paquete,
            lectura_rx: vec![ruta_candidato.to_path_buf()],
            escritura_rw: vec![ruta_candidato.to_path_buf()],
            permitir_red: false,
            modo: ModoAislamiento::Pruebas,
            denegadas: vec![], permitir_llavero_agy: false,
            env: vec![
                ("LANG".into(), "C".into()),
                ("TMPDIR".into(), tmp.to_string_lossy().into_owned()),
                // Cargo lista con git los archivos de un paquete con build.rs y lee ~/.config/git/ignore;
                // la caja niega HOME y ese error corta la compilación de cualquier proyecto Tauri.
                ("XDG_CONFIG_HOME".into(), tmp.to_string_lossy().into_owned()),
                ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into()),
                ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                (
                    "CARGO_TARGET_DIR".into(),
                    ruta_candidato.join("target").to_string_lossy().into_owned(),
                ),
            ],
            timeout_ms: self.timeout_ms, silence_timeout_ms: self.silence_timeout_ms,
        };
        if self.exigir_canario { self.sonda_canario(ruta_candidato, &tmp, &sol)?; }
        sol.env.extend(self.turno.secretos.iter().filter(|s| s.destino == "pruebas").map(|s| (s.nombre.clone(), s.valor.as_str().to_string())));
        let ejecutar = |sol: &SolicitudAislada| {
            self.verificar_no_cancelado()?;
            let resultado = self.aislamiento.ejecutar_cancelable(sol, &self.cancelado);
            if huella_candidato(ruta_candidato, &rutas)? != antes {
                return Err("CANDIDATE_CHANGED_DURING_TESTS".into());
            }
            if let Some(snapshot) = &snapshot_instalado {
                snapshot.exigir_tras_pruebas(ruta_candidato, &self.alcance_actual(), &rutas)?;
            }
            resultado
        };
        // Propagar el error de la corrida antes de que la limpieza o la revisión final puedan taparlo.
        let (salida, aviso) = bun::correr(&mut sol, paralelo, ejecutar)?;
        if let Some(snapshot) = snapshot_instalado {
            // Fiber creó este TMPDIR después del snapshot; no es contenido del agente.
            match fs::remove_dir_all(&tmp) {
                Ok(()) => {},
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {},
                Err(e) => return Err(format!("TEST_TMPDIR_REMOVE: {e}")),
            }
            snapshot.exigir_tras_pruebas(ruta_candidato, &self.alcance_actual(), &rutas)?;
        }
        Ok(resultado_pruebas(salida, aviso))
    }
}

fn resultado_pruebas(salida: crate::isolation::SalidaAislada, aviso: &str) -> ResultadoPruebasAisladas {
    let ok = salida.exit_code == 0;
    let texto_pruebas = if salida.stdout.is_empty() {
        salida.stderr
    } else if !salida.stderr.is_empty() {
        format!("{}\n{}", salida.stdout, salida.stderr)
    } else {
        salida.stdout
    };
    let (passed, failed) = parsear_conteo_pruebas(&texto_pruebas).unwrap_or((0, 0));
    ResultadoPruebasAisladas {
        ok,
        passed,
        failed,
        output: format!("{aviso}{texto_pruebas}"),
    }
}

