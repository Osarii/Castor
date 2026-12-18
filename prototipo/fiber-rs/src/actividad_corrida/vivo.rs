use super::{agregar_eventos, PasoActividad};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, path::{Path, PathBuf}, sync::{LazyLock, Mutex}, time::{Instant, SystemTime, UNIX_EPOCH}};

type Clave = (PathBuf, String);
static ACTIVOS: LazyLock<Mutex<HashMap<Clave, (uuid::Uuid, PasoVivo)>>> = LazyLock::new(Mutex::default);

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PasoVivo {
    pub tipo: String,
    pub inicio_ms: u64,
    pub agente: Option<String>,
    pub rol: Option<String>,
}

pub(crate) struct EtapaActividad {
    clave: Clave,
    id: uuid::Uuid,
    inicio: Instant,
}

impl EtapaActividad {
    pub(crate) fn iniciar(data: &Path, mision: &str, tipo: &str, invocacion: Option<&crate::evidence::InvocacionActiva>) -> Self {
        let clave = (data.to_path_buf(), mision.to_owned());
        let paso = PasoVivo {
            tipo: tipo.into(),
            inicio_ms: SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis() as u64,
            agente: invocacion.map(|activa| activa.agent.clone()),
            rol: invocacion.map(|activa| activa.role.clone()),
        };
        let id = uuid::Uuid::new_v4();
        ACTIVOS.lock().unwrap_or_else(|e| e.into_inner()).insert(clave.clone(), (id, paso));
        Self { clave, id, inicio: Instant::now() }
    }

    pub(crate) fn registrar_fin(&self, titulo: &str, fallo: bool) {
        self.registrar_fin_con_causa(titulo, fallo, None);
    }

    pub(crate) fn registrar_fin_con_causa(&self, titulo: &str, fallo: bool, causa: Option<&str>) {
        let paso = PasoActividad {
            id: self.id.to_string(), tipo: "etapa".into(), titulo: titulo.into(),
            subtitulo: None, ruta: None, duracion_ms: Some(self.inicio.elapsed().as_millis() as u64),
            fallo, en_curso: false, cuerpo_tipo: causa.map(|_| "texto".into()), cuerpo: causa.map(crate::secretos::redactar), comando: None,
            codigo_salida: None, rol: None, agente: None, ts: None, truncado: false,
        };
        if let Err(error) = agregar_eventos(&self.clave.0, &self.clave.1, &[paso]) {
            eprintln!("No se pudo registrar el fin de la etapa de {}: {error}", self.clave.1);
        }
    }
}

impl Drop for EtapaActividad {
    fn drop(&mut self) {
        let mut activos = ACTIVOS.lock().unwrap_or_else(|e| e.into_inner());
        if activos.get(&self.clave).is_some_and(|(id, _)| *id == self.id) {
            activos.remove(&self.clave);
        }
    }
}

pub(crate) fn leer(data: &Path, mision: &str) -> Option<PasoVivo> {
    ACTIVOS.lock().unwrap_or_else(|e| e.into_inner()).get(&(data.to_path_buf(), mision.to_owned())).map(|(_, paso)| paso.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn etapa_fallida_entrega_el_diagnostico_al_detalle_del_paso() {
        let dir = std::env::temp_dir().join(format!("actividad-causa-{}", uuid::Uuid::new_v4()));
        let etapa = EtapaActividad::iniciar(&dir, "m1", "captura_despues", None);
        let causa = "ARRANQUE_FALLIDO: comando=bun --bun run dev; causa=exit 7;";
        etapa.registrar_fin_con_causa("Levantó la app para la captura", true, Some(causa));
        let lectura = super::super::leer(&dir, "m1", 0).unwrap();
        assert!(lectura.pasos[0].fallo);
        assert_eq!(lectura.pasos[0].cuerpo.as_deref(), Some(causa));
        drop(etapa);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn la_lectura_incremental_expone_la_etapa_aunque_no_haya_salida_y_la_limpia_al_cerrar() {
        let dir = std::env::temp_dir().join(format!("actividad-viva-{}", uuid::Uuid::new_v4()));
        let preparacion = EtapaActividad::iniciar(&dir, "m1", "dependencias", None);
        assert_eq!(super::super::leer(&dir, "m1", 0).unwrap().paso_vivo.unwrap().tipo, "dependencias");
        preparacion.registrar_fin("Dependencias instaladas", false);
        drop(preparacion);
        let invocacion = crate::evidence::InvocacionActiva { agent: "claude".into(), role: "supervisor".into(), start_ms: 10 };
        let guardia = EtapaActividad::iniciar(&dir, "m1", "invocacion", Some(&invocacion));
        let lectura = super::super::leer(&dir, "m1", 1).unwrap();
        assert!(lectura.pasos.is_empty());
        assert!(lectura.ultimo_evento_ms.is_some());
        let paso = lectura.paso_vivo.unwrap();
        assert_eq!(paso.agente.as_deref(), Some("claude"));
        assert_eq!(paso.rol.as_deref(), Some("supervisor"));
        assert!(paso.inicio_ms > 0);
        assert!(leer(&dir, "m2").is_none());
        drop(guardia);
        assert!(super::super::leer(&dir, "m1", 1).unwrap().paso_vivo.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
