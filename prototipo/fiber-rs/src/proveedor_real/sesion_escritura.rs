use super::*;

impl ProveedorMisionReal {
    /// Ejecuta una sesión de escritura con su consigna ya armada y comprueba lo que dejó.
    pub(super) fn implementar_con_consigna(
        &self, asignacion: &AsignacionMision, objetivo: &str, consigna: String, ciclo: u32,
        chat: Option<&crate::chat_nuevo::Sesion>,
    ) -> Result<SalidaImplementador, String> {
        let tarea = self.tarea_modulos.clone().unwrap_or_else(|| crate::contratos::Tarea {
            repo: self.config.worktree.clone(), copia: self.config.worktree.clone(),
            base_commit: self.base_commit.clone().unwrap_or_default(),
            tarea_id: asignacion.id.clone(), objetivo: objetivo.into(), archivos: vec![],
        });
        let resultado = (|| {
        self.verificar_no_cancelado()?;
        let mut tarea = tarea.clone();
        tarea.archivos = asignacion.write_scope.clone();
        let (informacion, hallazgos) = crate::contratos::motor::con_contexto(
            self.contexto_modulos.clone(),
            || crate::contratos::modulos().preparar(&tarea),
        );
        crate::contratos::exigir_bien(&hallazgos)?;
        let mut prompt = crate::turno_operador::con_notas(consigna + &nota_pedido_repetido(&self.config.worktree, self.pedido_aceptado.as_deref()), &self.turno) + &informacion;
        if self.preparador_dependencias.is_some() {
            prompt.push_str("\nNo escribas lockfiles a mano. Quimera genera los archivos de bloqueo reales al instalar las dependencias antes de las pruebas y la auditoría.");
        }
        let mut sol = construir_solicitud_rol(&self.config, &asignacion.agent, RolAgente::Implementacion, &prompt)?;
        if !crate::dependencias_stack::instalacion_en_fase() { sol.env.push(("QUIMERA_DEPENDENCIAS_FIJAS".into(), "1".into())); }
        let mcp = crate::contratos::motor::con_contexto(
            self.contexto_modulos.clone(),
            || crate::biblioteca::config_mcp_activa(&tarea.copia, &asignacion.agent),
        )?;
        crate::biblioteca::ajustar_args_mcp(
            &mut sol.args,
            mcp.as_ref().map(|(ruta, servidores)| (ruta.as_path(), servidores.as_slice())),
        )?;
        aplicar_modelo(&mut sol, &asignacion.agent, asignacion.config.as_ref().unwrap_or(&ConfigModelo::default()));
        sol.timeout_ms = self.timeout_ms;
        sol.silence_timeout_ms = self.silence_timeout_ms;
        sol.env.extend(self.turno.secretos.iter().filter(|s| s.destino == "implementador").map(|s| (s.nombre.clone(), s.valor.as_str().to_string())));
        let dependencias_antes = dependencias::capturar(&self.config.worktree)?;
        let antes = instantanea_archivos(&self.config.worktree)?;
        crate::cerebro::preguntas::preparar(&self.config.worktree)?;
        let rol = if ciclo == 0 { "implementer" } else { "reparación" };
        if let Some(chat) = chat { chat.comenzar(&prompt); }
        let salida = self.ejecutar_agente_con_chat(&mut sol, &asignacion.agent, rol, chat)?;
        *self.aviso_sin_cambios.lock().map_err(|e| e.to_string())? = matches!(asignacion.agent.as_str(), "agy" | "antigravity")
            .then(|| comando_negado(&salida.stdout)).flatten()
            .map(|comando| format!("Antigravity {MARCA_COMANDO_NEGADO}: {}", sanear_texto(&comando, 200)));
        self.restaurar_dependencias(&dependencias_antes)?;
        if let Some(paquete) = crate::dependencias_stack::solicitud(&format!("{}\n{}", salida.stdout, textos_jsonl(&salida.stdout).collect::<Vec<_>>().join("\n"))) { return Err(format!("NECESITA_DEPENDENCIA: {paquete}")); }
        let terminal = evento_terminal::analizar(&asignacion.agent, &salida);
        if !terminal.es_exito() {
            let detalle = terminal.motivo().unwrap_or("");
            crate::cerebro::lecciones::implementacion(Some(&tarea), &asignacion.write_scope,
                Some(&format!("El CLI falló (código {}, motivo: {detalle}).\n{}\n{}", salida.exit_code, salida.stdout, salida.stderr)))?;
        }

        let despues = instantanea_archivos(&self.config.worktree)?;
        let archivos: Vec<String> = antes.keys().chain(despues.keys())
            .filter(|ruta| antes.get(*ruta) != despues.get(*ruta))
            .cloned().collect::<std::collections::BTreeSet<_>>()
            .into_iter().collect();
        crate::secretos::revisar_archivos(&self.config.worktree, &archivos)?;
        let alcance = self.alcance_actual();
        let archivos: Vec<String> = archivos.into_iter()
            .filter(|r| !crate::generados::omitible(&self.config.worktree, r, &alcance)).collect();
        let tarea = crate::contratos::Tarea { archivos: archivos.clone(), ..tarea };
        let hallazgos_fin = crate::contratos::motor::con_contexto(
            self.contexto_modulos.clone(),
            || crate::contratos::modulos().comprobar(&tarea),
        );
        crate::contratos::exigir_bien(&hallazgos_fin)?;

        self.verificar_no_cancelado()?;
        if !terminal.es_exito() && salida.exit_code == 0 {
            return Err(error_de_salida_terminal("IMPLEMENTER", salida.exit_code, &terminal, &salida.stdout, &salida.stderr));
        }
        if terminal.es_exito() {
            if let Some(pregunta) = crate::cerebro::preguntas::recoger(&self.config.worktree)? {
                let alcance = crate::scope_audit::auditar_alcance(&archivos, &asignacion.write_scope);
                if !alcance.ok { return Err(format!("SCOPE_VIOLATION: pregunta con cambios fuera de alcance: {:?}", alcance.violations)); }
                return Err(pregunta);
            }
        }

        Ok(SalidaImplementador {
            archivos_modificados: archivos,
            exit_code: salida.exit_code,
        })
        })();
        crate::cerebro::lecciones::implementacion(Some(&tarea), &asignacion.write_scope,
            resultado.as_ref().err().map(String::as_str))?;
        resultado
    }
}
