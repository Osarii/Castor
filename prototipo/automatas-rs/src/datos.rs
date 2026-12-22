use crate::Corrida;
use std::collections::HashSet;

fn referencias(texto: &str) -> Result<Vec<(&str, &str)>, String> {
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
        if ruta != "fecha"
            && !matches!(
                partes.as_slice(),
                ["pasos", _, "salida", ..] | ["disparador", _, ..]
            )
        {
            return Err(format!("La referencia «{ruta}» no es válida."));
        }
        refs.push((completa, ruta));
        resto = &resto[fin + 2..];
    }
    Ok(refs)
}

pub(crate) fn validar_referencias(
    texto: &str,
    anteriores: &HashSet<String>,
    actual: &str,
) -> Result<(), String> {
    for (_, ruta) in referencias(texto)? {
        let p: Vec<_> = ruta.split('.').collect();
        if p[0] == "pasos" && (p[1] == actual || !anteriores.contains(p[1])) {
            return Err(format!(
                "La referencia «{ruta}» debe apuntar a un paso anterior."
            ));
        }
    }
    Ok(())
}

// Los valores se serializan como cadenas JSON dentro de un bloque de datos con
// delimitador único. Nunca se vuelven a interpretar como plantillas.
pub(crate) fn datos(texto: &str) -> String {
    let marca = uuid::Uuid::new_v4();
    format!(
        "\n<datos-{marca}>\n{}\n</datos-{marca}>\n",
        serde_json::to_string(texto).unwrap()
    )
}

pub(crate) fn resolver(texto: &str, corrida: &Corrida) -> Result<String, String> {
    let refs = referencias(texto)?;
    let mut resultado = String::new();
    let mut resto = texto;
    for (completa, ruta) in refs {
        let inicio = resto.find(completa).unwrap();
        resultado.push_str(&resto[..inicio]);
        let partes: Vec<_> = ruta.split('.').collect();
        let valor = if ruta == "fecha" {
            chrono::DateTime::from_timestamp_millis(corrida.inicio).map(|d| d.to_rfc3339())
        } else {
            let (valor, campos) = if partes[0] == "disparador" {
                (Some(corrida.disparador.clone()), &partes[1..])
            } else {
                let paso = corrida.pasos.iter().find(|p| p.id == partes[1]);
                if partes.len() == 3 {
                    let salida = paso.and_then(|p| p.salida.clone());
                    let salida =
                        salida.ok_or_else(|| format!("No existe la referencia «{ruta}»."))?;
                    resultado.push_str(&datos(&salida));
                    if resultado.len() > 512 * 1024 {
                        return Err("La entrada del paso supera el tamaño permitido.".into());
                    }
                    resto = &resto[inicio + completa.len()..];
                    continue;
                }
                (paso.and_then(|p| p.salida_json.clone()), &partes[3..])
            };
            let mut valor = valor;
            for campo in campos {
                valor = valor.and_then(|v| v.get(*campo).cloned());
            }
            valor.map(|v| match v {
                serde_json::Value::String(s) => s,
                v => v.to_string(),
            })
        }
        .ok_or_else(|| format!("No existe la referencia «{ruta}»."))?;
        resultado.push_str(&datos(&valor));
        if resultado.len() > 512 * 1024 {
            return Err("La entrada del paso supera el tamaño permitido.".into());
        }
        resto = &resto[inicio + completa.len()..];
    }
    resultado.push_str(resto);
    if resultado.len() > 512 * 1024 {
        return Err("La entrada del paso supera el tamaño permitido.".into());
    }
    Ok(resultado)
}
