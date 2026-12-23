//! Requisitos y cobertura estructural de un plan por partes.
use crate::dependencias_stack::{Dependencia, validar_dependencias};
use crate::plan_stack::PlanProyecto;
use crate::planificacion_fases::{FasePrevista, LoteDatos, validar_plan_nuevo};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::collections::HashSet;

pub const UMBRAL_PLAN_POR_PARTES: usize = 4_000;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fragmento {
    pub id: String,
    pub texto: String,
    pub titulos: Vec<usize>,
}

#[derive(Debug, Serialize)]
pub struct Fragmentacion {
    pub fragmentos: Vec<Fragmento>,
    pub titulos: Vec<String>,
}

pub fn fragmentar(pedido: &str) -> Fragmentacion {
    let mut fragmentos = Vec::new();
    let mut todos_los_titulos = Vec::new();
    let mut titulos = Vec::<(usize, usize)>::new();
    let mut texto = String::new();
    let mut fila = false;
    let mut cerca = None;
    let mut lineas = pedido.split_inclusive('\n').peekable();
    let vaciar =
        |fragmentos: &mut Vec<Fragmento>, texto: &mut String, titulos: &[(usize, usize)]| {
            if !texto.trim().is_empty() {
                fragmentos.push(Fragmento {
                    id: format!("F{}", fragmentos.len() + 1),
                    texto: std::mem::take(texto),
                    titulos: titulos.iter().map(|(_, indice)| *indice).collect(),
                });
            }
        };
    while let Some(linea) = lineas.next() {
        let limpia = linea.trim();
        if let Some(marca) = cerca {
            texto.push_str(linea);
            if limpia.starts_with(marca) {
                cerca = None;
            }
            continue;
        }
        if let Some(marca) = ["```", "~~~"].into_iter().find(|m| limpia.starts_with(m)) {
            cerca = Some(marca);
            texto.push_str(linea);
            continue;
        }
        let nivel = limpia.bytes().take_while(|&c| c == b'#').count();
        let atx = (1..=6).contains(&nivel) && limpia[nivel..].starts_with(char::is_whitespace);
        let setext = lineas
            .peek()
            .map(|l| l.trim())
            .filter(|l| {
                l.len() >= 2 && (l.bytes().all(|c| c == b'=') || l.bytes().all(|c| c == b'-'))
            })
            .filter(|_| !limpia.is_empty() && !es_vineta(limpia) && !limpia.contains('|'));
        if atx || setext.is_some() {
            vaciar(&mut fragmentos, &mut texto, &titulos);
            let nivel = if atx {
                nivel
            } else if setext.unwrap().starts_with('=') {
                1
            } else {
                2
            };
            titulos.retain(|(anterior, _)| *anterior < nivel);
            let titulo = if atx {
                linea.to_owned()
            } else {
                format!("{linea}{}", lineas.next().unwrap())
            };
            titulos.push((nivel, todos_los_titulos.len()));
            todos_los_titulos.push(titulo);
            fila = false;
            continue;
        }
        let es_fila = limpia.starts_with('|')
            || limpia.contains('|')
                && (fila
                    || lineas.peek().is_some_and(|l| {
                        l.contains('|') && l.trim().bytes().all(|c| b"|:- \t".contains(&c))
                    }));
        if limpia.is_empty() || es_vineta(limpia) || es_fila || fila {
            vaciar(&mut fragmentos, &mut texto, &titulos);
        }
        if !limpia.is_empty() {
            texto.push_str(linea);
        }
        fila = es_fila;
    }
    vaciar(&mut fragmentos, &mut texto, &titulos);
    Fragmentacion {
        fragmentos,
        titulos: todos_los_titulos,
    }
}

fn es_vineta(linea: &str) -> bool {
    let primero = linea.split_whitespace().next().unwrap_or("");
    matches!(primero, "-" | "*" | "+" | "•")
        || primero
            .strip_suffix(['.', ')'])
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()))
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoRequisito {
    Funcion,
    Restriccion,
    Proceso,
    Exclusion,
}

impl TipoRequisito {
    pub fn exige_criterio(self) -> bool {
        matches!(self, Self::Funcion | Self::Restriccion)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Requisito {
    pub id: String,
    pub texto: String,
    pub tipo: TipoRequisito,
    pub fragmentos: Vec<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub de_la_persona: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContextoFragmento {
    pub id: String,
    pub motivo: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequisitosExtraidos {
    pub requisitos: Vec<Requisito>,
    pub contexto: Vec<ContextoFragmento>,
}

fn leer<T: DeserializeOwned>(texto: &str) -> Result<T, String> {
    if texto.len() > 64 * 1024 {
        return Err("La respuesta supera 64 KiB.".into());
    }
    let texto = texto.trim();
    let json = texto
        .strip_prefix("```json")
        .and_then(|s| s.strip_suffix("```"))
        .unwrap_or(texto);
    serde_json::from_str(json).map_err(|e| format!("JSON inválido: {e}"))
}

pub fn validar_lista(requisitos: &[Requisito], fragmentos: &[Fragmento]) -> Result<(), String> {
    let existentes: HashSet<_> = fragmentos.iter().map(|f| f.id.as_str()).collect();
    let mut ids = HashSet::new();
    for r in requisitos {
        if !r.id.strip_prefix('R').is_some_and(|n| {
            n.parse::<u32>().is_ok_and(|n| n > 0)
                && !n.starts_with('0')
                && n.bytes().all(|c| c.is_ascii_digit())
        }) || !ids.insert(&r.id)
        {
            return Err(format!("ID de requisito inválido o repetido: {}.", r.id));
        }
        if r.texto.trim().is_empty() || r.fragmentos.is_empty() && !r.de_la_persona {
            return Err(format!(
                "{} necesita texto y al menos un fragmento de origen.",
                r.id
            ));
        }
        let mut vistos = HashSet::new();
        for f in &r.fragmentos {
            if !existentes.contains(f.as_str()) || !vistos.insert(f) {
                return Err(format!(
                    "{} cita un fragmento inexistente o repetido: {f}.",
                    r.id
                ));
            }
        }
    }
    Ok(())
}

pub fn leer_requisitos(
    texto: &str,
    fragmentos: &[Fragmento],
) -> Result<RequisitosExtraidos, String> {
    let respuesta: RequisitosExtraidos = leer(texto)?;
    validar_lista(&respuesta.requisitos, fragmentos)?;
    let mut usados: HashSet<_> = respuesta
        .requisitos
        .iter()
        .flat_map(|r| &r.fragmentos)
        .collect();
    if respuesta.requisitos.iter().any(|r| r.de_la_persona) {
        return Err("Solo la persona puede marcar requisitos como propios.".into());
    }
    for c in &respuesta.contexto {
        if c.motivo.trim().is_empty()
            || !fragmentos.iter().any(|f| f.id == c.id)
            || !usados.insert(&c.id)
        {
            return Err(format!(
                "Contexto inválido, repetido o ya asignado: {}.",
                c.id
            ));
        }
    }
    let faltan: Vec<_> = fragmentos
        .iter()
        .filter(|f| !usados.contains(&f.id))
        .map(|f| format!("{}: {}", f.id, f.texto))
        .collect();
    if !faltan.is_empty() {
        return Err(format!("Fragmentos sin clasificar:\n{}", faltan.join("\n")));
    }
    Ok(respuesta)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaseEsqueleto {
    pub id: String,
    pub titulo: String,
    pub area: String,
    pub objetivo: String,
    pub depende_de: Vec<String>,
    pub requisitos: Vec<String>,
    pub lote_datos: Option<LoteDatos>,
    pub motivo_fase_unica: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Esqueleto {
    pub esquema: Vec<FaseEsqueleto>,
    pub dependencias: Vec<Dependencia>,
}

pub fn validar_asignacion<'a>(
    fases: impl IntoIterator<Item = &'a [String]>,
    requisitos: &[Requisito],
) -> Result<(), String> {
    let mut asignados = HashSet::new();
    for ids in fases {
        let mut vistos = HashSet::new();
        for id in ids {
            if !vistos.insert(id) {
                return Err(format!("La fase repite el requisito {id}."));
            }
            match requisitos.iter().find(|r| &r.id == id) {
                Some(r) if r.tipo == TipoRequisito::Exclusion => {
                    return Err(format!("{id} es una exclusión y no se puede asignar."));
                }
                None => return Err(format!("El requisito {id} no existe.")),
                Some(_) => {
                    asignados.insert(id);
                }
            }
        }
    }
    let faltan: Vec<_> = requisitos
        .iter()
        .filter(|r| r.tipo.exige_criterio() && !asignados.contains(&r.id))
        .map(|r| format!("{}: {}", r.id, r.texto))
        .collect();
    if !faltan.is_empty() {
        return Err(format!("Requisitos sin fase:\n{}", faltan.join("\n")));
    }
    Ok(())
}

pub fn leer_esqueleto(texto: &str, requisitos: &[Requisito]) -> Result<Esqueleto, String> {
    let esqueleto: Esqueleto = leer(texto)?;
    validar_dependencias(&esqueleto.dependencias)?;
    validar_asignacion(
        esqueleto.esquema.iter().map(|f| f.requisitos.as_slice()),
        requisitos,
    )?;
    let mut anteriores = HashSet::new();
    for f in &esqueleto.esquema {
        let deps: HashSet<_> = f.depende_de.iter().collect();
        if deps.len() != f.depende_de.len() || !deps.is_subset(&anteriores) {
            return Err(format!(
                "{} debe depender solo de fases anteriores y sin repetirlas.",
                f.id
            ));
        }
        if f.id.trim().is_empty()
            || f.titulo.trim().is_empty()
            || f.objetivo.trim().is_empty()
            || !matches!(
                f.area.as_str(),
                "frontend" | "backend" | "integracion" | "docs" | "pruebas" | "datos" | "otro"
            )
            || !anteriores.insert(&f.id)
        {
            return Err(format!(
                "La fase {} necesita id único, título, objetivo y área válidos.",
                f.id
            ));
        }
    }
    // La validación de lotes también exige archivos propios. Se verifican los reales al unir.
    let para_validar: Vec<_> = esqueleto
        .esquema
        .iter()
        .enumerate()
        .map(|(i, f)| FasePrevista {
            id: f.id.clone(),
            titulo: f.titulo.clone(),
            depende_de: Some(f.depende_de.clone()),
            archivos: vec![format!("lote-{i}.txt")],
            motivo_fase_unica: f.motivo_fase_unica.clone(),
            lote_datos: f.lote_datos.clone(),
            ..Default::default()
        })
        .collect();
    validar_plan_nuevo(&para_validar)?;
    Ok(esqueleto)
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cobertura {
    pub requisito: String,
    pub criterio: usize,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DetalleFase {
    pub fase: FasePrevista,
    pub cobertura: Vec<Cobertura>,
    #[serde(default)]
    pub dependencias_nuevas: Vec<Dependencia>,
}

pub fn leer_detalle(
    texto: &str,
    esquema: &FaseEsqueleto,
    requisitos: &[Requisito],
) -> Result<DetalleFase, String> {
    let detalle: DetalleFase = leer(texto)?;
    validar_detalle(&detalle, esquema, requisitos)?;
    Ok(detalle)
}

fn validar_detalle(
    detalle: &DetalleFase,
    esquema: &FaseEsqueleto,
    requisitos: &[Requisito],
) -> Result<(), String> {
    let f = &detalle.fase;
    if f.id != esquema.id
        || f.titulo != esquema.titulo
        || f.area != esquema.area
        || f.objetivo != esquema.objetivo
        || f.depende_de.as_ref() != Some(&esquema.depende_de)
        || f.requisitos != esquema.requisitos
        || f.lote_datos != esquema.lote_datos
        || f.motivo_fase_unica != esquema.motivo_fase_unica
    {
        return Err(format!(
            "Conservá los datos del esqueleto para {} ({}), incluidos sus requisitos: {}.",
            esquema.id,
            esquema.titulo,
            esquema.requisitos.join(", ")
        ));
    }
    if f.agente.is_some() || f.cuenta.is_some() {
        return Err("La persona elige los agentes y sus cuentas.".into());
    }
    let mut cubiertos = HashSet::new();
    for c in &detalle.cobertura {
        if !f.requisitos.contains(&c.requisito) || !cubiertos.insert(&c.requisito) {
            return Err(format!(
                "Cobertura repetida o ajena a la fase {}: {}.",
                f.id, c.requisito
            ));
        }
        if c.criterio
            .checked_sub(1)
            .and_then(|i| f.criterios.get(i))
            .is_none_or(|s| s.trim().is_empty())
        {
            return Err(format!(
                "{} indica la posición de criterio inexistente {} en la fase {}.",
                c.requisito, c.criterio, f.id
            ));
        }
    }
    let faltan: Vec<_> = requisitos
        .iter()
        .filter(|r| {
            r.tipo.exige_criterio() && f.requisitos.contains(&r.id) && !cubiertos.contains(&r.id)
        })
        .map(|r| format!("{}: {}", r.id, r.texto))
        .collect();
    if !faltan.is_empty() {
        return Err(format!(
            "Requisitos sin criterio en la fase {}:\n{}",
            f.id,
            faltan.join("\n")
        ));
    }
    Ok(())
}

pub fn unir_dependencias(
    base: &mut Vec<Dependencia>,
    nuevas: &[Dependencia],
) -> Result<(), String> {
    let mut resultado = base.clone();
    for nueva in nuevas {
        validar_dependencias(std::slice::from_ref(nueva))?;
        if let Some(anterior) = resultado
            .iter_mut()
            .find(|d| d.nombre == nueva.nombre && d.es_cargo() == nueva.es_cargo())
        {
            if anterior.version != nueva.version {
                return Err(format!(
                    "Versiones incompatibles de {}: {} y {}.",
                    nueva.nombre, anterior.version, nueva.version
                ));
            }
            anterior.desarrollo &= nueva.desarrollo;
        } else {
            resultado.push(nueva.clone());
        }
    }
    validar_dependencias(&resultado)?;
    *base = resultado;
    Ok(())
}

pub fn unir(
    esqueleto: Esqueleto,
    detalles: Vec<DetalleFase>,
    requisitos: &[Requisito],
) -> Result<PlanProyecto, String> {
    if detalles.len() != esqueleto.esquema.len() {
        return Err("Faltan detalles del esqueleto.".into());
    }
    let mut dependencias = esqueleto.dependencias;
    let mut fases = Vec::with_capacity(detalles.len());
    for (esquema, detalle) in esqueleto.esquema.iter().zip(detalles) {
        validar_detalle(&detalle, esquema, requisitos)?;
        unir_dependencias(&mut dependencias, &detalle.dependencias_nuevas)?;
        fases.push(detalle.fase);
    }
    validar_asignacion(fases.iter().map(|f| f.requisitos.as_slice()), requisitos)?;
    Ok(PlanProyecto {
        fases,
        dependencias,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn separa_parrafos_vinetas_y_filas_con_sus_titulos() {
        let pedido = "# Proyecto\n\nUn párrafo\ncon dos líneas.\n\n## Funciones\n- Una opción\n  con detalle.\n2. Otra opción\n\nNombre | Acción\n--- | ---\nA | Archivar\nB | Borrar\n\n## Próxima versión\n";
        let partes = fragmentar(pedido);
        let textos: Vec<_> = partes
            .fragmentos
            .iter()
            .map(|f| f.texto.trim_end())
            .collect();
        assert_eq!(
            textos,
            [
                "Un párrafo\ncon dos líneas.",
                "- Una opción\n  con detalle.",
                "2. Otra opción",
                "Nombre | Acción",
                "--- | ---",
                "A | Archivar",
                "B | Borrar"
            ]
        );
        assert_eq!(partes.fragmentos[6].id, "F7");
        assert_eq!(partes.fragmentos[6].titulos, [0, 1]);
        assert_eq!(partes.titulos.last().unwrap(), "## Próxima versión\n");
    }

    #[test]
    fn lectura_rechaza_fragmentos_perdidos_o_inventados() {
        let partes = fragmentar("- Exportar\n- Sin Node\n");
        let mut respuesta = json!({"requisitos":[{"id":"R1","texto":"Exportar","tipo":"funcion","fragmentos":["F1"]}],"contexto":[]});
        assert!(
            leer_requisitos(&respuesta.to_string(), &partes.fragmentos)
                .unwrap_err()
                .contains("F2: - Sin Node")
        );
        respuesta["requisitos"][0]["fragmentos"] = json!(["F3"]);
        assert!(
            leer_requisitos(&respuesta.to_string(), &partes.fragmentos)
                .unwrap_err()
                .contains("F3")
        );
        respuesta["requisitos"][0]["fragmentos"] = json!([]);
        assert!(leer_requisitos(&respuesta.to_string(), &partes.fragmentos).is_err());
        respuesta["requisitos"][0]["de_la_persona"] = json!(true);
        assert!(
            leer_requisitos(&respuesta.to_string(), &partes.fragmentos)
                .unwrap_err()
                .contains("persona")
        );
    }

    #[test]
    fn dependencias_repetidas_se_unen_y_versiones_distintas_se_rechazan() {
        let runtime: Dependencia =
            serde_json::from_value(json!({"nombre":"csv","version":"1","ecosistema":"cargo"}))
                .unwrap();
        let mut dev = runtime.clone();
        dev.desarrollo = true;
        let mut deps = vec![dev];
        unir_dependencias(&mut deps, std::slice::from_ref(&runtime)).unwrap();
        assert_eq!(deps, [runtime.clone()]);
        let mut incompatible = runtime;
        incompatible.version = "2".into();
        assert_eq!(
            unir_dependencias(&mut deps, &[incompatible]).unwrap_err(),
            "Versiones incompatibles de csv: 1 y 2."
        );
    }

    #[test]
    fn planes_y_objetivos_anteriores_conservan_el_json() {
        let fase = json!({"id":"1","titulo":"Base","area":"docs","detalle":"Preparar","archivos":["base.md"]});
        let guardado = json!({"fases":[fase.clone()],"dependencias":[]});
        let plan: PlanProyecto = serde_json::from_value(guardado.clone()).unwrap();
        assert_eq!(serde_json::to_value(plan).unwrap(), guardado);
        let objetivo = json!({"plan_fase": fase});
        #[derive(Serialize, Deserialize)]
        struct DatosObjetivo {
            plan_fase: FasePrevista,
        }
        let datos: DatosObjetivo = serde_json::from_value(objetivo.clone()).unwrap();
        assert_eq!(serde_json::to_value(datos).unwrap(), objetivo);
    }
}
