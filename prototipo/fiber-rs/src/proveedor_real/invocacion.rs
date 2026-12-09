use super::*;
use crate::registro_agentes::{self, AgenteCli};

impl ProveedorMisionReal {
    pub(crate) fn redactar_cierre(&self, prompt: &str, modelo: Option<crate::mission::ConfigModelo>) -> Result<String, String> {
        let mut sol = crate::agents::construir_solicitud_rol(&self.config, "claude", crate::agents::RolAgente::Revision, prompt)?;
        // El contexto ya está en la solicitud. El agente no necesita herramientas ni acceder al repo.
        sol.args.splice(0..0, ["--tools".into(), String::new()]);
        if let Some(modelo) = modelo.as_ref() { crate::agents::aplicar_modelo(&mut sol, "claude", modelo); }
        sol.timeout_ms = self.timeout_ms;
        sol.silence_timeout_ms = self.silence_timeout_ms;
        let salida = self.ejecutar_agente(&mut sol, "claude", "cierre")?;
        let terminal = evento_terminal::analizar("claude", &salida);
        if !terminal.es_exito() {
            return Err(error_de_salida_terminal("CIERRE", salida.exit_code, &terminal, &salida.stdout, &salida.stderr));
        }
        Ok(texto_final("claude", &salida.stdout))
    }

    pub(super) fn ejecutar_agente(&self, sol: &mut SolicitudAislada, agente: &str, rol: &str) -> Result<crate::isolation::SalidaAislada, String> {
        let data = super::super::cerebro::datos().or_else(|| self.registro_actividad.as_ref().map(|(d, _)| d.join("cerebro")));
        crate::cerebro::cupos::ejecutar(data.as_deref(), &self.config, agente, rol, sol, |sol| {
            let activa = self.iniciar_invocacion(agente, rol);
            self.emitir_invocacion(agente, rol, "invocacion_inicio", None, None, None, None);
            let _etapa = self.registro_actividad.as_ref().map(|(data, mision)|
                crate::actividad_corrida::EtapaActividad::iniciar(data, mision, "invocacion", Some(&activa)));
            let mut informe = crate::api_cli::Informe::default();
            let salida = if rol == "redactor" { self.ejecutar_con_autenticacion(sol, agente, rol, &|_| {}, &mut informe) }
                else { self.ejecutar_sin_control(sol, agente, rol, &mut informe) };
            let uso = match &salida {
                Ok(s) => self.registrar_recibo(agente, rol, sol, s.exit_code, activa.start_ms, &s.stdout, informe.costo),
                Err(_) => self.registrar_recibo(agente, rol, sol, -1, activa.start_ms, "", informe.costo),
            };
            if rol != "redactor" {
                let duracion = self.vivo.t0.elapsed().as_millis() as u64 - activa.start_ms;
                let (cuerpo, codigo) = match &salida {
                    Ok(s) => (None, Some(s.exit_code)),
                    Err(error) => (Some(error.clone()), None),
                };
                self.emitir_invocacion(agente, rol, "fin", cuerpo, codigo, Some(duracion), uso.as_ref());
            }
            if let Some(motivo) = informe.detener { return Err(motivo.into()); }
            salida
        }).and_then(|salida| {
            if let EstadoTerminal::Cuota { motivo, hasta } = evento_terminal::analizar(agente, &salida) {
                return Err(crate::cuota_espera::formatear_error(agente, hasta, &motivo));
            }
            Ok(salida)
        })
    }

    fn emitir_invocacion(&self, agente: &str, rol: &str, tipo: &str, cuerpo: Option<String>, codigo: Option<i32>, duracion_ms: Option<u64>, uso: Option<&crate::provider_usage::UsoProveedor>) {
        let Some((data, mision)) = &self.registro_actividad else { return; };
        let paso = crate::actividad_corrida::PasoActividad {
            id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(), tipo: tipo.into(),
            titulo: format!("{agente} · {rol}"), subtitulo: None, ruta: None, duracion_ms,
            fallo: false, en_curso: tipo != "fin", cuerpo_tipo: cuerpo.as_ref().map(|_| "texto".into()), cuerpo,
            comando: None, codigo_salida: codigo, rol: Some(rol.into()), agente: Some(agente.into()),
            ts: None, truncado: false,
        };
        if let Err(error) = crate::actividad_corrida::agregar_eventos_con_uso(data, mision, &[paso], uso) {
            eprintln!("No se pudo registrar actividad de misión {mision}: {error}");
        }
    }

    fn ejecutar_sin_control(&self, sol: &SolicitudAislada, agente: &str, rol: &str, informe: &mut crate::api_cli::Informe) -> Result<crate::isolation::SalidaAislada, String> {
        std::thread::scope(|scope| {
            let (fin, esperar) = std::sync::mpsc::channel::<()>();
            if let Some((data, mision)) = &self.registro_actividad {
              scope.spawn(move || {
                let mut anteriores: BTreeMap<String, String> = BTreeMap::new();
                let mut cambios = super::cambios_worktree::CambiosWorktree::nuevo(&sol.cwd);
                loop {
                    let terminado = !matches!(esperar.recv_timeout(std::time::Duration::from_millis(500)), Err(std::sync::mpsc::RecvTimeoutError::Timeout));
                    if let Some(base) = self.base_commit.as_ref().filter(|_| cambios.leer_diff(terminado)) {
                        match crate::evidence::diff_fase(&sol.cwd, base) {
                            Ok(mut diffs) => {
                                for (path, patch) in &anteriores {
                                    if !patch.is_empty() && !diffs.iter().any(|d| &d.path == path) {
                                        diffs.push(crate::evidence::DiffArchivo { path: path.clone(), patch: String::new(), added_lines: 0, removed_lines: 0, truncated: false, resumen: false });
                                    }
                                }
                                for diff in diffs {
                                    if anteriores.get(&diff.path) == Some(&diff.patch) { continue; }
                                    anteriores.insert(diff.path.clone(), diff.patch.clone());
                                    let paso = crate::actividad_corrida::PasoActividad {
                                        id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(),
                                        tipo: "archivo".into(), titulo: format!("{agente} · {rol}"),
                                        subtitulo: diff.truncated.then(|| "Diff truncado a 32 KiB".into()),
                                        ruta: Some(diff.path), duracion_ms: None, fallo: false, en_curso: !terminado,
                                        cuerpo_tipo: Some("diff".into()), cuerpo: Some(diff.patch), comando: None, codigo_salida: None,
                                        rol: Some(rol.into()), agente: Some(agente.into()), ts: None, truncado: diff.truncated,
                                    };
                                    if let Err(e) = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]) {
                                        eprintln!("No se pudo registrar diff de misión {mision}: {e}");
                                    }
                                }
                            },
                            Err(e) => eprintln!("No se pudo leer diff de misión {mision}: {e}"),
                        }
                    }
                    if terminado { break; }
                }
              });
            }
            let salida = self.ejecutar_con_autenticacion(sol, agente, rol, &|linea| {
                if !linea.trim().is_empty() { self.emitir_invocacion(agente, rol, "salida", Some(linea.to_owned()), None, None, None); }
            }, informe);
            let _ = fin.send(());
            salida
        })
    }

    fn ejecutar_con_autenticacion(&self, sol: &SolicitudAislada, agente: &str, rol: &str, emitir: &(dyn Fn(&str) + Send + Sync), informe: &mut crate::api_cli::Informe) -> Result<crate::isolation::SalidaAislada, String> {
        if agente == "personalizado" {
            let mut salida = self.aislamiento.ejecutar_cancelable(sol, &self.cancelado)?;
            if salida.exit_code == 0 { salida.stdout = crate::agente_personalizado::extraer(sol.env.iter().find(|(k, _)| k == "QUIMERA_SALIDA_JSON").map(|(_, v)| v.as_str()), &salida.stdout)?; }
            return Ok(salida);
        }
        let registro = self.contexto_modulos.as_ref().and_then(|c| Some(crate::api_cli::Registro {
                datos: c.datos_dir.as_deref()?,
                proyecto: c.proyecto_id.as_deref()?,
                informe,
            }));
        if !matches!(agente, "agy" | "antigravity") {
            if crate::revision_api::admite(agente) {
                return crate::revision_api::ejecutar(sol, agente, registro, &self.cancelado);
            }
            return crate::api_cli::ejecutar_con_respaldo(sol, agente, registro, |sol, emitir| {
                self.aislamiento.ejecutar_cancelable_con_lineas(sol, &self.cancelado, &|_, linea| emitir(linea))
            }, emitir, rol != "cierre");
        }
        let aborto = AtomicBool::new(self.cancelado.load(Ordering::SeqCst));
        let autenticacion = AtomicBool::new(false);
        let avisos = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let (fin, esperar) = std::sync::mpsc::channel::<()>();
            let aborto_ref = &aborto;
            // El indicador de la corrida pertenece al operador: solo se copia, nunca se borra.
            scope.spawn(move || {
                while matches!(esperar.recv_timeout(std::time::Duration::from_millis(50)), Err(std::sync::mpsc::RecvTimeoutError::Timeout)) {
                    if self.cancelado.load(Ordering::SeqCst) { aborto_ref.store(true, Ordering::SeqCst); }
                }
            });
            let salida = self.aislamiento.ejecutar_cancelable_con_lineas(sol, &aborto, &|_, linea| {
                if linea.contains("Authentication required. Please visit the URL to log in:")
                    || linea.contains("Waiting for authentication (timeout 60s)...")
                    || linea.contains("Or, paste the authorization code here and press Enter:") {
                    avisos.store(true, Ordering::SeqCst);
                }
                if linea.contains("AGY_AUTH_REQUIRED") || (avisos.load(Ordering::SeqCst)
                    && (linea.starts_with("http") || linea.contains("oauth-callback"))) {
                    autenticacion.store(true, Ordering::SeqCst);
                    aborto.store(true, Ordering::SeqCst);
                }
                if !avisos.load(Ordering::SeqCst) && !autenticacion.load(Ordering::SeqCst) { emitir(linea); }
            });
            let _ = fin.send(());
            if self.cancelado.load(Ordering::SeqCst) {
                Err("RUN_CANCELLED: corrida cancelada por el operador".into())
            } else if autenticacion.load(Ordering::SeqCst) {
                Err("AGY_AUTH_REQUIRED: Antigravity no tiene sesión iniciada; inicia sesión una vez y vuelve a lanzar".into())
            } else { salida }
        })
    }

    /// Marca el inicio de una invocación con su desplazamiento desde el inicio de la corrida.
    pub(super) fn iniciar_invocacion(&self, agent: &str, role: &str) -> InvocacionActiva {
        let activa = InvocacionActiva { agent: agent.into(), role: role.into(), start_ms: self.vivo.t0.elapsed().as_millis() as u64 };
        if let Ok(mut g) = self.vivo.activa.lock() {
            *g = Some(activa.clone());
        }
        activa
    }

    pub(super) fn verificar_no_cancelado(&self) -> Result<(), String> {
        if self.cancelado.load(Ordering::SeqCst) {
            return Err("RUN_CANCELLED: corrida cancelada por el operador".into());
        }
        Ok(())
    }

    fn registrar_recibo(&self, agent: &str, role: &str, sol: &SolicitudAislada, exit_code: i32, start_ms: u64, stdout: &str, costo_api: Option<crate::api_costos::CostoApi>) -> Option<crate::provider_usage::UsoProveedor> {
        let exe = Path::new(&sol.programa)
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| sol.programa.to_string());
        let fin = self.vivo.t0.elapsed().as_millis() as u64;
        let modelo = sol.args.windows(2).find(|a| matches!(a[0].as_str(), "--model" | "-m"))
            .map(|a| a[1].clone())
            .or_else(|| crate::provider_usage::modelo_reportado(agent, stdout));
        if let Ok(mut a) = self.vivo.activa.lock() { *a = None; }
        let uso = registro_agentes::agente(agent).and_then(|a| a.uso(stdout));
        if let Ok(mut g) = self.vivo.recibos.lock() {
            g.push(ReciboInvocacion {
                agent: agent.into(),
                role: role.into(),
                executable: exe,
                exit_code,
                termination: "CONFIRMED".into(),
                start_ms: Some(start_ms),
                end_ms: Some(fin),
                uso: uso.clone(),
                modelo,
                costo_api,
                fecha_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64),
            });
        }
        uso
    }

    pub(super) fn alcance_actual(&self) -> Vec<String> {
        self.authorized_files.lock().map(|g| g.clone()).unwrap_or_default()
    }

    pub(super) fn registrar_ampliacion_pruebas(&self, archivos: &[String]) {
        let mut agregados = Vec::new();
        if let Ok(mut g) = self.authorized_files.lock() {
            for ruta in archivos {
                if crate::alcance_pruebas::es_archivo_prueba(ruta) && !g.contains(ruta) {
                    g.push(ruta.clone());
                    agregados.push(ruta.clone());
                }
            }
        }
        if let Some((data, mision)) = &self.registro_actividad {
            for ruta in agregados {
                let mensaje = crate::alcance_pruebas::mensaje_autorizacion(&ruta);
                let paso = crate::actividad_corrida::PasoActividad {
                    id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(),
                    tipo: "alcance_pruebas".into(),
                    titulo: mensaje.clone(),
                    subtitulo: None,
                    ruta: Some(ruta),
                    duracion_ms: None,
                    fallo: false,
                    en_curso: false,
                    cuerpo_tipo: Some("texto".into()),
                    cuerpo: Some(mensaje),
                    comando: None,
                    codigo_salida: None,
                    rol: None,
                    agente: None,
                    ts: None,
                    truncado: false,
                };
                let _ = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]);
            }
        }
    }
}
