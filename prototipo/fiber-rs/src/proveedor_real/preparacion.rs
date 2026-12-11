//! Preparación aprobada del worktree (ver `crate::preparacion`) para el candidato de pruebas y las fases.

use std::path::Path;

use super::ProveedorMisionReal;
use crate::isolation::SolicitudAislada;
use crate::preparacion::{envolver, Cierre, Plan};

impl ProveedorMisionReal {
    pub(super) fn preparar_dependencias(&self, worktree: &Path) -> Result<(), String> {
        let Some(preparador) = &self.preparador_dependencias else { return Ok(()); };
        let resultado = (|| {
            let Some(plan) = preparador(worktree)? else { return Ok(()); };
            let git_antes = crate::preparacion::git_file(worktree)?;
            let canario = |sol: &SolicitudAislada, tmp: &Path| {
                if !self.exigir_canario { return Ok(()); }
                let mut sin_red = sol.clone();
                sin_red.permitir_red = false;
                self.sonda_canario(worktree, tmp, &sin_red)
            };
            let etapa = self.registro_actividad.as_ref().map(|(data, mision)|
                crate::actividad_corrida::EtapaActividad::iniciar(data, mision, "dependencias", None));
            let resultado = crate::preparacion::ejecutar(&plan, worktree, self.aislamiento.as_ref(), &self.cancelado, false, &canario);
            if let Some(etapa) = etapa { etapa.registrar_fin("Instalación de dependencias", resultado.is_err()); }
            resultado?;
            if crate::preparacion::git_file(worktree)? != git_antes {
                return Err("cambió el archivo .git de la copia".into());
            }
            Ok(())
        })();
        resultado.map_err(|e: String| format!("PREPARACION_FALLIDA: No se pudieron instalar las dependencias: {e}"))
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
        let plan = self.preparacion.as_ref();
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
