//! Despacho y reconciliación de tareas autorizadas.
use super::*;
use super::intento::{aplicar_resultado, completar_evidencia, evidencia_fallida, registrar_intento};

/// Ejecuta una iteración completa del trabajador de objetivos persistentes.
pub fn paso(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
) -> Result<(), String> {
    paso_filtrado(store, ejecutor, data_dir, misiones, None).map(|_| ())
}

/// Devuelve si se reservó y ejecutó una tarea del objetivo autorizado.
pub fn paso_objetivo(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
    objetivo_id: &str,
) -> Result<bool, String> {
    paso_filtrado(store, ejecutor, data_dir, misiones, Some(objetivo_id))
}

fn paso_filtrado(
    store: &mut dyn ObjetivosStore,
    ejecutor: &dyn EjecutorMision,
    data_dir: &Path,
    misiones: &MisionesActivas,
    objetivo_id: Option<&str>,
) -> Result<bool, String> {
    let ahora_secs = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();

    let mut objetivos = store.listar()?;
    if ejecutor.destrabador_disponible() {
        for o in &objetivos {
            if objetivo_id.is_none_or(|id| o.id == id) {
                if let Err(e) = crate::destrabador::procesar(store, ejecutor, data_dir, misiones, &o.id) {
                    eprintln!("Destrabador: {e}");
                }
            }
        }
        objetivos = store.listar()?;
    }

    // 1. Aplicar vencimientos automáticos de objetivos
    for o in &objetivos {
        if !o.vencido && !o.cancelado && o.vencio(ahora_secs) {
            store.cambiar(&o.id, "plazo_vencido", &mut |obj| {
                obj.vencido = true;
                obj.pausado = true;
                Ok(())
            })?;
        }
    }

    // 2. Si hay ejecuciones pendientes o bloqueadas que impiden nuevos despachos
    let mut proyectos_en_vuelo = std::collections::BTreeSet::new();
    let mut activas_en_curso = 0;
    for o in &objetivos {
        if !o.ejecucion_automatica() && objetivo_id.is_none_or(|id| o.id == id)
            && o.tareas.iter().any(|t| t.estado == EstadoTarea::Bloqueada) {
            return Ok(false);
        }
        for t in &o.tareas {
            if t.estado == EstadoTarea::EnCurso {
                activas_en_curso += 1;
                if let Some(m) = t.entrada.variantes.get(t.variante) {
                    if let Some(pid) = m.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                        proyectos_en_vuelo.insert(pid.to_string());
                    }
                }
            }
        }
    }

    if activas_en_curso >= misiones.limite() {
        return Ok(false);
    }

    // 3. Buscar la siguiente tarea lista para ser despachada
    for o in &objetivos {
        if objetivo_id.is_some_and(|id| o.id != id) {
            continue;
        }
        if o.pausado || o.cancelado || o.vencido {
            continue;
        }
        if usa_copias_de_fase(o, misiones) {
            if super::concurrente::paso_concurrente(store, ejecutor, data_dir, misiones, &o.id)? {
                return Ok(true);
            }
            continue;
        }
        if o.politica.modo == Modo::Supervisado && o.tareas.iter().any(|t| t.estado == EstadoTarea::EnCurso) {
            continue;
        }

        for i in 0..o.tareas.len() {
            if !o.lista(i) || !o.en_horario(ahora_secs) {
                continue;
            }

            let tarea = &o.tareas[i];
            let variante = match tarea.entrada.variantes.get(tarea.variante) {
                Some(v) => v,
                None => {
                    let tid = tarea.entrada.id.clone();
                    let idx = tarea.variante;
                    store.cambiar(&o.id, "variante_invalida", &mut |obj| {
                        if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                            t.estado = EstadoTarea::Fallida;
                            t.motivo = format!("BLOQUEO: variante {idx} no disponible para la tarea '{tid}'");
                        }
                        Ok(())
                    })?;
                    continue;
                }
            };
            let pid = match variante.manifiesto.pointer("/project/id").and_then(Value::as_str) {
                Some(p) => p,
                None => continue,
            };

            if proyectos_en_vuelo.contains(pid) || !misiones.disponible(pid) {
                continue;
            }

            if !o.permite_intento(i) {
                let tid = tarea.entrada.id.clone();
                if o.presupuesto_agotado() { fallar_por_presupuesto(store, &o.id, &tid)?; }
                continue;
            }

            // Exigir base confirmada si tiene dependencias
            if !tarea.entrada.depende_de.is_empty() && tarea.base_integrada.is_none() {
                let tid = tarea.entrada.id.clone();
                store.cambiar(&o.id, "integracion_pendiente", &mut |obj| {
                    if let Some(t) = obj.tareas.iter_mut().find(|t| t.entrada.id == tid) {
                        t.estado = EstadoTarea::EsperandoAprobacion;
                        t.motivo = "BLOQUEO: confirme una base Git que incluya las dependencias".into();
                    }
                    Ok(())
                })?;
                continue;
            }

            // REGISTRO DEL INTENTO ANTES DE DESPACHAR
            let run_id = Uuid::new_v4().to_string();
            let agente_nombre = variante.agente.clone();
            let cuentas_tarea = crate::fase_concurrencia::cuenta_para_tarea(o, i);
            let mision_id_para_ejecutar = run_id.clone();

            let mut manifiesto: ManifiestoMision = serde_json::from_value(variante.manifiesto.clone())
                .map_err(|e| format!("Manifiesto inválido en despacho: {e}"))?;
            validar_manifiesto(&manifiesto)?;
            let repo = Path::new(&manifiesto.project.repo);
            if let Some(ajuste) = &tarea.ajuste_proximo_intento {
                if let Some(alcance) = &ajuste.alcance {
                    for rutas in [&manifiesto.authorized_files, alcance] {
                        crate::evidence::SnapshotAuditoria::capturar(repo, &manifiesto.project.base_commit, rutas)?;
                    }
                }
                ajuste.preparar(&mut manifiesto)?;
            }
            let repo = Path::new(&manifiesto.project.repo);
            let identidad_git_antes = identidad_git_fase(repo);
            let archivos_antes = crate::safe_git::archivos_modificados(repo);
            let reserva = match misiones.reservar_en_almacen(pid, data_dir, &run_id) {
                Ok(reserva) => reserva,
                Err(_) => continue,
            };

            manifiesto.turno = registrar_intento(store, &o.id, i, &mision_id_para_ejecutar, &agente_nombre, ahora_secs, &manifiesto, None)?;
            manifiesto.turno.fallo_pruebas_anterior = super::intento::contexto_pruebas(data_dir, tarea, &manifiesto);
            manifiesto.turno.notas.extend(super::intento::pista_comando_negado(data_dir, tarea, &manifiesto));
            manifiesto.turno.secretos = crate::secretos::tomar(&o.id, &tarea.entrada.id, &mision_id_para_ejecutar);
            let _prestamo = crate::secretos::Prestamo::de(&mision_id_para_ejecutar);

            // Ejecución de la tarea con EjecutorMision
            let resultado_ejecucion = ejecutor.ejecutar_manifiesto_con_cuenta(
                &manifiesto, &mision_id_para_ejecutar, &reserva.cancelar,
                [cuentas_tarea[0].as_deref(), cuentas_tarea[1].as_deref(), cuentas_tarea[2].as_deref()], data_dir,
            );

            let mut evidencia = resultado_ejecucion.unwrap_or_else(|err| {
                evidencia_fallida(&mision_id_para_ejecutar, &manifiesto, err)
            });
            completar_evidencia(&mut evidencia, repo, archivos_antes, &identidad_git_antes,
                tarea.entrada.prueba_aceptacion.as_deref());
            let alcance = evidencia.alcance_con_instalacion(&manifiesto.authorized_files);
            crate::generados::limpiar_evidencia(&mut evidencia, repo, &alcance);
            crate::secretos::redactar_evidencia(&mut evidencia);

            // Guardar la evidencia final en `objetivos-resultados/`
            if let Err(e) = guardar_resultado(data_dir, &evidencia) {
                store.cambiar(&o.id, "resultado_sin_guardar", &mut |obj| {
                    obj.liquidar_intento(i, &evidencia, Some(data_dir));
                    if evidencia.receipts.is_empty() {
                        crate::mensajes_cola::devolver_sin_recibos(obj, &mision_id_para_ejecutar);
                    }
                    Ok(())
                })?;
                return Err(e);
            }

            // Reconciliar y procesar resultado final en el store
            #[cfg(test)]
            crate::banco_caidas::abortar_en("transicion");
            store.cambiar(&o.id, "resultado_intento", &mut |obj| {
                aplicar_resultado(obj, i, &evidencia, &manifiesto, &mision_id_para_ejecutar, &identidad_git_antes, None,
                    reserva.cancelar.load(std::sync::atomic::Ordering::SeqCst), data_dir)
            })?;

            return Ok(true);
        }
    }

    Ok(false)
}

/// `true` si las fases del objetivo trabajan en su propia copia y no en la carpeta del proyecto.
pub fn usa_copias_de_fase(o: &Objetivo, misiones: &MisionesActivas) -> bool {
    let ajuste_con_checkpoint = o.tareas.iter().enumerate().any(|(i, t)|
        (t.ajuste_proximo_intento.is_some() && t.checkpoint.is_some() || !t.destrabador.recursos.is_empty()) && o.lista(i));
    o.ejecucion_automatica() || super::concurrente::limite_efectivo(o, misiones) > 1 || ajuste_con_checkpoint
}

pub(super) fn fallar_por_presupuesto(store: &mut dyn ObjetivosStore, id: &str, tid: &str) -> Result<(), String> {
    store.cambiar(id, "presupuesto_agotado", &mut |obj| {
        if obj.presupuesto_agotado() {
            if let Some(i) = obj.tareas.iter().position(|t| t.entrada.id == tid) {
                if obj.lista(i) && !obj.permite_intento(i) { obj.fallar_por_presupuesto(i); }
            }
        }
        Ok(())
    }).map(|_| ())
}

pub(super) fn misma_identidad_git(antes: &Result<(String, String), String>, despues: &Result<(String, String), String>) -> bool {
    match (antes, despues) {
        (Ok(antes), Ok(despues)) => antes == despues,
        // Sin repositorio legible en ambos momentos no hay nada que comparar; si solo uno falla, la fase se rechaza.
        (Err(_), Err(_)) => true,
        _ => false,
    }
}

pub(super) fn identidad_git_fase(repo: &Path) -> Result<(String, String), String> {
    Ok((
        crate::safe_git::head_sha(repo)?,
        crate::safe_git::git_seguro(repo, &["symbolic-ref", "--quiet", "HEAD"])
            .unwrap_or_else(|_| "(detached)".into()),
    ))
}

pub(super) fn salida_prueba_exitosa(salida: &str, nombre: &str) -> bool {
    salida.lines().any(|linea| {
        let linea = linea.trim();
        linea.contains(nombre)
            && !linea.to_ascii_lowercase().contains("ignored")
            && (linea.contains("... ok")
                || linea.starts_with('✓')
                || linea.starts_with('√')
                || linea.to_ascii_lowercase().contains(" passed")
                || linea.to_ascii_lowercase().contains(" pass "))
    })
}

#[cfg(test)]
mod tests {
    use super::{misma_identidad_git, salida_prueba_exitosa};

    #[test]
    fn parser_solo_acepta_salida_reconocible() {
        assert!(salida_prueba_exitosa("test fase::aceptacion ... ok", "fase::aceptacion"));
        assert!(!salida_prueba_exitosa("test fase::aceptacion ... ignored", "fase::aceptacion"));
        assert!(!salida_prueba_exitosa("texto sin formato reconocible", "fase::aceptacion"));
    }

    #[test]
    fn identidad_git_cambiada_o_inconsistente_rechaza_la_fase() {
        let inicial = Ok(("a".into(), "main".into()));
        assert!(misma_identidad_git(&inicial, &inicial));
        assert!(!misma_identidad_git(&inicial, &Ok(("b".into(), "main".into()))));
        assert!(!misma_identidad_git(&inicial, &Ok(("a".into(), "otra".into()))));
        assert!(!misma_identidad_git(&inicial, &Err("git no disponible".into())));
        assert!(!misma_identidad_git(&Err("git no disponible".into()), &inicial));
        assert!(misma_identidad_git(&Err("a".into()), &Err("b".into())));
    }
}
