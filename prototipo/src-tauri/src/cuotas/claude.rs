use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::{BufRead, BufReader}, path::Path, time::UNIX_EPOCH};

pub(super) const SESION: u64 = 5 * 60 * 60;
pub(super) const SEMANA: u64 = 7 * 24 * 60 * 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UsoLocal {
    pub(super) ultimas_cinco_horas: u64,
    pub(super) ultimos_siete_dias: u64,
    /// Tokens por modelo en cada ventana, para estimar el costo equivalente por API.
    #[serde(default)]
    pub(super) modelos_cinco_horas: Vec<UsoModelo>,
    #[serde(default)]
    pub(super) modelos_siete_dias: Vec<UsoModelo>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UsoModelo {
    pub(super) modelo: String,
    pub(super) entrada: u64,
    pub(super) salida: u64,
    pub(super) cache_lectura: u64,
    pub(super) cache_escritura: u64,
}

/// Acumula tokens por modelo para las ventanas de 5 horas y 7 días.
#[derive(Default)]
pub(super) struct Acumulado {
    cinco: std::collections::BTreeMap<String, [u64; 4]>,
    siete: std::collections::BTreeMap<String, [u64; 4]>,
    pub(super) hay_uso: bool,
}

impl Acumulado {
    /// `tokens` = [entrada sin caché, salida, escritura de caché, lectura de caché].
    pub(super) fn sumar(&mut self, modelo: &str, edad: u64, tokens: [u64; 4]) {
        if edad > SEMANA { return; }
        let clave = if modelo.trim().is_empty() { "desconocido".to_string() } else { modelo.trim().to_string() };
        let agregar = |mapa: &mut std::collections::BTreeMap<String, [u64; 4]>| {
            let total = mapa.entry(clave.clone()).or_default();
            for (t, v) in total.iter_mut().zip(tokens) { *t = t.saturating_add(v); }
        };
        agregar(&mut self.siete);
        if edad <= SESION { agregar(&mut self.cinco); }
    }

    pub(super) fn uso(self) -> Option<UsoLocal> {
        if !self.hay_uso { return None; }
        let lista = |mapa: std::collections::BTreeMap<String, [u64; 4]>| mapa.into_iter()
            .map(|(modelo, [entrada, salida, cache_escritura, cache_lectura])| UsoModelo { modelo, entrada, salida, cache_lectura, cache_escritura })
            .collect::<Vec<_>>();
        let suma = |v: &[UsoModelo]| v.iter().fold(0u64, |a, m| a.saturating_add(m.entrada).saturating_add(m.salida).saturating_add(m.cache_lectura).saturating_add(m.cache_escritura));
        let cinco = lista(self.cinco);
        let siete = lista(self.siete);
        Some(UsoLocal { ultimas_cinco_horas: suma(&cinco), ultimos_siete_dias: suma(&siete), modelos_cinco_horas: cinco, modelos_siete_dias: siete })
    }
}

#[derive(Deserialize)]
struct Linea {
    timestamp: String,
    message: Mensaje,
}

#[derive(Deserialize)]
struct Mensaje {
    id: String,
    #[serde(default)]
    model: String,
    usage: Tokens,
}

#[derive(Deserialize)]
struct Tokens {
    input_tokens: u64,
    output_tokens: u64,
    #[serde(default)]
    cache_creation_input_tokens: u64,
    #[serde(default)]
    cache_read_input_tokens: u64,
}

#[derive(Default)]
struct Registro {
    mensajes: HashMap<String, (u64, [u64; 4], String)>,
    hay_uso: bool,
}

impl Registro {
    fn agregar(&mut self, linea: &str, ahora: u64) {
        let Ok(Linea { timestamp, message }) = serde_json::from_str(linea) else { return };
        // Claude Code escribe timestamps UTC con fracciones de segundo.
        let fecha = timestamp.as_bytes();
        if !fecha.is_ascii() || fecha.get(10) != Some(&b'T') || !timestamp.ends_with('Z') || message.id.is_empty() {
            return;
        }
        let Some(segundos) = fiber_rs::objetivos::parsear_tiempo_rfc3339(&timestamp) else { return };
        if segundos > ahora { return; }
        self.hay_uso = true;
        if ahora - segundos > SEMANA { return; }
        let u = message.usage;
        let cantidades = [u.input_tokens, u.output_tokens, u.cache_creation_input_tokens, u.cache_read_input_tokens];
        let (fecha, tokens, modelo) = self.mensajes.entry(message.id).or_insert((segundos, cantidades, message.model.clone()));
        *fecha = (*fecha).min(segundos);
        if modelo.is_empty() { *modelo = message.model; }
        for (total, valor) in tokens.iter_mut().zip(cantidades) { *total = (*total).max(valor); }
    }

    fn total(self, ahora: u64) -> Option<UsoLocal> {
        let mut acumulado = Acumulado { hay_uso: self.hay_uso, ..Acumulado::default() };
        for (fecha, tokens, modelo) in self.mensajes.into_values() {
            acumulado.sumar(&modelo, ahora - fecha, tokens);
        }
        acumulado.uso()
    }
}

pub(super) fn consultar(config: &Path, ahora: u64) -> Result<UsoLocal, String> {
    let mut registro = Registro::default();
    let mut pendientes = vec![config.join("projects")];
    while let Some(dir) = pendientes.pop() {
        let Ok(meta) = fs::symlink_metadata(&dir) else { continue };
        if !meta.is_dir() { continue; }
        let entradas = fs::read_dir(dir).map_err(|_| "No se pudo leer el historial local de Claude.")?;
        for entrada in entradas {
            let entrada = entrada.map_err(|_| "No se pudo leer una carpeta del historial de Claude.")?;
            let Ok(tipo) = entrada.file_type() else { continue };
            let ruta = entrada.path();
            if tipo.is_dir() { pendientes.push(ruta); continue; }
            if !tipo.is_file() || ruta.extension().and_then(|x| x.to_str()) != Some("jsonl") { continue; }
            let reciente = entrada.metadata().ok().and_then(|m| m.modified().ok())
                .and_then(|fecha| fecha.duration_since(UNIX_EPOCH).ok())
                .is_none_or(|fecha| fecha.as_secs() >= ahora.saturating_sub(SEMANA));
            if !reciente && registro.hay_uso { continue; }
            let archivo = fs::File::open(ruta).map_err(|_| "No se pudo abrir un registro local de Claude.")?;
            for linea in BufReader::new(archivo).lines() {
                let linea = linea.map_err(|_| "No se pudo leer un registro local de Claude.")?;
                registro.agregar(&linea, ahora);
                if !reciente && registro.hay_uso { break; }
            }
        }
    }
    registro.total(ahora).ok_or_else(|| "No hay registros de tokens legibles en los proyectos locales de este perfil de Claude.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_ventanas_utc_y_deduplica_bloques_y_subagentes() {
        let dir = std::env::temp_dir().join(format!("claude-uso-{}", uuid::Uuid::new_v4()));
        let proyecto = dir.join("projects/proyecto");
        fs::create_dir_all(proyecto.join("sesion/subagents")).unwrap();
        let ahora = fiber_rs::objetivos::parsear_tiempo_rfc3339("2026-12-06T12:00:00Z").unwrap();
        let linea = |id, timestamp, salida| serde_json::json!({
            "timestamp": timestamp, "message": {"id": id, "usage": {
                "input_tokens": 2, "output_tokens": salida, "cache_creation_input_tokens": 3, "cache_read_input_tokens": 5
            }}
        }).to_string();
        fs::write(proyecto.join("sesion.jsonl"), [
            linea("a", "2026-12-06T07:00:00.100Z", 1),
            linea("b", "2026-12-04T02:00:00Z", 3),
            linea("vieja", "2026-11-28T12:00:00Z", 89),
            linea("futura", "2026-12-06T12:00:01Z", 100),
            "{".into(),
        ].join("\n")).unwrap();
        fs::write(proyecto.join("sesion/subagents/agente.jsonl"), linea("a", "2026-12-06T07:00:00.200Z", 4)).unwrap();
        let uso = consultar(&dir, ahora).unwrap();
        assert_eq!((uso.ultimas_cinco_horas, uso.ultimos_siete_dias), (14, 27));
        assert_eq!(uso.modelos_cinco_horas, vec![UsoModelo { modelo: "desconocido".into(), entrada: 2, salida: 4, cache_lectura: 5, cache_escritura: 3 }]);
        assert_eq!(uso.modelos_siete_dias[0].salida, 7);
        assert!(consultar(&dir.join("otro"), ahora).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}

#[cfg(test)]
mod pruebas_modelo {
    use super::*;
    #[test]
    fn separa_el_uso_por_modelo_para_estimar_el_costo() {
        let dir = std::env::temp_dir().join(format!("claude-modelos-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(dir.join("projects/p")).unwrap();
        let ahora = fiber_rs::objetivos::parsear_tiempo_rfc3339("2026-12-06T12:00:00Z").unwrap();
        let linea = |id: &str, modelo: &str, ts: &str| serde_json::json!({"timestamp": ts, "message": {"id": id, "model": modelo, "usage": {"input_tokens": 10, "output_tokens": 1}}}).to_string();
        fs::write(dir.join("projects/p/s.jsonl"), [
            linea("1", "claude-opus-5-5", "2026-12-06T11:00:00Z"),
            linea("2", "claude-sonnet-5-5", "2026-12-06T11:30:00Z"),
            linea("3", "claude-sonnet-5-5", "2026-12-03T11:30:00Z"),
        ].join("\n")).unwrap();
        let uso = consultar(&dir, ahora).unwrap();
        assert_eq!(uso.modelos_cinco_horas.iter().map(|m| (m.modelo.as_str(), m.entrada)).collect::<Vec<_>>(), [("claude-opus-5-5", 10), ("claude-sonnet-5-5", 10)]);
        assert_eq!(uso.modelos_siete_dias.iter().find(|m| m.modelo == "claude-sonnet-5-5").unwrap().entrada, 20);
        fs::remove_dir_all(dir).unwrap();
    }
}
