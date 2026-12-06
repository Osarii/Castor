use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, io::{BufRead, BufReader}, path::Path, time::UNIX_EPOCH};

const SESION: u64 = 5 * 60 * 60;
const SEMANA: u64 = 7 * 24 * 60 * 60;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UsoLocal {
    ultimas_cinco_horas: u64,
    ultimos_siete_dias: u64,
}

#[derive(Deserialize)]
struct Linea {
    timestamp: String,
    message: Mensaje,
}

#[derive(Deserialize)]
struct Mensaje {
    id: String,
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
    mensajes: HashMap<String, (u64, [u64; 4])>,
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
        let (fecha, tokens) = self.mensajes.entry(message.id).or_insert((segundos, cantidades));
        *fecha = (*fecha).min(segundos);
        for (total, valor) in tokens.iter_mut().zip(cantidades) { *total = (*total).max(valor); }
    }

    fn total(self, ahora: u64) -> Option<UsoLocal> {
        if !self.hay_uso { return None; }
        let mut uso = UsoLocal { ultimas_cinco_horas: 0, ultimos_siete_dias: 0 };
        for (fecha, tokens) in self.mensajes.into_values() {
            let total = tokens.into_iter().fold(0, u64::saturating_add);
            uso.ultimos_siete_dias = uso.ultimos_siete_dias.saturating_add(total);
            if ahora - fecha <= SESION {
                uso.ultimas_cinco_horas = uso.ultimas_cinco_horas.saturating_add(total);
            }
        }
        Some(uso)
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
        assert_eq!(consultar(&dir, ahora), Ok(UsoLocal { ultimas_cinco_horas: 14, ultimos_siete_dias: 27 }));
        assert!(consultar(&dir.join("otro"), ahora).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
