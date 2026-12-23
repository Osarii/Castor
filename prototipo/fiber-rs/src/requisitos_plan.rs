//! Puntos numerados de un pedido largo y control de que el plan los cubra todos.
use crate::planificacion_fases::{Cita, FasePrevista};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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

impl Fragmentacion {
    /// Los separadores sin letras ni números no piden nada: no se numeran ni se controlan.
    pub fn puntos(&self) -> impl Iterator<Item = &Fragmento> {
        self.fragmentos
            .iter()
            .filter(|f| f.texto.chars().any(char::is_alphanumeric))
    }

    /// El pedido completo una sola vez: títulos en su lugar y cada punto con su número.
    pub fn numerado(&self) -> String {
        let mut salida = String::new();
        let mut siguiente = 0;
        for f in &self.fragmentos {
            let hasta = f.titulos.last().map_or(0, |i| i + 1);
            while siguiente < hasta {
                salida.push_str(&self.titulos[siguiente]);
                siguiente += 1;
            }
            if f.texto.chars().any(char::is_alphanumeric) {
                salida.push_str(&format!("[{}] ", f.id));
            }
            salida.push_str(&f.texto);
        }
        salida.extend(self.titulos[siguiente..].iter().map(String::as_str));
        salida
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TipoFuera {
    Contexto,
    Proceso,
    Exclusion,
}

/// Punto que el agente declaró fuera de las fases, con su motivo.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Fuera {
    pub id: String,
    pub tipo: TipoFuera,
    pub motivo: String,
}

pub const FORMATO_COBERTURA: &str = r#"La solicitud viene numerada: cada punto empieza con [Fn] y los títulos dan contexto. Agrega al mismo objeto JSON dos campos más. cobertura indica, por id de fase, qué puntos comprueba cada criterio, con la posición del criterio desde 1 y los números de punto: {"fase-1":{"1":[3,4],"2":[7]}}. Cita un punto solo donde un criterio lo comprueba de verdad. Si un punto tiene varias exigencias, cítalo en todos los criterios que correspondan, también en fases distintas. fuera lista los puntos que no van en ninguna fase: [{"puntos":[1],"tipo":"contexto","motivo":"Presenta el taller"}], con tipo contexto, proceso (cómo se ejecuta el trabajo) o exclusion (lo que no se hace) y un motivo de pocas palabras. Las condiciones que debe cumplir el resultado se citan en cobertura. Cada punto aparece en cobertura o en fuera; antes de responder recorre los números uno por uno. No repitas el texto de los puntos."#;

/// Acepta `3`, `"3"` y `"F3"`; lo que no exista se descarta y el punto queda sin cubrir.
fn ids_de(valor: &Value, puntos: &HashSet<&str>) -> Vec<String> {
    let lista = match valor {
        Value::Array(lista) => lista.as_slice(),
        otro => std::slice::from_ref(otro),
    };
    lista
        .iter()
        .filter_map(|v| match v {
            Value::Number(n) => Some(format!("F{n}")),
            Value::String(s) => Some(format!("F{}", s.trim().trim_start_matches(['F', 'f']))),
            _ => None,
        })
        .filter(|id| puntos.contains(id.as_str()))
        .collect()
}

fn citar(fase: &mut FasePrevista, punto: String, criterio: usize) {
    let cita = Cita { punto, criterio };
    if !fase.cubre.contains(&cita) {
        fase.cubre.push(cita);
    }
}

fn criterio_existe(fase: &FasePrevista, posicion: usize) -> bool {
    posicion
        .checked_sub(1)
        .and_then(|i| fase.criterios.get(i))
        .is_some_and(|c| !c.trim().is_empty())
}

fn leer_fuera(valor: &Value, puntos: &HashSet<&str>) -> Vec<Fuera> {
    let mut vistos = HashSet::new();
    valor
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| {
            let tipo = serde_json::from_value(v["tipo"].clone()).ok()?;
            let motivo = v["motivo"].as_str()?.trim();
            (!motivo.is_empty()).then(|| (ids_de(&v["puntos"], puntos), tipo, motivo.to_owned()))
        })
        .flat_map(|(ids, tipo, motivo)| {
            ids.into_iter().map(move |id| Fuera {
                id,
                tipo,
                motivo: motivo.clone(),
            })
        })
        .filter(|f| vistos.insert(f.id.clone()))
        .collect()
}

fn ids_puntos(partes: &Fragmentacion) -> HashSet<&str> {
    partes.puntos().map(|f| f.id.as_str()).collect()
}

fn citados(fases: &[FasePrevista]) -> HashSet<&str> {
    fases
        .iter()
        .flat_map(|f| f.cubre.iter().map(|c| c.punto.as_str()))
        .collect()
}

/// Anota en cada fase los puntos que cubre y devuelve los declarados fuera.
/// Una cita a una fase, un punto o un criterio que no existe se descarta: ese punto queda sin
/// cubrir y sale en la consulta corta, en lugar de rechazar todo el plan.
pub fn aplicar_cobertura(
    respuesta: &Value,
    fases: &mut [FasePrevista],
    partes: &Fragmentacion,
) -> Result<Vec<Fuera>, String> {
    let puntos = ids_puntos(partes);
    let cobertura = respuesta["cobertura"].as_object().ok_or(
        "Falta el campo cobertura con los puntos que comprueba cada criterio, por id de fase.",
    )?;
    for fase in fases.iter_mut() {
        fase.cubre.clear();
        for (criterio, citas) in cobertura.get(&fase.id).and_then(Value::as_object).into_iter().flatten() {
            let Some(criterio) = criterio.trim().parse().ok().filter(|&c| criterio_existe(fase, c)) else {
                continue;
            };
            for punto in ids_de(citas, &puntos) {
                citar(fase, punto, criterio);
            }
        }
    }
    let citados = citados(fases);
    if citados.is_empty() {
        return Err("El campo cobertura no cita ningún punto existente con un criterio existente.".into());
    }
    let mut fuera = leer_fuera(&respuesta["fuera"], &puntos);
    fuera.retain(|f| !citados.contains(f.id.as_str()));
    Ok(fuera)
}

/// Puntos que no cubre ninguna fase ni figuran entre los resueltos de otra forma.
pub fn sin_cubrir<'a>(
    partes: &'a Fragmentacion,
    fases: &[FasePrevista],
    resueltos: &HashSet<&str>,
) -> Vec<&'a Fragmento> {
    let citados = citados(fases);
    partes
        .puntos()
        .filter(|f| !citados.contains(f.id.as_str()) && !resueltos.contains(f.id.as_str()))
        .collect()
}

pub fn ids_fuera(fuera: &[Fuera]) -> HashSet<&str> {
    fuera.iter().map(|f| f.id.as_str()).collect()
}

/// Consulta corta: solo los puntos olvidados y un resumen de las fases.
pub fn instrucciones_agregados(
    partes: &Fragmentacion,
    faltan: &[&Fragmento],
    fases: &[FasePrevista],
) -> String {
    let mut titulos_usados = HashSet::new();
    let mut texto = String::new();
    for f in faltan {
        for &i in &f.titulos {
            if titulos_usados.insert(i) {
                texto.push_str(&partes.titulos[i]);
            }
        }
        texto.push_str(&format!("[{}] {}", f.id, f.texto));
        if !texto.ends_with('\n') {
            texto.push('\n');
        }
    }
    let resumen: Vec<_> = fases
        .iter()
        .map(|f| {
            json!({"id": f.id, "titulo": f.titulo, "area": f.area, "objetivo": f.objetivo,
                "criterios": f.criterios, "archivos": f.archivos})
        })
        .collect();
    format!(
        r#"Un plan de fases aceptado dejó sin cubrir los puntos del pedido que van al final. Decide en qué fase va cada uno y devuelve solo un objeto JSON con lo que se agrega; no repitas ni cambies lo que ya existe. No ejecutes herramientas ni escribas en el repositorio.
agregados: [{{"fase":"fase-1","criterios":["Criterio verificable"],"pasos":["Paso"],"pruebas":["Prueba"],"archivos":["ruta/exacta.ts"]}}]. Omite las listas vacías y las fases sin cambios. Los archivos son rutas relativas exactas que la fase todavía no tenga, sin manifiestos ni lockfiles; una fase backend no lleva archivos de interfaz ni una frontend archivos de servidor.
cobertura: {{"fase-1":{{"4":[12]}}}}, con la posición del criterio y los números de punto. Las posiciones siguen la lista de criterios de la fase: primero los que ya tiene y después los que agregues. Si un criterio existente ya comprueba el punto, cítalo sin agregar nada.
fuera: [{{"puntos":[1],"tipo":"contexto","motivo":"Pocas palabras"}}], con tipo contexto, proceso o exclusion, solo para puntos que no piden nada al resultado.
Cada punto pendiente aparece en cobertura o en fuera.
Fases (datos): {}
Puntos pendientes con sus títulos (datos):
{texto}"#,
        json!(resumen),
    )
}

/// Agrega a cada fase lo que devolvió la consulta corta, sin tocar lo que ya tenía.
/// Una fase cuyos agregados incumplen las reglas (`validar`) queda como estaba.
pub fn unir_agregados(
    respuesta: &Value,
    fases: &mut Vec<FasePrevista>,
    fuera: &mut Vec<Fuera>,
    partes: &Fragmentacion,
    validar: impl Fn(&[FasePrevista]) -> Result<(), String>,
) {
    let resueltos = ids_fuera(fuera);
    let pendientes: HashSet<String> = sin_cubrir(partes, fases, &resueltos)
        .into_iter()
        .map(|f| f.id.clone())
        .collect();
    let pendientes: HashSet<&str> = pendientes.iter().map(String::as_str).collect();
    let nada = vec![];
    let agregados = respuesta["agregados"].as_array().unwrap_or(&nada);
    for i in 0..fases.len() {
        let mut fase = fases[i].clone();
        let existentes = fase.criterios.len();
        let propios: Vec<_> = agregados
            .iter()
            .filter(|a| a["fase"].as_str() == Some(&fase.id) || a["fase"].as_i64().is_some_and(|n| n.to_string() == fase.id))
            .collect();
        let textos = |campo: &str| -> Vec<String> {
            propios
                .iter()
                .flat_map(|a| a[campo].as_array().into_iter().flatten())
                .map(|v| v.as_str().unwrap_or_default().trim().to_owned())
                .collect()
        };
        let nuevos = textos("criterios");
        let agregar = |campo: &str, lista: &mut Vec<String>| {
            for texto in textos(campo) {
                if !texto.is_empty() && !lista.contains(&texto) {
                    lista.push(texto);
                }
            }
        };
        agregar("criterios", &mut fase.criterios);
        agregar("pasos", &mut fase.pasos);
        agregar("pruebas", &mut fase.pruebas);
        agregar("archivos", &mut fase.archivos);
        for (criterio, citas) in respuesta["cobertura"][&fase.id].as_object().into_iter().flatten() {
            let Ok(posicion) = criterio.trim().parse::<usize>() else {
                continue;
            };
            // Un criterio repetido no se agrega dos veces: la cita pasa al que ya estaba.
            let posicion = if posicion <= existentes {
                Some(posicion)
            } else {
                nuevos
                    .get(posicion - existentes - 1)
                    .and_then(|texto| fase.criterios.iter().position(|c| c == texto))
                    .map(|i| i + 1)
            };
            let Some(posicion) = posicion.filter(|&p| criterio_existe(&fase, p)) else {
                continue;
            };
            for punto in ids_de(citas, &pendientes) {
                citar(&mut fase, punto, posicion);
            }
        }
        if fase == fases[i] {
            continue;
        }
        let anterior = std::mem::replace(&mut fases[i], fase);
        if let Err(e) = validar(fases) {
            eprintln!("No se unieron los agregados de la fase {}: {e}", anterior.id);
            fases[i] = anterior;
        }
    }
    let citados = citados(fases);
    fuera.extend(
        leer_fuera(&respuesta["fuera"], &pendientes)
            .into_iter()
            .filter(|f| !citados.contains(f.id.as_str())),
    );
}

/// Lo que la persona resolvió en pantalla sin asignarlo a una fase.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct RevisionPuntos {
    /// Puntos que deja fuera porque así los declaró el agente.
    #[serde(default)]
    pub fuera: Vec<String>,
    #[serde(default)]
    pub retirados: Vec<String>,
}

/// Impide crear el proyecto mientras quede un punto del pedido sin fase ni decisión.
pub fn validar_creacion(
    partes: &Fragmentacion,
    fases: &[FasePrevista],
    fuera: &[Fuera],
    revision: &RevisionPuntos,
) -> Result<(), String> {
    let puntos = ids_puntos(partes);
    let declarados = ids_fuera(fuera);
    for fase in fases {
        for c in &fase.cubre {
            if !puntos.contains(c.punto.as_str()) || !criterio_existe(fase, c.criterio) {
                return Err(format!(
                    "«{}» cita {} en el criterio {}, que no existe.",
                    fase.titulo, c.punto, c.criterio
                ));
            }
        }
    }
    if let Some(id) = revision.fuera.iter().find(|id| !declarados.contains(id.as_str())) {
        return Err(format!("El agente no declaró fuera el punto {id}."));
    }
    if let Some(id) = revision.retirados.iter().find(|id| !puntos.contains(id.as_str())) {
        return Err(format!("El punto retirado {id} no existe."));
    }
    let resueltos = revision.fuera.iter().chain(&revision.retirados).map(String::as_str).collect();
    let faltan = sin_cubrir(partes, fases, &resueltos);
    if faltan.is_empty() {
        return Ok(());
    }
    let lista: Vec<_> = faltan.iter().map(|f| format!("{}: {}", f.id, f.texto.trim())).collect();
    Err(format!(
        "Quedan puntos del pedido sin resolver. Asignalos a una fase o retiralos:\n{}",
        lista.join("\n")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan_stack::PlanProyecto;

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

    fn plan() -> Vec<FasePrevista> {
        serde_json::from_value(json!([
            {"id":"a","titulo":"A","area":"docs","detalle":"","archivos":["a.md"],"pasos":["Uno"],
                "criterios":["Exporta","Importa"],"pruebas":["Leer"]},
            {"id":"b","titulo":"B","area":"docs","detalle":"","archivos":["b.md"],"criterios":["Borra"]}
        ]))
        .unwrap()
    }

    #[test]
    fn numera_una_sola_vez_y_conserva_los_titulos_en_su_lugar() {
        let pedido = "Intro\n\n# Uno\n\n## Vacío\n\n# Dos\n- A\n\nX | Y\n--- | ---\n1 | 2\n\n## Final\n";
        let partes = fragmentar(pedido);
        assert_eq!(
            partes.numerado(),
            "[F1] Intro\n# Uno\n## Vacío\n# Dos\n[F2] - A\n[F3] X | Y\n--- | ---\n[F5] 1 | 2\n## Final\n"
        );
        let ids: Vec<_> = partes.puntos().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, ["F1", "F2", "F3", "F5"]);
    }

    #[test]
    fn citas_inexistentes_dejan_el_punto_sin_cubrir() {
        let partes = fragmentar("- Uno\n- Dos\n- Tres\n- Cuatro\n- Cinco\n");
        let mut fases = plan();
        let fuera = aplicar_cobertura(
            &json!({"cobertura":{"a":{"1":[1,"F2",99],"3":[3]},"zz":{"1":[4]},"b":{"1":["2"]}},
                "fuera":[{"puntos":[1,4],"tipo":"contexto","motivo":"Datos"},{"puntos":[5],"tipo":"contexto","motivo":" "}]}),
            &mut fases,
            &partes,
        )
        .unwrap();
        assert_eq!(fuera, [Fuera { id: "F4".into(), tipo: TipoFuera::Contexto, motivo: "Datos".into() }]);
        let faltan = sin_cubrir(&partes, &fases, &ids_fuera(&fuera));
        assert_eq!(faltan.iter().map(|f| f.id.as_str()).collect::<Vec<_>>(), ["F3", "F5"]);
        assert_eq!(fases[1].cubre, [Cita { punto: "F2".into(), criterio: 1 }]);
        for mala in [json!({}), json!({"cobertura":[]}), json!({"cobertura":{"a":{"9":[1]}}})] {
            assert!(aplicar_cobertura(&mala, &mut fases, &partes).unwrap_err().contains("cobertura"));
        }
    }

    #[test]
    fn unir_agregados_solo_suma_y_descarta_la_fase_que_no_valida() {
        let partes = fragmentar("- Uno\n- Dos\n- Tres\n- Cuatro\n");
        let mut fases = plan();
        let mut fuera =
            aplicar_cobertura(&json!({"cobertura":{"a":{"1":[1]}}}), &mut fases, &partes).unwrap();
        let antes = fases.clone();
        let respuesta = json!({
            "agregados":[
                {"fase":"a","criterios":["Importa","Avisa"],"pasos":["Uno","Avisar"],"pruebas":["Ver aviso"],"archivos":["aviso.md"]},
                {"fase":"b","criterios":["Prohibido"]}],
            "cobertura":{"a":{"3":[2],"4":[3,1]},"b":{"2":[4]}},
            "fuera":[{"puntos":[1],"tipo":"contexto","motivo":"No corresponde"}]});
        unir_agregados(&respuesta, &mut fases, &mut fuera, &partes, |fases| {
            if fases[1].criterios.len() > 1 { Err("No".into()) } else { Ok(()) }
        });
        assert_eq!(fases[1], antes[1]);
        assert_eq!(fases[0].criterios, ["Exporta", "Importa", "Avisa"]);
        assert_eq!(fases[0].pasos, ["Uno", "Avisar"]);
        assert_eq!(fases[0].archivos, ["a.md", "aviso.md"]);
        let citas: Vec<_> = fases[0].cubre.iter().map(|c| (c.punto.as_str(), c.criterio)).collect();
        assert_eq!(citas, [("F1", 1), ("F2", 2), ("F3", 3)]);
        assert!(fuera.is_empty());
        assert_eq!(sin_cubrir(&partes, &fases, &HashSet::new())[0].id, "F4");
    }

    #[test]
    fn la_creacion_exige_resolver_cada_punto() {
        let partes = fragmentar("- Uno\n- Dos\n- Tres\n");
        let mut fases = plan();
        let fuera = aplicar_cobertura(
            &json!({"cobertura":{"a":{"1":[1]}},"fuera":[{"puntos":[2],"tipo":"proceso","motivo":"Orden"}]}),
            &mut fases, &partes).unwrap();
        let revision = |fuera: &[&str], retirados: &[&str]| RevisionPuntos {
            fuera: fuera.iter().map(|s| s.to_string()).collect(),
            retirados: retirados.iter().map(|s| s.to_string()).collect(),
        };
        let validar = |fases: &[FasePrevista], r| validar_creacion(&partes, fases, &fuera, &r);
        assert!(validar(&fases, revision(&["F2"], &[])).unwrap_err().contains("F3: - Tres"));
        assert!(validar(&fases, revision(&[], &["F3"])).unwrap_err().contains("F2: - Dos"));
        validar(&fases, revision(&["F2"], &["F3"])).unwrap();
        assert!(validar(&fases, revision(&["F2", "F3"], &[])).unwrap_err().contains("F3"));
        assert!(validar(&fases, revision(&["F2"], &["F3", "F9"])).unwrap_err().contains("F9"));
        fases[0].criterios.clear();
        assert!(validar(&fases, revision(&["F2"], &["F3"])).unwrap_err().contains("F1"));
    }

    #[test]
    fn planes_y_objetivos_anteriores_conservan_el_json() {
        let fase = json!({"id":"1","titulo":"Base","area":"docs","detalle":"Preparar","archivos":["base.md"]});
        let guardado = json!({"fases":[fase.clone()],"dependencias":[]});
        let plan: PlanProyecto = serde_json::from_value(guardado.clone()).unwrap();
        assert_eq!(serde_json::to_value(plan).unwrap(), guardado);
        let mut objetivo = json!({"plan_fase": fase});
        objetivo["plan_fase"]["requisitos"] = json!(["R1"]);
        #[derive(Serialize, Deserialize)]
        struct DatosObjetivo {
            plan_fase: FasePrevista,
        }
        let datos: DatosObjetivo = serde_json::from_value(objetivo.clone()).unwrap();
        assert_eq!(serde_json::to_value(datos).unwrap(), objetivo);
    }
}
