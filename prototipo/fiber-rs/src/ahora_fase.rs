//! Resumen determinista «Ahora» en lenguaje llano a partir del paso actual y la traza.
//!
//! No llama a ningún modelo: combina el paso activo del plan (`AvanceFase`), los últimos
//! eventos de `actividad.jsonl`, el estado de espera de cuota y los reintentos, reutilizando
//! las reglas de `lenguajeLlano` para no exponer jerga técnica ni códigos internos.

use serde::{Deserialize, Serialize};

use crate::actividad_corrida::{ActividadCorrida, PasoActividad};
use crate::avance_fase::{contar_pruebas_en_texto, AvanceFase};
use crate::cuota_espera::{formatear_hora_local, nombre_proveedor};
use crate::objetivos::EsperaCuota;
use crate::proveedor_real::evento_terminal::es_texto_cuota;

const MAX_ULTIMOS_EVENTOS: usize = 6;

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoActividadAhora {
    #[default]
    Preparando,
    Construyendo,
    Revisando,
    Reintentando,
    EsperandoCuota,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EventoAgrupado {
    pub texto: String,
    pub cantidad: usize,
    pub fallo: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultimo_ts: Option<u64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ResumenAhora {
    pub frase: String,
    pub estado: EstadoActividadAhora,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ultimos_eventos: Vec<EventoAgrupado>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resumen_repeticiones: Option<String>,
}

/// Comprueba si un texto es apto para mostrarse en lenguaje llano (sin comandos, rutas internas ni códigos).
pub fn texto_publicable(texto: &str) -> bool {
    let limpio = texto.trim();
    if limpio.is_empty() {
        return false;
    }
    if limpio.contains('{') || limpio.contains('}') {
        return false;
    }
    if limpio.contains("fiber/") || limpio.contains("fiber\\") || limpio.contains(".fiber-tmp") {
        return false;
    }
    let lower = limpio.to_lowercase();
    for prohibida in [
        "implementer",
        "supervisor",
        "auditor",
        "rtk",
        "truncado",
        "stdout",
        "stderr",
        "command_execution",
        "item.completed",
    ] {
        if contiene_palabra(&lower, prohibida) {
            return false;
        }
    }
    for cmd in [
        "bun ", "npm ", "git ", "cargo ", "curl ", "sudo ", "bash ", "zsh ", "pnpm ", "yarn ",
        "node ", "python ", "python3 ", "rg ", "cat ", "ls ",
    ] {
        if contiene_comando(&lower, cmd) {
            return false;
        }
    }
    if contiene_codigo_mayusculas(limpio) {
        return false;
    }
    true
}

/// Traduce términos internos a español claro y aplica un respaldo seguro si el texto es técnico.
pub fn lenguaje_llano(texto: &str, respaldo: &str) -> String {
    let sin_secretos = crate::secretos::redactar(texto);
    let humano = reemplazar_terminos_internos(&sin_secretos);
    if texto_publicable(&humano) {
        humano.trim().to_owned()
    } else {
        respaldo.to_owned()
    }
}

/// Comprueba si una ruta de archivo puede mostrarse al usuario (relativa, sin escapes ni `.quimera/`).
pub fn ruta_publicable(ruta: &str) -> bool {
    let r = ruta.trim();
    !r.is_empty()
        && !r.starts_with('/')
        && !r.contains('\\')
        && !r.split('/').any(|seg| seg.is_empty() || seg == "." || seg == "..")
        && !crate::contratos::es_reservado(r)
        && !crate::contracts::es_ruta_protegida(r)
        && texto_publicable(r)
}

fn reemplazar_terminos_internos(texto: &str) -> String {
    let mut salida = texto
        .replace("El auditor", "La revisión")
        .replace("el auditor", "La revisión");
    for (buscar, reemplazo) in [
        ("implementer", "agente"),
        ("Implementer", "Agente"),
        ("supervisor", "agente"),
        ("Supervisor", "Agente"),
    ] {
        salida = salida.replace(buscar, reemplazo);
    }
    salida
}

fn contiene_palabra(texto: &str, palabra: &str) -> bool {
    let mut inicio = 0;
    while let Some(pos) = texto[inicio..].find(palabra) {
        let abs = inicio + pos;
        let antes_ok = abs == 0
            || !texto[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let fin = abs + palabra.len();
        let despues_ok = fin >= texto.len()
            || !texto[fin..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
        if antes_ok && despues_ok {
            return true;
        }
        inicio = fin;
    }
    false
}

fn contiene_comando(texto: &str, prefijo: &str) -> bool {
    let mut inicio = 0;
    while let Some(pos) = texto[inicio..].find(prefijo) {
        let abs = inicio + pos;
        let antes_ok = abs == 0
            || !texto[..abs]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let fin = abs + prefijo.len();
        let hay_arg = texto[fin..].chars().next().is_some_and(|c| !c.is_whitespace());
        if antes_ok && hay_arg {
            return true;
        }
        inicio = fin;
    }
    false
}

fn contiene_codigo_mayusculas(texto: &str) -> bool {
    texto.split(|c: char| !c.is_ascii_alphanumeric() && c != '_').any(|token| {
        token.contains('_')
            && token.len() >= 4
            && token.bytes().all(|b| b.is_ascii_uppercase() || b == b'_')
            && token.bytes().any(|b| b.is_ascii_uppercase())
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum CategoriaEvento {
    Arranque,
    EsperaCuota,
    Reintento,
    ArchivoEditado(String),
    ArchivoFallido(String),
    ArchivoRevisado(String),
    PruebasPasaron(usize),
    PruebasFallaron(usize),
    PruebasFallaronSinConteo,
    CapturaOk,
    CapturaFallo,
}

impl CategoriaEvento {
    fn etiqueta(&self) -> String {
        match self {
            Self::Arranque => "Arranque de la fase".into(),
            Self::EsperaCuota => "Espera de cuota".into(),
            Self::Reintento => "Reintento de corrección".into(),
            Self::ArchivoEditado(ruta) => format!("Editó {ruta}"),
            Self::ArchivoFallido(ruta) => format!("No pudo escribir {ruta}"),
            Self::ArchivoRevisado(ruta) => format!("Revisó {ruta}"),
            Self::PruebasPasaron(1) => "Pasó 1 prueba".into(),
            Self::PruebasPasaron(n) => format!("Pasaron {n} pruebas"),
            Self::PruebasFallaron(1) => "Falló 1 prueba".into(),
            Self::PruebasFallaron(n) => format!("Fallaron {n} pruebas"),
            Self::PruebasFallaronSinConteo => "Una prueba falló".into(),
            Self::CapturaOk => "Tomó una captura de pantalla".into(),
            Self::CapturaFallo => "No pudo tomar la captura".into(),
        }
    }

    fn es_fallo(&self) -> bool {
        matches!(
            self,
            Self::ArchivoFallido(_)
                | Self::PruebasFallaron(_)
                | Self::PruebasFallaronSinConteo
                | Self::CapturaFallo
        )
    }
}

fn clasificar_paso(paso: &PasoActividad) -> Option<CategoriaEvento> {
    if es_paso_cuota(paso) {
        return Some(CategoriaEvento::EsperaCuota);
    }
    if matches!(paso.tipo.as_str(), "invocacion_inicio" | "arranque_fase") {
        if es_paso_reintento(paso) {
            return Some(CategoriaEvento::Reintento);
        }
        return Some(CategoriaEvento::Arranque);
    }
    if matches!(paso.tipo.as_str(), "archivo" | "edicion" | "write" | "patch") {
        if let Some(ruta) = paso.ruta.as_deref().filter(|r| ruta_publicable(r)) {
            return Some(if paso.fallo {
                CategoriaEvento::ArchivoFallido(ruta.to_owned())
            } else {
                CategoriaEvento::ArchivoEditado(ruta.to_owned())
            });
        }
    }
    if matches!(paso.tipo.as_str(), "lectura" | "read") {
        if let Some(ruta) = paso.ruta.as_deref().filter(|r| ruta_publicable(r)) {
            return Some(CategoriaEvento::ArchivoRevisado(ruta.to_owned()));
        }
    }
    if es_paso_captura(paso) && !paso.en_curso {
        return Some(if paso.fallo {
            CategoriaEvento::CapturaFallo
        } else {
            CategoriaEvento::CapturaOk
        });
    }
    if let Some((pasan, fallan)) = extraer_conteo_pruebas(paso) {
        if fallan > 0 || paso.fallo || paso.codigo_salida.is_some_and(|c| c != 0) {
            return Some(if fallan > 0 {
                CategoriaEvento::PruebasFallaron(fallan)
            } else {
                CategoriaEvento::PruebasFallaronSinConteo
            });
        }
        if pasan > 0 {
            return Some(CategoriaEvento::PruebasPasaron(pasan));
        }
    }
    if es_comando_pruebas(paso) && !paso.en_curso {
        if paso.fallo || paso.codigo_salida.is_some_and(|c| c != 0) {
            return Some(CategoriaEvento::PruebasFallaronSinConteo);
        }
    }
    // La salida, el cierre y los avisos de una invocación llevan su rol: el inicio ya la contó.
    let de_invocacion = paso.rol.is_some() || paso.titulo.contains(" · ");
    if !de_invocacion && es_paso_reintento(paso) {
        return Some(CategoriaEvento::Reintento);
    }
    None
}

/// Clasifica la traza. Una corrección que sigue en un chat nuevo no es otra corrección.
fn clasificar(pasos: &[PasoActividad]) -> Vec<(&PasoActividad, CategoriaEvento)> {
    let mut continua = false;
    let mut salida = Vec::new();
    for paso in pasos {
        if paso.titulo == crate::chat_nuevo::TITULO_CONTINUACION {
            continua = true;
            continue;
        }
        let es_continuacion = paso.tipo == "invocacion_inicio" && std::mem::take(&mut continua);
        match clasificar_paso(paso) {
            Some(CategoriaEvento::Reintento) if es_continuacion => {}
            Some(categoria) => salida.push((paso, categoria)),
            None => {}
        }
    }
    salida
}

fn es_paso_cuota(paso: &PasoActividad) -> bool {
    if paso.tipo == "cuota" || paso.tipo == "espera_cuota" {
        return true;
    }
    let campos = [
        Some(paso.titulo.as_str()),
        paso.subtitulo.as_deref(),
        paso.cuerpo.as_deref(),
    ];
    campos.into_iter().flatten().any(|t| {
        let lower = t.to_lowercase();
        lower.contains("espera de cuota")
            || lower.contains("espera cuota")
            || lower.contains("cuota agotada")
            || es_texto_cuota(t)
    })
}

fn es_paso_reintento(paso: &PasoActividad) -> bool {
    let rol = paso.rol.as_deref().unwrap_or("").to_lowercase();
    if rol.contains("repar") || rol.contains("reintent") {
        return true;
    }
    let titulo = paso.titulo.to_lowercase();
    titulo.contains("reintento") || titulo.contains("reparación") || titulo.contains("reparacion")
}

fn es_paso_captura(paso: &PasoActividad) -> bool {
    paso.tipo == "captura_antes"
        || paso.tipo == "captura_despues"
        || paso.titulo.to_lowercase().contains("captura")
}

fn es_comando_pruebas(paso: &PasoActividad) -> bool {
    let texto = [
        paso.comando.as_deref(),
        Some(paso.titulo.as_str()),
        paso.subtitulo.as_deref(),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ")
    .to_lowercase();
    ["prueba", "test", "pytest", "vitest", "jest"]
        .iter()
        .any(|p| texto.contains(p))
}

fn extraer_conteo_pruebas(paso: &PasoActividad) -> Option<(usize, usize)> {
    for texto in [
        paso.cuerpo.as_deref(),
        paso.subtitulo.as_deref(),
        Some(paso.titulo.as_str()),
    ]
    .into_iter()
    .flatten()
    {
        if let Some(conteo) = contar_pruebas_en_texto(texto) {
            return Some(conteo);
        }
    }
    None
}

/// Agrupa eventos repetidos de una lista de pasos de traza en filas compactas y legibles.
pub fn agrupar_eventos(pasos: &[PasoActividad]) -> (Vec<EventoAgrupado>, Option<String>) {
    let mut arranques = 0usize;
    let mut cuotas = 0usize;
    let mut reintentos = 0usize;
    let mut agrupados: Vec<EventoAgrupado> = Vec::new();

    for (paso, cat) in clasificar(pasos) {
        match cat {
            CategoriaEvento::Arranque => arranques += 1,
            CategoriaEvento::EsperaCuota => cuotas += 1,
            CategoriaEvento::Reintento => reintentos += 1,
            _ => {}
        }
        let texto = cat.etiqueta();
        let fallo = cat.es_fallo();
        if let Some(existente) = agrupados.iter_mut().find(|e| e.texto == texto && e.fallo == fallo) {
            existente.cantidad += 1;
            existente.ultimo_ts = paso.ts.or(existente.ultimo_ts);
        } else {
            agrupados.push(EventoAgrupado {
                texto,
                cantidad: 1,
                fallo,
                ultimo_ts: paso.ts,
            });
        }
    }

    // Mostrar los eventos más recientes primero o al final conservando orden cronológico de los últimos N.
    let inicio = agrupados.len().saturating_sub(MAX_ULTIMOS_EVENTOS);
    let ultimos = agrupados[inicio..].to_vec();

    let mut partes = Vec::new();
    if arranques > 0 {
        partes.push(plural(arranques, "arranque", "arranques"));
    }
    if cuotas > 0 {
        partes.push(plural(cuotas, "espera de cuota", "esperas de cuota"));
    }
    if reintentos > 0 {
        partes.push(plural(reintentos, "reintento", "reintentos"));
    }
    let resumen_repeticiones = if partes.is_empty() {
        None
    } else {
        Some(partes.join(" · "))
    };

    (ultimos, resumen_repeticiones)
}

fn plural(n: usize, singular: &str, plural: &str) -> String {
    if n == 1 {
        format!("1 {singular}")
    } else {
        format!("{n} {plural}")
    }
}

fn terminar_oracion(texto: &str) -> String {
    let limpio = texto.trim().trim_end_matches('.');
    if limpio.is_empty() {
        return String::new();
    }
    let mut chars = limpio.chars();
    let primera = match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    };
    format!("{primera}.")
}

/// Construye el resumen «Ahora» determinista en una o dos frases claras para la persona.
pub fn resumir_ahora(
    avance: &AvanceFase,
    actividad: Option<&ActividadCorrida>,
    espera_cuota: Option<&EsperaCuota>,
    intentos: u32,
    agente_constructor: &str,
) -> ResumenAhora {
    let pasos = actividad.map(|a| a.pasos.as_slice()).unwrap_or(&[]);
    let paso_vivo = actividad.and_then(|a| a.paso_vivo.as_ref());
    let (ultimos_eventos, resumen_repeticiones) = agrupar_eventos(pasos);

    let paso_actual_texto = avance
        .paso_actual
        .and_then(|idx| avance.pasos.get(idx))
        .map(|p| lenguaje_llano(&p.texto, ""))
        .filter(|s| !s.is_empty());

    // Recorrer la traza para conocer el estado más reciente de pruebas, archivos, reintentos y cuota.
    let mut ultimo_archivo: Option<(String, bool)> = None;
    let mut ultima_prueba: Option<(bool, usize)> = None; // (fallo, cantidad)
    let mut correcciones = 0usize;
    let mut ultimo_fue_cuota = false;

    for (_, cat) in clasificar(pasos) {
        match cat {
            CategoriaEvento::EsperaCuota => {
                ultimo_fue_cuota = true;
            }
            CategoriaEvento::Reintento => {
                correcciones += 1;
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::ArchivoEditado(ruta) => {
                ultimo_archivo = Some((ruta, false));
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::ArchivoFallido(ruta) => {
                ultimo_archivo = Some((ruta, true));
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::PruebasFallaron(n) => {
                ultima_prueba = Some((true, n));
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::PruebasFallaronSinConteo => {
                ultima_prueba = Some((true, 1));
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::PruebasPasaron(n) => {
                ultima_prueba = Some((false, n));
                ultimo_fue_cuota = false;
            }
            CategoriaEvento::Arranque
            | CategoriaEvento::ArchivoRevisado(_)
            | CategoriaEvento::CapturaOk
            | CategoriaEvento::CapturaFallo => {}
        }
    }

    // 1. Espera de cuota tiene prioridad máxima porque explica por qué no avanza ahora mismo.
    if let Some(espera) = espera_cuota {
        let proveedor = nombre_proveedor(&espera.agente);
        let detalle = if espera.hora_conocida {
            format!(
                "Espera cuota de {proveedor} y vuelve a las {}.",
                formatear_hora_local(espera.hasta_unix)
            )
        } else {
            format!("Espera cuota de {proveedor} para reintentar automáticamente.")
        };
        let frase = match paso_actual_texto {
            Some(paso) => format!("{} {detalle}", terminar_oracion(&paso)),
            None => detalle,
        };
        return ResumenAhora {
            frase,
            estado: EstadoActividadAhora::EsperandoCuota,
            ultimos_eventos,
            resumen_repeticiones,
        };
    }

    if ultimo_fue_cuota {
        let proveedor = nombre_proveedor(agente_constructor);
        let detalle = format!("Espera cuota de {proveedor} para continuar.");
        let frase = match paso_actual_texto {
            Some(paso) => format!("{} {detalle}", terminar_oracion(&paso)),
            None => detalle,
        };
        return ResumenAhora {
            frase,
            estado: EstadoActividadAhora::EsperandoCuota,
            ultimos_eventos,
            resumen_repeticiones,
        };
    }

    // 2. Determinar si la etapa viva actual es revisión/auditoría, pruebas, captura o reparación.
    let rol_vivo = paso_vivo
        .and_then(|v| v.rol.as_deref())
        .unwrap_or("")
        .to_lowercase();
    let tipo_vivo = paso_vivo.map(|v| v.tipo.as_str()).unwrap_or("");
    let en_reparacion = rol_vivo.contains("repar");
    let en_revision = rol_vivo.contains("audit");
    let en_pruebas = tipo_vivo == "pruebas";
    let en_captura = tipo_vivo == "captura_antes" || tipo_vivo == "captura_despues";

    // 3. Armar segunda frase según la señal más relevante de la traza.
    let (segunda, estado) = if let Some((true, fallaron)) = ultima_prueba {
        let detalle = if fallaron <= 1 {
            "Una prueba falló y la está corrigiendo.".to_owned()
        } else {
            format!("Fallaron {fallaron} pruebas y las está corrigiendo.")
        };
        (Some(detalle), EstadoActividadAhora::Reintentando)
    } else if en_reparacion || correcciones > 0 || intentos > 1 {
        let primera = intentos <= 1 && correcciones <= 1;
        let detalle = match &ultimo_archivo {
            Some((ruta, false)) if primera => format!("Está corrigiendo {ruta}."),
            Some((ruta, false)) => format!("Está reintentando la corrección sobre {ruta}."),
            _ if primera => "Está corrigiendo los puntos señalados.".to_owned(),
            _ => "Está reintentando tras un fallo anterior.".to_owned(),
        };
        (Some(detalle), EstadoActividadAhora::Reintentando)
    } else if en_revision {
        (
            Some("Está revisando los cambios finales de la fase.".to_owned()),
            EstadoActividadAhora::Revisando,
        )
    } else if en_pruebas {
        (
            Some("Está corriendo las pruebas de la fase.".to_owned()),
            EstadoActividadAhora::Construyendo,
        )
    } else if en_captura {
        (
            Some("Está tomando una captura para comprobar la vista.".to_owned()),
            EstadoActividadAhora::Construyendo,
        )
    } else if let Some((false, pasaron)) = ultima_prueba {
        let detalle = if pasaron == 1 {
            "La última prueba pasó.".to_owned()
        } else {
            format!("Las últimas {pasaron} pruebas pasaron.")
        };
        (Some(detalle), EstadoActividadAhora::Construyendo)
    } else if let Some((ruta, fallo)) = &ultimo_archivo {
        let detalle = if *fallo {
            format!("Tuvo un problema al escribir {ruta} y lo está resolviendo.")
        } else {
            format!("Recién editó {ruta}.")
        };
        (
            Some(detalle),
            if *fallo {
                EstadoActividadAhora::Reintentando
            } else {
                EstadoActividadAhora::Construyendo
            },
        )
    } else if paso_vivo.is_some() || paso_actual_texto.is_some() {
        (None, EstadoActividadAhora::Construyendo)
    } else {
        (None, EstadoActividadAhora::Preparando)
    };

    let frase = match (paso_actual_texto, segunda) {
        (Some(paso), Some(detalle)) => format!("{} {detalle}", terminar_oracion(&paso)),
        (Some(paso), None) => terminar_oracion(&paso),
        (None, Some(detalle)) => detalle,
        (None, None) => {
            if paso_vivo.is_some() {
                format!(
                    "{} está trabajando en esta fase.",
                    nombre_proveedor(agente_constructor)
                )
            } else {
                "Preparando el trabajo de la fase.".to_owned()
            }
        }
    };

    ResumenAhora {
        frase,
        estado,
        ultimos_eventos,
        resumen_repeticiones,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actividad_corrida::{AlcanceActividad, PasoVivo, ResumenHuella};
    use crate::avance_fase::{construir, EvidenciaAvance, ReporteAvance};

    fn paso(id: &str, tipo: &str, titulo: &str) -> PasoActividad {
        PasoActividad {
            id: id.into(),
            tipo: tipo.into(),
            titulo: titulo.into(),
            subtitulo: None,
            ruta: None,
            duracion_ms: None,
            fallo: false,
            en_curso: false,
            cuerpo_tipo: None,
            cuerpo: None,
            comando: None,
            codigo_salida: None,
            rol: None,
            agente: Some("codex".into()),
            ts: Some(1000),
            truncado: false,
        }
    }

    fn actividad_con(pasos: Vec<PasoActividad>, paso_vivo: Option<PasoVivo>) -> ActividadCorrida {
        ActividadCorrida {
            total: pasos.len(),
            pasos,
            alcance: AlcanceActividad::default(),
            huella_sistema: ResumenHuella::default(),
            paso_vivo,
            ultimo_evento_ms: Some(1000),
            uso_en_curso: Default::default(),
        }
    }

    fn avance_con_paso_actual() -> AvanceFase {
        let pasos = vec![
            "Crear guardado local".into(),
            "Conecta el mapa con el guardado".into(),
        ];
        let rep = ReporteAvance {
            paso_actual: Some(1),
            terminados: vec![0],
            supuestos: vec![],
        };
        construir(&pasos, Some(&rep), &EvidenciaAvance::default())
    }

    #[test]
    fn prueba_fallida_produce_dos_frases_claras_con_el_paso_actual() {
        let avance = avance_con_paso_actual();
        let mut p = paso("1", "comando", "Pruebas");
        p.comando = Some("bun test".into());
        p.fallo = true;
        p.codigo_salida = Some(1);
        p.cuerpo = Some(" 3 pass\n 1 fail".into());
        let act = actividad_con(vec![p], None);

        let res = resumir_ahora(&avance, Some(&act), None, 1, "codex");
        assert_eq!(
            res.frase,
            "Conecta el mapa con el guardado. Una prueba falló y la está corrigiendo."
        );
        assert_eq!(res.estado, EstadoActividadAhora::Reintentando);
        assert_eq!(res.ultimos_eventos.len(), 1);
        assert_eq!(res.ultimos_eventos[0].texto, "Falló 1 prueba");
        assert!(res.ultimos_eventos[0].fallo);
    }

    #[test]
    fn reintento_se_detecta_por_rol_o_por_numero_de_intentos() {
        let avance = avance_con_paso_actual();
        let mut edit = paso("1", "archivo", "Archivo");
        edit.ruta = Some("src/mapa.ts".into());
        let mut rep = paso("2", "invocacion_inicio", "codex · reparación");
        rep.rol = Some("reparación".into());
        let act = actividad_con(vec![edit, rep], None);

        let res = resumir_ahora(&avance, Some(&act), None, 2, "codex");
        assert_eq!(
            res.frase,
            "Conecta el mapa con el guardado. Está reintentando la corrección sobre src/mapa.ts."
        );
        assert_eq!(res.estado, EstadoActividadAhora::Reintentando);
        assert_eq!(res.resumen_repeticiones.as_deref(), Some("1 reintento"));
    }

    #[test]
    fn espera_de_cuota_muestra_proveedor_y_hora_si_se_conoce() {
        let avance = avance_con_paso_actual();
        let espera = EsperaCuota {
            agente: "codex".into(),
            hasta_unix: 1_700_000_000,
            hora_conocida: true,
        };
        let res = resumir_ahora(&avance, None, Some(&espera), 1, "codex");
        assert_eq!(res.estado, EstadoActividadAhora::EsperandoCuota);
        assert!(res.frase.starts_with("Conecta el mapa con el guardado. Espera cuota de Codex y vuelve a las "));

        let espera_sin_hora = EsperaCuota {
            agente: "claude".into(),
            hasta_unix: 1_700_000_000,
            hora_conocida: false,
        };
        let res2 = resumir_ahora(&AvanceFase::default(), None, Some(&espera_sin_hora), 1, "claude");
        assert_eq!(
            res2.frase,
            "Espera cuota de Claude para reintentar automáticamente."
        );
    }

    #[test]
    fn sin_eventos_responde_con_respaldo_limpio_y_sin_jerga() {
        let res = resumir_ahora(&AvanceFase::default(), None, None, 1, "codex");
        assert_eq!(res.frase, "Preparando el trabajo de la fase.");
        assert_eq!(res.estado, EstadoActividadAhora::Preparando);
        assert!(res.ultimos_eventos.is_empty());
        assert_eq!(res.resumen_repeticiones, None);

        let vivo = PasoVivo {
            tipo: "invocacion".into(),
            inicio_ms: 1000,
            agente: Some("claude".into()),
            rol: Some("auditor".into()),
        };
        let act = actividad_con(vec![], Some(vivo));
        let res_rev = resumir_ahora(&AvanceFase::default(), Some(&act), None, 1, "codex");
        assert_eq!(res_rev.frase, "Está revisando los cambios finales de la fase.");
        assert_eq!(res_rev.estado, EstadoActividadAhora::Revisando);
    }

    #[test]
    fn agrupa_repeticiones_en_resumen_compacto_sin_quince_filas_iguales() {
        let mut pasos = Vec::new();
        for i in 0..18 {
            pasos.push(paso(&format!("a-{i}"), "invocacion_inicio", "Inicio"));
        }
        for i in 0..4 {
            let mut c = paso(&format!("c-{i}"), "cuota", "Espera de cuota");
            c.subtitulo = Some("rate limit".into());
            pasos.push(c);
        }
        let (agrupados, resumen) = agrupar_eventos(&pasos);
        assert_eq!(agrupados.len(), 2);
        assert_eq!(agrupados[0].cantidad, 18);
        assert_eq!(agrupados[1].cantidad, 4);
        assert_eq!(resumen.as_deref(), Some("18 arranques · 4 esperas de cuota"));
    }

    #[test]
    fn lenguaje_llano_filtra_comandos_codigos_y_terminos_tecnicos() {
        assert_eq!(
            lenguaje_llano("El auditor encontró un ajuste", "respaldo"),
            "La revisión encontró un ajuste"
        );
        assert_eq!(
            lenguaje_llano("Error SCOPE_VIOLATION en stdout", "respaldo"),
            "respaldo"
        );
        assert_eq!(
            lenguaje_llano("Ejecutar bun test en el repo", "respaldo"),
            "respaldo"
        );
        assert!(ruta_publicable("src/lib/mapa.ts"));
        assert!(!ruta_publicable(".quimera/avance.json"));
        assert!(!ruta_publicable("../secreto.env"));
        assert!(!ruta_publicable(".env"));
    }

    fn correccion_larga(prefijo: &str) -> Vec<PasoActividad> {
        let evento = |id: String, tipo: &str| {
            let mut p = paso(&id, tipo, "codex · reparación");
            p.rol = Some("reparación".into());
            p
        };
        let mut pasos = vec![evento(format!("{prefijo}-inicio"), "invocacion_inicio")];
        pasos.extend((0..200).map(|i| {
            let mut p = evento(format!("{prefijo}-{i}"), "salida");
            p.cuerpo = Some(r#"{"type":"item.started"}"#.into());
            p
        }));
        let mut archivo = evento(format!("{prefijo}-archivo"), "archivo");
        archivo.ruta = Some("src/cola.rs".into());
        let mut pruebas = evento(format!("{prefijo}-pruebas"), "salida");
        pruebas.cuerpo = Some(" 3 pass\n 0 fail".into());
        pasos.extend([archivo, pruebas, evento(format!("{prefijo}-recorte"), "recorte_salida"), evento(format!("{prefijo}-fin"), "fin")]);
        pasos
    }

    fn cantidad(eventos: &[EventoAgrupado], texto: &str) -> usize {
        eventos.iter().find(|e| e.texto == texto).map_or(0, |e| e.cantidad)
    }

    #[test]
    fn una_correccion_con_muchos_eventos_cuenta_una_vez_y_no_es_un_reintento() {
        let act = actividad_con(correccion_larga("a"), None);
        let res = resumir_ahora(&AvanceFase::default(), Some(&act), None, 1, "codex");
        assert_eq!(cantidad(&res.ultimos_eventos, "Reintento de corrección"), 1);
        assert_eq!(cantidad(&res.ultimos_eventos, "Editó src/cola.rs"), 1);
        assert_eq!(cantidad(&res.ultimos_eventos, "Pasaron 3 pruebas"), 1);
        assert_eq!(res.resumen_repeticiones.as_deref(), Some("1 reintento"));
        assert_eq!(res.frase, "Está corrigiendo src/cola.rs.");
        assert_eq!(res.estado, EstadoActividadAhora::Reintentando);
    }

    #[test]
    fn dos_correcciones_cuentan_dos_y_la_segunda_es_un_reintento() {
        let mut pasos = correccion_larga("a");
        pasos.extend(correccion_larga("b"));
        let res = resumir_ahora(&AvanceFase::default(), Some(&actividad_con(pasos, None)), None, 1, "codex");
        assert_eq!(cantidad(&res.ultimos_eventos, "Reintento de corrección"), 2);
        assert_eq!(res.resumen_repeticiones.as_deref(), Some("2 reintentos"));
        assert_eq!(res.frase, "Está reintentando la corrección sobre src/cola.rs.");
    }

    #[test]
    fn una_correccion_que_sigue_en_un_chat_nuevo_cuenta_una_vez() {
        let mut pasos = correccion_larga("a");
        pasos.push(paso("continua", "etapa", crate::chat_nuevo::TITULO_CONTINUACION));
        pasos.extend(correccion_larga("b"));
        let (eventos, _) = agrupar_eventos(&pasos);
        assert_eq!(cantidad(&eventos, "Reintento de corrección"), 1);
        assert_eq!(cantidad(&eventos, "Editó src/cola.rs"), 2);
    }
}
