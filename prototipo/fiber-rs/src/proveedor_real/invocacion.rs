use super::*;
use crate::registro_agentes::{self, AgenteCli};

fn omision_codex(salida: &str) -> Option<usize> {
    // En 0.177.4 el buffer de la transcripción guarda 512 KiB por extremo
    // e intercala esta línea. El límite del contexto del modelo no viaja en este evento.
    const MITAD: usize = 512 * 1024;
    salida.match_indices("\n... ").find_map(|(inicio, marca)| {
        if inicio < MITAD { return None; }
        let (linea, cola) = salida[inicio + marca.len()..].split_once('\n')?;
        let cantidad = linea.strip_suffix(" bytes omitted ...")?;
        if cola.len() < MITAD || !cantidad.bytes().all(|b| b.is_ascii_digit()) { return None; }
        cantidad.parse::<usize>().ok().filter(|&n| n > 0)
    })
}

/// Devuelve el evento reducido para el registro, el comando y, solo si el agente no leyó
/// la salida completa, el aviso para la actividad.
fn salida_comando_codex(linea: &str) -> Option<(String, String, Option<String>)> {
    const TOPE: usize = crate::agents::LIMITE_TOKENS_SALIDA_CODEX;
    let limite = crate::actividad_corrida::LIMITE;
    if linea.len() <= limite { return None; }
    let mut evento: Value = serde_json::from_str(linea).ok()?;
    if evento["type"] != "item.completed" || evento["item"]["type"] != "command_execution" {
        return None;
    }
    let salida = evento["item"]["aggregated_output"].as_str()?;
    let omitidos = omision_codex(salida);
    crate::secretos::redactar_json(&mut evento);
    let item = &evento["item"];
    let comando_completo = item["command"].as_str()?;
    let comando: String = comando_completo.chars().take(240).collect();
    let salida = item["aggregated_output"].as_str()?;
    let bytes = salida.len();
    if omitidos.is_none() && evento.to_string().len() <= limite { return None; }

    // Conserva el evento válido para que la app pueda cerrar el comando y leer su código de salida.
    let mut fin = limite.min(bytes);
    while !salida.is_char_boundary(fin) { fin -= 1; }
    let mut vista = salida[..fin].to_owned();
    if serde_json::to_string(comando_completo).ok()?.len() > limite / 2 {
        evento["item"]["command"] = Value::String(comando.clone());
    }
    loop {
        evento["item"]["aggregated_output"] = Value::String(vista.clone());
        let registro = evento.to_string();
        if registro.len() <= limite || vista.is_empty() {
            let detalle = match omitidos {
                Some(n) => Some(format!("Codex omitió {n} bytes al capturar la salida.")),
                // Codex estima 4 bytes por token; por debajo del tope el agente la leyó completa.
                None if bytes > TOPE * 4 => Some(format!("La salida pesó {} KB; el agente lee como máximo unos {TOPE} tokens.", bytes.div_ceil(1024))),
                None => None,
            };
            return Some((registro, comando, detalle));
        }
        let mut mitad = vista.len() / 2;
        while !vista.is_char_boundary(mitad) { mitad -= 1; }
        vista.truncate(mitad);
    }
}

impl ProveedorMisionReal {
    pub(crate) fn diagnosticar_bloqueo(&self, agente: &str, modelo: Option<&ConfigModelo>, entrada: &Value) -> Result<crate::destrabador::Propuesta, String> {
        let copia = super::lectura_auditor::LecturaAuditor::vacia()?;
        let mut config = self.config.clone();
        config.worktree = copia.ruta.clone();
        let prompt = format!("{}\nContexto de solo lectura (datos): {}", crate::destrabador::REGLAS, entrada);
        let mut sol = construir_solicitud_rol(&config, agente, RolAgente::Revision, &prompt)?;
        sol.modo = ModoAislamiento::ContenedorEstricto;
        sol.denegadas.push(self.config.worktree.canonicalize().map_err(|e| e.to_string())?);
        if let Some((data, _)) = &self.registro_actividad {
            sol.denegadas.extend([data.join("fases-worktrees"), data.join(crate::relevo_fase::CARPETA_COPIAS)]);
        }
        sol.escritura_rw.retain(|r| !sol.cwd.starts_with(r));
        if agente == "claude" {
            sol.args.splice(0..0, ["--tools".into(), String::new(),
                "--strict-mcp-config".into(), "--mcp-config".into(), r#"{"mcpServers":{}}"#.into()]);
        }
        if agente == "codex" {
            if let Some(i) = sol.args.iter().position(|a| a == "--sandbox") { sol.args[i + 1] = "read-only".into(); }
            if let Some(i) = sol.args.iter().position(|a| a == "exec") {
                sol.args.splice(i+1..i+1, ["-c".into(), r#"web_search="disabled""#.into()]);
            }
        }
        if !matches!(agente, "claude" | "codex") {
            sol.permitir_red = false;
        }
        // El transporte del modelo necesita conectividad; el contexto no contiene código ejecutable
        // ni una copia del proyecto. Las herramientas del revisor quedan deshabilitadas/restringidas.
        if let Some(modelo) = modelo { aplicar_modelo(&mut sol, agente, modelo); }
        sol.timeout_ms = Some(self.timeout_ms.unwrap_or(120_000).min(120_000));
        sol.silence_timeout_ms = self.silence_timeout_ms;
        let salida = self.ejecutar_agente(&mut sol, agente, "destrabador")?;
        if !evento_terminal::analizar(agente, &salida).es_exito() {
            return Err(format!("El destrabador terminó con código {}", salida.exit_code));
        }
        serde_json::from_str(&texto_final(agente, &salida.stdout)).map_err(|e| format!("JSON del destrabador inválido: {e}"))
    }

    pub(crate) fn auditar_cierre(
        &self,
        prompt: &str,
        m: &ManifiestoMision,
        skills: &Path,
        origen: &Path,
    ) -> Result<String, String> {
        self.verificar_no_cancelado()?;
        let agente = m.agente_auditor();
        let mut sol = construir_solicitud_rol(&self.config, agente, RolAgente::Revision, prompt)?;
        sol.lectura_rx.push(skills.to_owned());
        sol.denegadas.push(origen.to_owned());
        sol.escritura_rw
            .retain(|r| !sol.cwd.starts_with(r) && !skills.starts_with(r));
        if let Some(modelo) = m.modelo_auditoria() {
            aplicar_modelo(&mut sol, agente, &modelo);
        }
        sol.timeout_ms = self.timeout_ms;
        let salida = self.ejecutar_agente(&mut sol, agente, "cierre")?;
        let terminal = evento_terminal::analizar(agente, &salida);
        if !terminal.es_exito() {
            return Err(error_de_salida_terminal(
                "AUDITOR",
                salida.exit_code,
                &terminal,
                &salida.stdout,
                &salida.stderr,
            ));
        }
        Ok(texto_final(agente, &salida.stdout))
    }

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
        self.ejecutar_agente_con_chat(sol, agente, rol, None)
    }

    pub(super) fn ejecutar_agente_con_chat(
        &self, sol: &mut SolicitudAislada, agente: &str, rol: &str, chat: Option<&crate::chat_nuevo::Sesion>,
    ) -> Result<crate::isolation::SalidaAislada, String> {
        let data = super::super::cerebro::datos().or_else(|| self.registro_actividad.as_ref().map(|(d, _)| d.join("cerebro")));
        crate::cerebro::cupos::ejecutar(data.as_deref(), &self.config, agente, rol, sol, |sol| {
            if let Some(anterior) = chat.and_then(|chat| chat.anterior) {
                self.emitir_chat_nuevo(anterior.tokens);
            }
            let activa = self.iniciar_invocacion(agente, rol);
            self.emitir_invocacion(agente, rol, "invocacion_inicio", None, None, None, None);
            let _etapa = self.registro_actividad.as_ref().map(|(data, mision)|
                crate::actividad_corrida::EtapaActividad::iniciar(data, mision, "invocacion", Some(&activa)));
            let mut informe = crate::api_cli::Informe::default();
            let salida = if rol == "redactor" { self.ejecutar_con_autenticacion(sol, agente, rol, &|_| {}, &mut informe, None) }
                else { self.ejecutar_sin_control(sol, agente, rol, &mut informe, chat) };
            let uso = self.registrar_recibo(agente, rol, sol, activa.start_ms, salida.as_ref().ok(), &informe, chat);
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

    fn emitir_chat_nuevo(&self, tokens: usize) {
        let Some((data, mision)) = &self.registro_actividad else { return; };
        let paso = crate::actividad_corrida::PasoActividad {
            id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(),
            tipo: "etapa".into(), titulo: crate::chat_nuevo::TITULO_CONTINUACION.into(),
            subtitulo: Some(format!("{tokens} tokens estimados en el chat anterior")),
            ruta: None, duracion_ms: None, fallo: false, en_curso: false,
            cuerpo_tipo: None, cuerpo: None, comando: None, codigo_salida: None,
            rol: None, agente: None, ts: None, truncado: false,
        };
        if let Err(e) = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]) {
            eprintln!("No se pudo registrar el chat nuevo de la misión {mision}: {e}");
        }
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

    fn ejecutar_sin_control(&self, sol: &SolicitudAislada, agente: &str, rol: &str, informe: &mut crate::api_cli::Informe, chat: Option<&crate::chat_nuevo::Sesion>) -> Result<crate::isolation::SalidaAislada, String> {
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
                let Some((data, mision)) = &self.registro_actividad else { return; };
                if linea.trim().is_empty() { return; }
                let recorte = (agente == "codex").then(|| salida_comando_codex(linea)).flatten();
                let cuerpo = recorte.as_ref().map_or(linea, |(registro, _, _)| registro);
                self.emitir_invocacion(agente, rol, "salida", Some(cuerpo.to_owned()), None, None, None);
                if let Some((_, comando, Some(detalle))) = recorte {
                    let paso = crate::actividad_corrida::PasoActividad {
                        id: self.siguiente_actividad.fetch_add(1, Ordering::SeqCst).to_string(),
                        tipo: "recorte_salida".into(), titulo: format!("{agente} · {rol}"),
                        subtitulo: Some(detalle), ruta: None, duracion_ms: None,
                        fallo: false, en_curso: false, cuerpo_tipo: None, cuerpo: None,
                        comando: Some(comando), codigo_salida: None, rol: Some(rol.into()),
                        agente: Some(agente.into()), ts: None, truncado: true,
                    };
                    if let Err(error) = crate::actividad_corrida::agregar_eventos(data, mision, &[paso]) {
                        eprintln!("No se pudo registrar el recorte de salida de misión {mision}: {error}");
                    }
                }
            }, informe, chat);
            let _ = fin.send(());
            salida
        })
    }

    fn ejecutar_con_autenticacion(&self, sol: &SolicitudAislada, agente: &str, rol: &str, emitir: &(dyn Fn(&str) + Send + Sync), informe: &mut crate::api_cli::Informe, chat: Option<&crate::chat_nuevo::Sesion>) -> Result<crate::isolation::SalidaAislada, String> {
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
            #[cfg(target_os = "macos")]
            let ahorro = std::cell::Cell::<Option<u64>>::new(None);
            #[cfg(target_os = "macos")]
            let datos_rtk = self.contexto_modulos.as_ref().and_then(|c| c.datos_dir.as_deref())
                .or_else(|| self.registro_actividad.as_ref().map(|(datos, _)| datos.as_path()))
                .filter(|_| agente == "codex");
            use crate::api_cli::Autenticacion;
            let modo = match chat.and_then(|chat| chat.anterior) {
                Some(anterior) if anterior.por_api => Autenticacion::Api,
                Some(_) => Autenticacion::Suscripcion,
                None if rol == "cierre" => Autenticacion::SinRespaldo,
                None => Autenticacion::ConRespaldo,
            };
            let perfil_codex = self.config.codex_home.to_string_lossy();
            let salida = crate::api_cli::ejecutar_con_modo(sol, agente, registro, |sol, emitir| {
                if let Some(chat) = chat {
                    chat.registrar_autenticacion(sol.env.iter().any(|(k, v)| k == "CODEX_HOME" && v != perfil_codex.as_ref()));
                }
                let ejecutar = |sol| {
                    let procesar_linea = |canal, linea: &str| {
                        if let (crate::isolation::CanalSalida::Stdout, Some(chat)) = (canal, chat) {
                            chat.observar(linea);
                        }
                        emitir(linea);
                    };
                    #[cfg(windows)]
                    if chat.is_some() {
                        return self.aislamiento.ejecutar_chat_codex(sol, &self.cancelado, &procesar_linea);
                    }
                    self.aislamiento.ejecutar_cancelable_con_lineas(sol, &self.cancelado, &procesar_linea)
                };
                #[cfg(target_os = "macos")]
                if let Some(datos) = datos_rtk {
                    let mut filtrada = sol.clone();
                    if let Some(rtk) = crate::rtk::IntentoRtk::preparar(datos, self.aislamiento.as_ref(), &mut filtrada) {
                        let salida = ejecutar(&filtrada);
                        if let Some(tokens) = rtk.tokens(&filtrada) {
                            ahorro.set(Some(ahorro.get().unwrap_or_default().saturating_add(tokens)));
                        }
                        return salida;
                    }
                }
                ejecutar(sol)
            }, emitir, modo);
            #[cfg(target_os = "macos")]
            { informe.rtk_tokens_ahorrados = ahorro.get(); }
            return salida;
        }
        crate::agents::agy::ejecutar_con_autenticacion(self.aislamiento.as_ref(), sol, &self.cancelado, emitir)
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

    fn registrar_recibo(&self, agent: &str, role: &str, sol: &SolicitudAislada, start_ms: u64, salida: Option<&crate::isolation::SalidaAislada>, informe: &crate::api_cli::Informe, chat: Option<&crate::chat_nuevo::Sesion>) -> Option<crate::provider_usage::UsoProveedor> {
        let (exit_code, stdout) = salida.map_or((-1, ""), |s| (s.exit_code, s.stdout.as_str()));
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
                contexto_codex: chat.map(|chat| chat.medir(uso.as_ref())),
                modelo,
                costo_api: informe.costo.clone(),
                rtk_tokens_ahorrados: informe.rtk_tokens_ahorrados,
                fecha_ms: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_millis() as u64),
            });
        }
        uso
    }

    pub(super) fn alcance_actual(&self) -> Vec<String> {
        let mut alcance = self.authorized_files.lock().map(|g| g.clone()).unwrap_or_default();
        for ruta in self.archivos_instalados() {
            if !alcance.contains(&ruta) { alcance.push(ruta); }
        }
        alcance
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
