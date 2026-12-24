use super::{CapaStack, DatoFaltante, RevisionPedido, MAX_DATOS_FALTANTES, MAX_TECNOLOGIA_CHARS};

const NOMBRE: &str = "nombre_negocio";
const MOTIVO_ANIMACION: &str = "El pedido incluye animaciones e interacción";

pub(super) fn ajustar_recomendaciones(
    revision: &mut RevisionPedido,
    pedido: &str,
    nombre_en_pedido: Option<&str>,
    proyecto_existente: bool,
) {
    let original = normalizar(pedido);
    let especificacion = normalizar(&revision.prompt);
    let cambio_puntual = proyecto_existente
        && original.split_whitespace().next().is_some_and(|verbo| {
            matches!(
                verbo,
                "corrige"
                    | "arregla"
                    | "cambia"
                    | "ajusta"
                    | "actualiza"
                    | "renombra"
                    | "fix"
                    | "change"
                    | "update"
                    | "rename"
            )
        });
    let con_marca = match revision.tipo_proyecto.as_deref() {
        Some("landing" | "sitio_web" | "tienda" | "app_movil" | "app_escritorio" | "juego") => true,
        Some("otro") if revision.stack.iter().any(|capa| capa.capa == "frontend") => true,
        None | Some("otro") => [&original, &especificacion].iter().any(|texto| {
            texto.split_whitespace().any(|p| {
                matches!(
                    p,
                    "interfaz"
                        | "interface"
                        | "gui"
                        | "frontend"
                        | "landing"
                        | "pagina"
                        | "web"
                        | "website"
                        | "tienda"
                        | "juego"
                        | "pantalla"
                )
            })
        }),
        _ => false,
    };
    if cambio_puntual {
        revision.datos_faltantes.clear();
    } else if nombre_explicito(pedido, nombre_en_pedido) {
        revision.datos_faltantes.retain(|dato| dato.clave != NOMBRE);
    } else if con_marca {
        if let Some(nombre) = revision
            .datos_faltantes
            .iter_mut()
            .find(|dato| dato.clave == NOMBRE)
        {
            nombre.obligatorio = true;
        } else {
            revision.datos_faltantes.insert(
                0,
                DatoFaltante {
                    clave: NOMBRE.into(),
                    pregunta: "¿Cómo se llama el negocio o la marca?".into(),
                    obligatorio: true,
                    fase: None,
                },
            );
            revision.datos_faltantes.truncate(MAX_DATOS_FALTANTES);
        }
    }

    if [pedido, revision.prompt.as_str()]
        .into_iter()
        .flat_map(|texto| texto.split(['.', ';', '\n']))
        .any(|fragmento| pide_animacion_o_interaccion(&normalizar(fragmento)))
    {
        ajustar_frontend(&mut revision.stack, pide_motor_propio(&original));
    }
}

/// El pedido exige un motor de animación propio en lugar de una biblioteca.
fn pide_motor_propio(texto: &str) -> bool {
    [
        "motor propio",
        "motor de movimiento propio",
        "motor de animacion propio",
        "motor de animaciones propio",
    ]
    .iter()
    .any(|frase| texto.contains(frase))
}

fn nombre_explicito(pedido: &str, evidencia: Option<&str>) -> bool {
    let normalizado = normalizar(pedido);
    if evidencia.map(str::trim).is_some_and(|nombre| {
        super::es_linea_segura(nombre, 80)
            && !matches!(
                normalizar(nombre).as_str(),
                "por confirmar" | "sin nombre" | "pendiente"
            )
            && pedido.match_indices(nombre).any(|(inicio, _)| {
                let fin = inicio + nombre.len();
                !pedido[..inicio]
                    .chars()
                    .next_back()
                    .is_some_and(char::is_alphanumeric)
                    && !pedido[fin..]
                        .chars()
                        .next()
                        .is_some_and(char::is_alphanumeric)
            })
    }) {
        return true;
    }
    pedido.split(['.', ';', '\n']).any(|linea| {
        let Some((etiqueta, valor)) = linea.split_once(':') else {
            return false;
        };
        matches!(
            normalizar(etiqueta).as_str(),
            "nombre"
                | "nombre del negocio"
                | "nombre de la marca"
                | "nombre de la empresa"
                | "nombre del proyecto"
                | "nombre de la app"
                | "nombre de la tienda"
                | "nombre del juego"
                | "negocio"
                | "marca"
                | "empresa"
                | "brand name"
                | "business name"
        ) && !matches!(
            normalizar(valor).as_str(),
            "" | "por confirmar" | "sin nombre" | "pendiente"
        )
    }) || [
        " se llama ",
        " llamado ",
        " llamada ",
        " titulado ",
        " titulada ",
        " named ",
        " called ",
    ]
    .iter()
    .any(|patron| {
        normalizado.split_once(patron).is_some_and(|(_, resto)| {
            !matches!(resto, "" | "por confirmar" | "sin nombre" | "pendiente")
                && !resto.starts_with("a la accion")
                && !resto.starts_with("a una accion")
        })
    })
}

fn normalizar(texto: &str) -> String {
    let sin_tildes: String = texto
        .to_lowercase()
        .chars()
        .filter_map(|c| {
            Some(match c {
                'á' | 'à' | 'ä' => 'a',
                'é' | 'è' | 'ë' => 'e',
                'í' | 'ì' | 'ï' => 'i',
                'ó' | 'ò' | 'ö' => 'o',
                'ú' | 'ù' | 'ü' => 'u',
                '\u{0300}'..='\u{036f}' => return None,
                c if c.is_alphanumeric() => c,
                _ => ' ',
            })
        })
        .collect();
    sin_tildes.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn pide_animacion_o_interaccion(texto: &str) -> bool {
    let mut negado = false;
    for palabra in texto.split_whitespace() {
        if matches!(palabra, "sin" | "no" | "without" | "not" | "neither") {
            negado = true;
        } else if matches!(
            palabra,
            "con" | "with" | "pero" | "but" | "incluye" | "include" | "agrega" | "add"
        ) {
            negado = false;
        }
        let coincide = [
            "animacion",
            "animation",
            "transicion",
            "transition",
            "interactiv",
        ]
        .iter()
        .any(|raiz| palabra.starts_with(raiz))
            || matches!(
                palabra,
                "animado"
                    | "animada"
                    | "animados"
                    | "animadas"
                    | "animated"
                    | "efecto"
                    | "efectos"
                    | "effect"
                    | "effects"
                    | "parallax"
            );
        if coincide && !negado {
            return true;
        }
    }
    false
}

fn ajustar_frontend(stack: &mut Vec<CapaStack>, motor_propio: bool) {
    let indice = stack.iter().position(|capa| capa.capa == "frontend");
    let base = indice
        .map(|i| normalizar(&stack[i].tecnologia))
        .unwrap_or_default();
    let palabras: Vec<_> = base.split_whitespace().collect();
    let moderno = palabras.iter().any(|p| {
        matches!(
            *p,
            "react"
                | "svelte"
                | "sveltekit"
                | "vue"
                | "next"
                | "nextjs"
                | "astro"
                | "angular"
                | "nuxt"
                | "solid"
                | "solidjs"
                | "qwik"
                | "preact"
                | "remix"
                | "ember"
                | "lit"
                | "alpine"
                | "flutter"
                | "swiftui"
                | "compose"
        )
    });
    let estatico = palabras.iter().any(|p| {
        matches!(
            *p,
            "html" | "html5" | "css" | "css3" | "vanilla" | "estatico" | "estatica" | "static"
        )
    }) || base.contains("sin framework")
        || matches!(
            base.as_str(),
            "javascript" | "js" | "javascript puro" | "js puro"
        );
    let reemplazar = indice.is_none() || (!moderno && estatico);
    let propio = base.contains("motor propio");
    let libreria = palabras.iter().copied().find_map(|p| match p {
        _ if propio => Some("Motor propio"),
        "motion" => Some("Motion"),
        "gsap" => Some("GSAP"),
        "anime" | "animejs" => Some("Anime.js"),
        "lottie" => Some("Lottie"),
        "popmotion" => Some("Popmotion"),
        "velocity" => Some("Velocity"),
        _ => None,
    });
    let nueva = if reemplazar {
        Some(CapaStack {
            capa: "frontend".into(),
            tecnologia: format!(
                "React + Vite + TypeScript + {}",
                libreria.unwrap_or(if motor_propio { "Motor propio" } else { "Motion" })
            ),
            motivo: MOTIVO_ANIMACION.into(),
        })
    } else {
        None
    };
    match (indice, nueva) {
        (Some(i), Some(capa)) => stack[i] = capa,
        (None, Some(capa)) => stack.insert(0, capa),
        (Some(i), None) if libreria.is_none() => {
            let tecnologia = &mut stack[i].tecnologia;
            let complemento = if motor_propio { " + Motor propio" } else { " + Motion" };
            if let Some((fin, _)) = tecnologia
                .char_indices()
                .nth(MAX_TECNOLOGIA_CHARS - complemento.len())
            {
                tecnologia.truncate(fin);
            }
            *tecnologia = format!("{}{complemento}", tecnologia.trim_end_matches([' ', '+']));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recomendacion_proyecto::{validar_revision_pedido, validar_stack_elegido};
    use serde_json::json;

    fn revisar(pedido: &str, tipo: &str, frontend: Option<&str>) -> RevisionPedido {
        let stack = frontend.map(|tecnologia| {
            vec![json!({
                "capa": "frontend", "tecnologia": tecnologia, "motivo": "Presentación de la página",
            })]
        });
        let json =
            json!({"prompt": "Presenta el catálogo.", "tipo_proyecto": tipo, "stack": stack});
        validar_revision_pedido(&json.to_string(), pedido, false).unwrap()
    }

    #[test]
    fn exige_nombre_en_proyectos_con_marca_incluso_si_el_modelo_lo_omite() {
        for tipo in [
            "landing",
            "sitio_web",
            "tienda",
            "app_movil",
            "app_escritorio",
            "juego",
            "otro",
        ] {
            let revision = revisar("Crea una interfaz para una tienda de ropa", tipo, None);
            assert_eq!(revision.datos_faltantes.len(), 1);
            assert_eq!(revision.datos_faltantes[0].clave, NOMBRE);
            assert!(revision.datos_faltantes[0].obligatorio);
        }
        for tipo in ["api", "automatizacion", "datos"] {
            assert!(revisar("Crea un servicio.", tipo, None)
                .datos_faltantes
                .is_empty());
        }
        assert!(revisar("Ejecuta un script.", "otro", None)
            .datos_faltantes
            .is_empty());
        assert!(
            revisar("Crea un configurador.", "otro", Some("Vue")).datos_faltantes[0].obligatorio
        );
    }

    #[test]
    fn acepta_nombre_existente_y_omite_preguntas_en_cambios_puntuales() {
        assert!(revisar(
            "Crea una landing. Nombre de la marca: Brisa",
            "landing",
            None
        )
        .datos_faltantes
        .is_empty());
        assert!(revisar(
            "Crea una landing para una tienda llamada Brisa",
            "landing",
            None
        )
        .datos_faltantes
        .is_empty());
        let json = json!({
            "prompt": "Cambia el título de la landing.",
            "tipo_proyecto": "landing",
            "datos_faltantes": [
                {"clave": NOMBRE, "pregunta": "¿Cómo se llama?", "obligatorio": false}
            ]
        })
        .to_string();
        assert!(
            validar_revision_pedido(&json, "Cambia el título de la landing.", true)
                .unwrap()
                .datos_faltantes
                .is_empty()
        );
        assert!(
            validar_revision_pedido(&json, "Crea una landing.", false)
                .unwrap()
                .datos_faltantes[0]
                .obligatorio
        );
    }

    #[test]
    fn usa_nombre_del_modelo_solo_si_aparece_en_el_pedido() {
        let json = json!({
            "prompt": "Tienda Brisa.",
            "tipo_proyecto": "tienda",
            "nombre_negocio_en_pedido": "Brisa"
        })
        .to_string();
        assert!(validar_revision_pedido(&json, "Landing para Brisa", false)
            .unwrap()
            .datos_faltantes
            .is_empty());
        assert!(
            validar_revision_pedido(&json, "Landing para una tienda", false)
                .unwrap()
                .datos_faltantes[0]
                .obligatorio
        );
    }

    #[test]
    fn animaciones_reemplazan_html_css_con_react_y_motion() {
        let revision = revisar(
            "Landing con ANIMACIÓN y transiciones",
            "landing",
            Some("HTML/CSS"),
        );
        assert_eq!(
            revision.stack[0].tecnologia,
            "React + Vite + TypeScript + Motion"
        );
        assert_eq!(revision.stack[0].motivo, MOTIVO_ANIMACION);
        assert!(validar_stack_elegido(Some(revision.stack)).is_ok());
    }

    #[test]
    fn animaciones_respetan_frameworks_y_librerias_modernos() {
        assert_eq!(
            revisar(
                "Interactive landing",
                "landing",
                Some("Svelte 5 + TypeScript")
            )
            .stack[0]
                .tecnologia,
            "Svelte 5 + TypeScript + Motion"
        );
        assert_eq!(
            revisar(
                "Scroll animado",
                "landing",
                Some("Astro con islas + CSS + GSAP")
            )
            .stack[0]
                .tecnologia,
            "Astro con islas + CSS + GSAP"
        );
    }

    #[test]
    fn motor_propio_reemplaza_a_motion() {
        assert_eq!(
            revisar(
                "App con animaciones. Usa el motor de movimiento propio, sin bibliotecas",
                "app",
                Some("Tauri 2 + Svelte 5")
            )
            .stack[0]
                .tecnologia,
            "Tauri 2 + Svelte 5 + Motor propio"
        );
        assert_eq!(
            revisar("Interactive landing", "landing", Some("Svelte 5 + Motor propio"))
                .stack[0]
                .tecnologia,
            "Svelte 5 + Motor propio"
        );
    }

    #[test]
    fn pagina_estatica_sin_animaciones_conserva_html_css() {
        let revision = revisar(
            "Página estática sin animaciones ni transiciones",
            "landing",
            Some("HTML/CSS"),
        );
        assert_eq!(revision.stack[0].tecnologia, "HTML/CSS");
        assert_eq!(revision.stack[0].motivo, "Presentación de la página");
    }

    #[test]
    fn especificacion_animada_agrega_frontend_si_falta_el_stack() {
        let rev = validar_revision_pedido(r#"{"prompt":"Agrega parallax."}"#, "Una página", false)
            .unwrap();
        assert_eq!(rev.stack[0].capa, "frontend");
        assert_eq!(
            rev.stack[0].tecnologia,
            "React + Vite + TypeScript + Motion"
        );
    }
}
