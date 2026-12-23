use crate::{Operador, Paso, datos, validar_id};
use std::collections::HashSet;

pub fn validar_pasos(pasos: &[Paso]) -> Result<(), String> {
    if pasos.is_empty() {
        return Err("La automatización debe tener entre 1 y 20 pasos.".into());
    }
    let mut vistos = HashSet::new();
    validar_lista(pasos, &HashSet::new(), &mut vistos, 0, false)
}

fn validar_lista(
    pasos: &[Paso],
    previos: &HashSet<String>,
    vistos: &mut HashSet<String>,
    nivel: usize,
    repetir: bool,
) -> Result<(), String> {
    let mut anteriores = previos.clone();
    for (i, paso) in pasos.iter().enumerate() {
        if nivel > 2 {
            return Err("Se permiten hasta dos niveles de anidación.".into());
        }
        let id = paso.id(i);
        validar_id(&id)?;
        if !vistos.insert(id.clone()) {
            return Err(format!("El paso «{id}» está repetido."));
        }
        if vistos.len() > 20 {
            return Err("Se permiten hasta 20 pasos en total.".into());
        }
        paso.validar()?;
        let refs = |texto: &str| datos::validar_referencias(texto, &anteriores, &id, repetir);
        match paso {
            Paso::Agente { instruccion, .. } => refs(instruccion)?,
            Paso::Archivo {
                nombre, contenido, ..
            } => {
                refs(nombre)?;
                refs(contenido)?;
            }
            Paso::Condicion { reglas, si, no, .. } => {
                for regla in reglas {
                    refs(&regla.valor)?;
                    if !matches!(regla.operador, Operador::Vacio | Operador::NoVacio) {
                        refs(&regla.comparar)?;
                    }
                }
                validar_lista(si, &anteriores, vistos, nivel + 1, repetir)?;
                validar_lista(no, &anteriores, vistos, nivel + 1, repetir)?;
            }
            Paso::Repetir { lista, pasos, .. } => {
                refs(lista)?;
                datos::referencia_unica(lista)?;
                validar_lista(pasos, &anteriores, vistos, nivel + 1, true)?;
            }
            Paso::Desconocido(_) => {}
        }
        anteriores.insert(id);
    }
    Ok(())
}

pub fn costo(pasos: &[Paso]) -> u64 {
    pasos
        .iter()
        .map(|p| {
            let base = match p {
                Paso::Agente { .. } => 1,
                Paso::Condicion { si, no, .. } => costo(si).max(costo(no)),
                Paso::Repetir { tope, pasos, .. } => u64::from(*tope).saturating_mul(costo(pasos)),
                Paso::Archivo { .. } | Paso::Desconocido(_) => 0,
            };
            base.saturating_mul(u64::from(p.fallos().reintentos) + 1)
        })
        .fold(0, u64::saturating_add)
}

// La prueba aislada recibe las salidas anteriores de ejemplo, sin validar
// instrucciones de otros pasos que todavía pueden estar en edición.
pub fn preparar_prueba(pasos: &[Paso], id: &str) -> Result<(Paso, Vec<String>), String> {
    fn buscar(
        pasos: &[Paso],
        id: &str,
        previos: &[String],
        nivel: usize,
        repetir: bool,
    ) -> Result<Option<(Paso, Vec<String>)>, String> {
        let mut anteriores = previos.to_vec();
        for (i, p) in pasos.iter().enumerate() {
            let actual = p.id(i);
            if actual == id {
                let disponibles: HashSet<String> = anteriores.iter().cloned().collect();
                if disponibles.len() != anteriores.len() {
                    return Err("Hay identificadores de paso repetidos.".into());
                }
                let mut vistos = disponibles.clone();
                validar_lista(
                    std::slice::from_ref(p),
                    &disponibles,
                    &mut vistos,
                    nivel,
                    repetir,
                )?;
                return Ok(Some((p.clone(), anteriores)));
            }
            let encontrado = match p {
                Paso::Condicion { si, no, .. } => buscar(si, id, &anteriores, nivel + 1, repetir)?
                    .or(buscar(no, id, &anteriores, nivel + 1, repetir)?),
                Paso::Repetir { pasos, .. } => buscar(pasos, id, &anteriores, nivel + 1, true)?,
                _ => None,
            };
            if encontrado.is_some() {
                return Ok(encontrado);
            }
            anteriores.push(actual);
        }
        Ok(None)
    }
    buscar(pasos, id, &[], 0, false)?.ok_or("No se encontró el paso.".into())
}
