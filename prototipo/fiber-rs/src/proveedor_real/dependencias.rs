use super::*;

pub(super) fn capturar(repo: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    let rutas = git_seguro(repo, &["ls-files", "--cached", "--others", "--exclude-standard", "-z"])?;
    rutas.split_terminator('\0').filter(|r| crate::dependencias_stack::es_dependencia(r))
        .map(|r| {
            let p = crate::scope_audit::ruta_sin_enlaces(repo, r)?;
            match fs::read(p) {
                Ok(b) => Ok(Some((r.to_owned(), b))),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e.to_string()),
            }
        }).filter_map(|r| r.transpose()).collect()
}

impl ProveedorMisionReal {
    pub(super) fn restaurar_dependencias(&self, antes: &BTreeMap<String, Vec<u8>>) -> Result<(), String> {
        if crate::dependencias_stack::instalacion_en_fase() { return Ok(()); }
        let repo = &self.config.worktree;
        let despues = capturar(repo)?;
        for ruta in antes.keys().chain(despues.keys()).collect::<std::collections::BTreeSet<_>>() {
            if antes.get(ruta) == despues.get(ruta) { continue; }
            let p = crate::scope_audit::ruta_sin_enlaces(repo, ruta)?;
            match antes.get(ruta) {
                Some(bytes) => fs::write(p, bytes).map_err(|e| e.to_string())?,
                None => fs::remove_file(p).map_err(|e| e.to_string())?,
            }
            let mensaje = format!("Cambio rechazado en {ruta}: las dependencias pertenecen a Quimera. La fase continúa con el código permitido.");
            if let Some((data, run)) = &self.registro_actividad {
                crate::actividad_corrida::agregar_eventos(data, run, &[crate::actividad_corrida::PasoActividad {
                    id: Uuid::new_v4().to_string(), tipo:"dependencias_protegidas".into(), titulo:mensaje,
                    subtitulo:None, ruta:Some(ruta.to_string()), duracion_ms:None, fallo:false, en_curso:false,
                    cuerpo_tipo:None, cuerpo:None, comando:None, codigo_salida:None, rol:None, agente:None, ts:None, truncado:false,
                }])?;
            }
        }
        Ok(())
    }
}

pub(super) fn instantanea_archivos(repo: &Path) -> Result<BTreeMap<String, Vec<u8>>, String> {
    archivos_modificados(repo)?
        .into_iter()
        .map(|ruta| {
            let archivo = ruta_segura(repo, &ruta)?;
            let huella = hash_archivo_streaming(&archivo)?;
            Ok((ruta, huella))
        })
        .collect()
}
