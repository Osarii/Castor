use super::*;
#[derive(Default)]
pub(super) struct Historial(Option<(String, Vec<u8>, u32)>);
impl Historial {
    fn observar(&mut self, causa: String, huella: Option<Vec<u8>>) -> u32 {
        let Some(h) = huella else { self.0 = None; return 0 };
        let n = self.0.as_ref().filter(|(c, previa, _)| c == &causa && previa == &h).map_or(1, |(_, _, n)| n.saturating_add(1));
        self.0 = Some((causa, h, n)); n
    }
}

pub(super) fn registrar(p: &ProveedorMisionReal, m: &ManifiestoMision, a: &AsignacionMision, ciclo: u32, motivo: &str) {
    let Some((data, run)) = &p.registro_actividad else { return };
    // Hash del contenido, incluidos archivos nuevos; los nombres iguales no prueban estancamiento.
    let huella = (|| -> Result<Vec<u8>, String> {
        let mut hash = Sha256::new();
        let mut rutas = archivos_modificados(&p.config.worktree)?; rutas.sort();
        for ruta in rutas {
            hash.update((ruta.len() as u64).to_le_bytes());
            hash.update(ruta.as_bytes());
            let abs = p.config.worktree.join(&ruta);
            if abs.is_symlink() {
                hash.update(b"enlace");
                hash.update(fs::read_link(&abs).map_err(|e| e.to_string())?.as_os_str().as_encoded_bytes());
            } else if abs.exists() {
                hash.update(b"archivo");
                hash.update(fs::metadata(&abs).map_err(|e| e.to_string())?.len().to_le_bytes());
                let mut f = fs::File::open(abs).map_err(|e| e.to_string())?;
                let mut bloque = [0; 8192];
                use std::io::Read;
                loop { let n = f.read(&mut bloque).map_err(|e| e.to_string())?; if n == 0 { break } hash.update(&bloque[..n]); }
            } else { hash.update(b"eliminado"); }
        }
        Ok(hash.finalize().to_vec())
    })();
    let repeticiones = p.historial_reparacion.lock().ok().map(|mut historial|
        historial.observar(crate::secretos::redactar(motivo), huella.ok())).unwrap_or(0);
    crate::registro_fallos::registrar_reparacion(data, run, m, a, motivo, repeticiones, ciclo);
}

#[cfg(test)] mod tests {
    use super::Historial;
    #[test] fn misma_causa_tres_veces_y_cambio_de_contenido_reinicia() {
        let mut h = Historial::default();
        for n in 1..=3 { assert_eq!(h.observar("prueba falló".into(),Some(vec![1])),n); }
        assert_eq!(h.observar("prueba falló".into(),Some(vec![2])),1);
        assert_eq!(h.observar("otra causa".into(),Some(vec![2])),1);
        assert_eq!(h.observar("prueba falló".into(),Some(vec![2])),1);
    }
    #[test] fn huella_desconocida_no_prueba_estancamiento() {
        let mut h = Historial::default();
        assert_eq!(h.observar("fallo".into(),Some(vec![1])),1);
        assert_eq!(h.observar("fallo".into(),None),0);
        assert_eq!(h.observar("fallo".into(),Some(vec![1])),1);
    }
}
