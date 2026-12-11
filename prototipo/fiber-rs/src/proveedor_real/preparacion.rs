//! Preparación aprobada del worktree (ver `crate::preparacion`) para el candidato de pruebas y las fases.

use std::path::Path;

use super::ProveedorMisionReal;
use crate::isolation::SolicitudAislada;
use crate::preparacion::{envolver, Cierre, Plan};

impl ProveedorMisionReal {
    pub(super) fn preparar_dependencias(&self, worktree: &Path, registrar: bool) -> Result<(), String> {
        // Obsoleto: el instalador del proyecto sustituye esta ruta.
        if !crate::dependencias_stack::instalacion_en_fase() { return Ok(()); }
        let Some(preparador) = &self.preparador_dependencias else { return Ok(()); };
        let resultado = (|| {
            let Some(instalacion) = preparador(worktree)? else { return Ok(()); };
            let git_antes = crate::preparacion::git_file(worktree)?;
            let antes = huellas_instalacion(worktree, &instalacion.archivos)?;
            let cambios_antes = huellas_instalacion(worktree, &crate::safe_git::archivos_modificados(worktree)?)?;
            let canario = |sol: &SolicitudAislada, tmp: &Path| {
                if !self.exigir_canario { return Ok(()); }
                let mut sin_red = sol.clone();
                sin_red.permitir_red = false;
                self.sonda_canario(worktree, tmp, &sin_red)
            };
            let etapa = self.registro_actividad.as_ref().map(|(data, mision)|
                crate::actividad_corrida::EtapaActividad::iniciar(data, mision, "dependencias", None));
            let resultado = crate::preparacion::ejecutar(&instalacion.plan, worktree, self.aislamiento.as_ref(), &self.cancelado, false, &canario);
            if let Some(etapa) = etapa { etapa.registrar_fin("Instalación de dependencias", resultado.is_err()); }
            resultado?;
            if crate::preparacion::git_file(worktree)? != git_antes {
                return Err("cambió el archivo .git de la copia".into());
            }
            let despues = huellas_instalacion(worktree, &instalacion.archivos)?;
            let cambios_despues = huellas_instalacion(worktree, &crate::safe_git::archivos_modificados(worktree)?)?;
            for ruta in cambios_antes.keys().chain(cambios_despues.keys()) {
                if cambios_antes.get(ruta) != cambios_despues.get(ruta) && !instalacion.archivos.contains(ruta) {
                    return Err(format!("La instalación cambió un archivo fuera del catálogo autorizado: {ruta}"));
                }
            }
            let mut registrados = self.archivos_instalacion.lock().map_err(|e| e.to_string())?;
            // El candidato independiente debe reproducir exactamente lo que se va a confirmar.
            if !registrar {
                for (ruta, huella) in despues.iter().filter(|(ruta, _)| {
                    registrados.contains_key(*ruta) || antes.get(*ruta) != despues.get(*ruta)
                }) {
                    if antes.get(ruta) != Some(huella) {
                        return Err(format!("El archivo {ruta} difiere del contenido generado por la instalación"));
                    }
                }
            } else {
                let versionables = crate::safe_git::archivos_modificados(worktree)?;
                for (ruta, huella) in despues {
                    // La instalación más reciente autoriza también las reparaciones del manifiesto.
                    if registrados.contains_key(&ruta)
                        || (versionables.contains(&ruta) && antes.get(&ruta) != Some(&huella)) {
                        registrados.insert(ruta, huella);
                    }
                }
            }
            Ok(())
        })();
        resultado.map_err(|e: String| format!("PREPARACION_FALLIDA: No se pudieron instalar las dependencias: {e}"))
    }

    pub(crate) fn archivos_instalados(&self) -> Vec<String> {
        if !crate::dependencias_stack::instalacion_en_fase() { return vec![]; }
        self.archivos_instalacion.lock().unwrap_or_else(|e| e.into_inner()).keys().cloned().collect()
    }

    pub(super) fn restaurar_archivos_instalados(&self, archivos: &[String]) -> Result<(), String> {
        if archivos.is_empty() { return Ok(()); }
        let instalacion = self.preparador_dependencias.as_ref()
            .ok_or("El checkpoint requiere instalación autorizada")?(&self.config.worktree)?
            .ok_or("Falta el plan de instalación del checkpoint")?;
        if archivos.iter().any(|ruta| !instalacion.archivos.contains(ruta)) {
            return Err("El checkpoint contiene archivos ajenos al gestor autorizado".into());
        }
        *self.archivos_instalacion.lock().map_err(|e| e.to_string())? = huellas_instalacion(&self.config.worktree, archivos)?;
        Ok(())
    }

    pub(super) fn exigir_instalacion(&self, repo: &Path) -> Result<(), String> {
        let registrados = self.archivos_instalacion.lock().map_err(|e| e.to_string())?;
        for (ruta, huella) in registrados.iter() {
            if huellas_instalacion(repo, &[ruta.clone()])?.get(ruta) != Some(huella) {
                return Err(format!("El archivo {ruta} cambió después de la instalación autorizada"));
            }
        }
        Ok(())
    }

    /// Plan ya verificado al inicio de la misión; no se vuelve a leer del disco.
    pub fn con_preparacion(mut self, plan: Option<Plan>) -> Self {
        self.preparacion = plan;
        self
    }

    pub(crate) fn envolver_preparacion<T>(
        &self, worktree: &Path, proteger: bool, cuerpo: impl FnOnce() -> Result<T, String>,
    ) -> Result<(T, Cierre), String> {
        // Antes de cada comando se comprueba el sandbox con una variante sin red de la misma solicitud.
        let canario = |sol: &SolicitudAislada, tmp: &Path| {
            if !self.exigir_canario { return Ok(()); }
            let mut sin_red = sol.clone();
            sin_red.permitir_red = false;
            self.sonda_canario(&sol.cwd, tmp, &sin_red)
        };
        let plan = self.preparacion.as_ref().filter(|_| crate::dependencias_stack::instalacion_en_fase());
        let tipo = plan.filter(|plan| !plan.preparacion.is_empty()).map(|plan| {
            if plan.preparacion.iter().any(|cmd| cmd == "bun install --frozen-lockfile --ignore-scripts") { "dependencias" }
            else { "preparacion" }
        });
        let mut etapa = self.registro_actividad.as_ref().zip(tipo).map(|((data, mision), tipo)|
            crate::actividad_corrida::EtapaActividad::iniciar(data, mision, tipo, None));
        let resultado = envolver(plan, worktree, self.aislamiento.as_ref(), &self.cancelado, &canario, proteger, || {
            if let Some(etapa) = etapa.take() { etapa.registrar_fin("Preparación de la copia de trabajo", false); }
            cuerpo()
        });
        if let Some(etapa) = etapa { etapa.registrar_fin("Preparación de la copia de trabajo", true); }
        resultado
    }
}

fn huellas_instalacion(repo: &Path, rutas: &[String]) -> Result<std::collections::BTreeMap<String, Vec<u8>>, String> {
    rutas.iter().map(|ruta| {
        let archivo = crate::scope_audit::ruta_sin_enlaces(repo, ruta)?;
        let mut huella = super::hash_archivo_streaming(&archivo)?;
        #[cfg(unix)]
        if let Ok(meta) = std::fs::metadata(&archivo) {
            use std::os::unix::fs::PermissionsExt;
            huella.extend_from_slice(&(meta.permissions().mode() & 0o111).to_le_bytes());
        }
        Ok((ruta.clone(), huella))
    }).collect()
}

pub(super) fn hash_archivo_streaming(archivo: &Path) -> Result<Vec<u8>, String> {
    use std::{fs, io::{BufReader, Read}};
    use sha2::{Digest, Sha256};
    let mut lector = match fs::File::open(archivo) {
        Ok(f) => BufReader::new(f),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(format!("IMPLEMENTER_FINGERPRINT: {e}")),
    };
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 16 * 1024];
    loop {
        let leidos = lector.read(&mut buf).map_err(|e| format!("IMPLEMENTER_FINGERPRINT: {e}"))?;
        if leidos == 0 { break; }
        hasher.update(&buf[..leidos]);
    }
    Ok(hasher.finalize().to_vec())
}
