use crate::{Corrida, RegistroPaso};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

pub(crate) fn referencias(texto: &str) -> Result<Vec<(&str, &str)>, String> {
    let mut resto = texto;
    let mut refs = Vec::new();
    while let Some(inicio) = resto.find("{{") {
        resto = &resto[inicio..];
        let fin = resto
            .find("}}")
            .ok_or("Falta cerrar una referencia con }}.")?;
        let completa = &resto[..fin + 2];
        let ruta = resto[2..fin].trim();
        let partes: Vec<_> = ruta.split('.').collect();
        if partes
            .iter()
            .any(|p| p.is_empty() || p.contains(['{', '}']))
            || !(matches!(ruta, "fecha" | "indice")
                || matches!(
                    partes.as_slice(),
                    ["pasos", _, "salida", ..] | ["disparador", _, ..] | ["elemento", ..]
                ))
        {
            return Err(format!("La referencia «{ruta}» no es válida."));
        }
        refs.push((completa, ruta));
        resto = &resto[fin + 2..];
    }
    Ok(refs)
}

pub(crate) fn referencia_unica(texto: &str) -> Result<&str, String> {
    match referencias(texto)?.as_slice() {
        [(completa, ruta)] if *completa == texto.trim() => Ok(ruta),
        _ => Err("Elegí una referencia a una lista.".into()),
    }
}

pub(crate) fn validar_referencias(
    texto: &str,
    anteriores: &HashSet<String>,
    actual: &str,
    repetir: bool,
) -> Result<(), String> {
    for (_, ruta) in referencias(texto)? {
        let p: Vec<_> = ruta.split('.').collect();
        if p[0] == "pasos" && (p[1] == actual || !anteriores.contains(p[1])) {
            return Err(format!(
                "La referencia «{ruta}» debe apuntar a un paso anterior."
            ));
        }
        if matches!(p[0], "elemento" | "indice") && !repetir {
            return Err(format!(
                "La referencia «{ruta}» solo se puede usar dentro de repetir."
            ));
        }
    }
    Ok(())
}

pub(crate) fn datos(texto: &str) -> String {
    let marca = uuid::Uuid::new_v4();
    format!(
        "\n<datos-{marca}>\n{}\n</datos-{marca}>\n",
        serde_json::to_string(texto).unwrap()
    )
}

#[derive(Clone, Default)]
pub(crate) struct Contexto {
    pub pasos: HashMap<String, RegistroPaso>,
    pub elemento: Option<Value>,
    pub indice: Option<usize>,
}

pub(crate) fn texto(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        v => v.to_string(),
    }
}

pub(crate) fn valor(
    ruta: &str,
    corrida: &Corrida,
    contexto: &Contexto,
    crudo: bool,
) -> Result<Value, String> {
    let partes: Vec<_> = ruta.split('.').collect();
    let (mut valor, campos) = match partes[0] {
        "fecha" => (
            chrono::DateTime::from_timestamp_millis(corrida.inicio)
                .map(|d| Value::String(d.to_rfc3339())),
            &partes[1..],
        ),
        "disparador" => (Some(corrida.disparador.clone()), &partes[1..]),
        "elemento" => (contexto.elemento.clone(), &partes[1..]),
        "indice" => (contexto.indice.map(Value::from), &partes[1..]),
        _ => {
            let paso = contexto.pasos.get(partes[1]);
            let salida = paso.and_then(|p| {
                if partes.len() == 3 {
                    if crudo {
                        p.salida_json
                            .clone()
                            .or_else(|| p.salida.clone().map(Value::String))
                    } else {
                        p.salida.clone().map(Value::String)
                    }
                } else {
                    p.salida_json.clone()
                }
            });
            (salida, &partes[3..])
        }
    };
    for campo in campos {
        valor = valor.and_then(|v| {
            v.get(*campo)
                .cloned()
                .or_else(|| campo.parse::<usize>().ok().and_then(|i| v.get(i).cloned()))
        });
    }
    valor.ok_or_else(|| format!("No existe la referencia «{ruta}»."))
}

pub(crate) fn resolver(
    texto: &str,
    corrida: &Corrida,
    contexto: &Contexto,
    crudo: bool,
) -> Result<String, String> {
    let mut resultado = String::new();
    let mut resto = texto;
    for (completa, ruta) in referencias(texto)? {
        let inicio = resto.find(completa).unwrap();
        resultado.push_str(&resto[..inicio]);
        let v = self::texto(&valor(ruta, corrida, contexto, crudo)?);
        resultado.push_str(&if crudo { v } else { datos(&v) });
        resto = &resto[inicio + completa.len()..];
        if resultado.len() > 512 * 1024 {
            return Err("La entrada del paso supera el tamaño permitido.".into());
        }
    }
    resultado.push_str(resto);
    if resultado.len() > 512 * 1024 {
        return Err("La entrada del paso supera el tamaño permitido.".into());
    }
    Ok(resultado)
}

pub(crate) fn json_envuelto(s: &str) -> Option<Value> {
    let s = s.trim();
    serde_json::from_str(s).ok().or_else(|| {
        let interior = s.strip_prefix("```json")?.strip_suffix("```")?;
        let interior = interior
            .strip_prefix("\r\n")
            .or_else(|| interior.strip_prefix('\n'))?;
        serde_json::from_str(interior.trim()).ok()
    })
}
