//! Preparación aprobada del worktree (ver `crate::preparacion`) para el candidato de pruebas y las fases.

use std::path::Path;

use super::ProveedorMisionReal;
use crate::isolation::SolicitudAislada;
use crate::preparacion::{envolver, Cierre, Plan};

impl ProveedorMisionReal {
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
        envolver(self.preparacion.as_ref(), worktree, self.aislamiento.as_ref(), &self.cancelado, &canario, proteger, cuerpo)
    }
}
