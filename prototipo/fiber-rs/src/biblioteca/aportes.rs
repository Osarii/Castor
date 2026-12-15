//! Entrega segura de elementos instalados a agentes (L4): `.quimera/aportes/biblioteca/`
//! y contexto solo para el implementador. Nunca altera el auditor ni permisos/modelos.
use super::instalacion_tipos::PROYECTO_EQUIPO;
use crate::biblioteca::{
    cache::sha256_hex,
    esquema::TipoElemento,
    instalacion::{
        es_tipo_instalable, leer_instalado, validar_proyecto_id, validar_raiz_datos_quimera,
        ElementoInstalado,
    },
    instalacion_disco::{eliminar_arbol_seguro, leer_manifiesto},
    reforzado::preparar_entrega_reforzados,
    reforzado_analisis::compatibilidad_agentes_reforzados,
    reforzado_tipos::CompatibilidadAgenteReforzado,
};
use crate::contratos::{ArchivoAportado, BloqueContexto, Hallazgo, Nivel};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub const VERSION_USO_AGENTES: u32 = 1;
pub const CARPETA_APORTES_BIBLIOTECA: &str = ".quimera/aportes/biblioteca/";
pub const MAX_BLOQUE_CONTEXTO: usize = 4 * 1024;
pub const MAX_CONTEXTO_BIBLIOTECA: usize = 8 * 1024;
pub const MAX_BYTES_ENTREGA_L3: usize = 4 * 1024 * 1024;
pub const MAX_ARCHIVOS_ENTREGA_L3: usize = 256;

pub(super) fn validar_limite_entrega(bytes: usize, archivos: usize) -> Result<(), String> {
    if bytes > MAX_BYTES_ENTREGA_L3 || archivos > MAX_ARCHIVOS_ENTREGA_L3 {
        return Err("BIBLIOTECA_LIMITE: la entrega supera 4 MiB o 256 archivos; quita elementos de «Mis instalados» antes de continuar. No se entrega contenido parcial.".into());
    }
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContenidoSaneado {
    pub archivo_completo: String,
    pub cuerpo_instrucciones: String,
    pub campos_ignorados: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResumenElementoActivo {
    pub id: String,
    pub tipo: TipoElemento,
    pub name: String,
    pub commit_sha: String,
    pub sha256_total: String,
    pub rutas_aportes: Vec<String>,
    pub campos_ignorados: Vec<String>,
    pub integro: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AgenteSoportadoUso {
    pub id: String,
    pub nombre: String,
    pub estado: String,
    pub entrega: String,
    pub restricciones: String,
    pub nota_real: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EstadoUsoAgentes {
    pub version: u32,
    pub proyecto_id: String,
    pub carpeta_aportes: String,
    pub activo: bool,
    pub total_activos: usize,
    pub total_archivos_aportados: usize,
    pub bytes_contexto: usize,
    pub limite_contexto: usize,
    pub conteos: BTreeMap<String, usize>,
    pub elementos: Vec<ResumenElementoActivo>,
    pub problemas_integridad: Vec<String>,
    pub agentes_soportados: Vec<AgenteSoportadoUso>,
    pub reglas: Vec<String>,
    pub pendiente_prueba_real: bool,
    pub reforzados_activos: usize,
    pub servidores_mcp_activos: usize,
    #[serde(default)]
    pub skills_locales_activas: usize,
    pub agentes_mcp: Vec<CompatibilidadAgenteReforzado>,
}

#[derive(Debug, Clone, Default)]
pub struct EntregaBiblioteca {
    pub archivos: Vec<ArchivoAportado>,
    pub bloques: Vec<BloqueContexto>,
    pub elementos: Vec<ResumenElementoActivo>,
    pub problemas_integridad: Vec<String>,
    pub reforzados_activos: usize,
    pub servidores_mcp_activos: usize,
}

fn clave_prohibida_canonica(clave_min: &str) -> Option<&'static str> {
    match clave_min {
        "tools" => Some("tools"),
        "model" => Some("model"),
        "allowed-tools" | "allowed_tools" | "allowedtools" => Some("allowed-tools"),
        "disallowed-tools" | "disallowed_tools" | "disallowedtools" => Some("disallowed-tools"),
        "permissionmode" | "permission-mode" | "permission_mode" => Some("permissionMode"),
        "permissions" => Some("permissions"),
        "hooks" | "hook" => Some("hooks"),
        "settings" | "setting" => Some("settings"),
        "mods" | "mod" => Some("mods"),
        "mcpservers" | "mcp-servers" | "mcp_servers" => Some("mcpServers"),
        "sandbox" => Some("sandbox"),
        _ => None,
    }
}

/// Elimina campos prohibidos (`tools`, `model`, permisos, hooks/settings/mcpServers) del frontmatter
/// YAML de archivos del catálogo para que nunca puedan alterar herramientas, permisos ni modelo elegido.
pub fn sanear_frontmatter_restringido(contenido: &str) -> ContenidoSaneado {
    let sin_bom = contenido.strip_prefix('\u{feff}').unwrap_or(contenido);
    let lineas: Vec<&str> = sin_bom.lines().collect();
    let mut campos_ignorados: Vec<String> = Vec::new();

    let inicio_fm = lineas.iter().position(|l| !l.trim().is_empty());
    let cierre = match inicio_fm {
        Some(ini) if lineas[ini].trim() == "---" => lineas
            .iter()
            .enumerate()
            .skip(ini + 1)
            .find_map(|(idx, l)| matches!(l.trim(), "---" | "...").then_some((ini, idx))),
        _ => None,
    };

    let (archivo_crudo, cuerpo_crudo) = if let Some((ini, fin)) = cierre {
        let mut cabecera_limpia: Vec<&str> = Vec::new();
        let mut saltando = false;

        for &linea in &lineas[ini + 1..fin] {
            let trimmed = linea.trim();
            let empieza_indentada = linea.starts_with(' ') || linea.starts_with('\t');
            let es_item_lista = trimmed.starts_with('-');

            if trimmed.is_empty() {
                if !saltando {
                    cabecera_limpia.push(linea);
                }
                continue;
            }
            if empieza_indentada || es_item_lista {
                if !saltando {
                    cabecera_limpia.push(linea);
                }
                continue;
            }
            if trimmed.starts_with('#') {
                if !saltando {
                    cabecera_limpia.push(linea);
                }
                continue;
            }

            if let Some(pos) = linea.find(':') {
                let clave_cruda = linea[..pos].trim().trim_matches(['"', '\'']);
                let clave_min = clave_cruda.to_ascii_lowercase();
                if let Some(canon) = clave_prohibida_canonica(&clave_min) {
                    if !campos_ignorados.iter().any(|c| c == canon) {
                        campos_ignorados.push(canon.to_string());
                    }
                    saltando = true;
                    continue;
                }
                saltando = false;
                cabecera_limpia.push(linea);
            } else if !saltando {
                cabecera_limpia.push(linea);
            }
        }

        let cuerpo = lineas[fin + 1..].join("\n");
        let tiene_claves = cabecera_limpia
            .iter()
            .any(|l| !l.trim().is_empty() && !l.trim().starts_with('#'));
        let archivo = if tiene_claves {
            if cuerpo.is_empty() {
                format!("---\n{}\n---\n", cabecera_limpia.join("\n"))
            } else {
                format!("---\n{}\n---\n{cuerpo}", cabecera_limpia.join("\n"))
            }
        } else {
            cuerpo.trim_start_matches('\n').to_string()
        };
        (archivo, cuerpo)
    } else {
        (sin_bom.to_string(), sin_bom.to_string())
    };

    let archivo_completo = crate::secretos::redactar(&archivo_crudo);
    let cuerpo_instrucciones = crate::secretos::redactar(cuerpo_crudo.trim());

    ContenidoSaneado {
        archivo_completo,
        cuerpo_instrucciones,
        campos_ignorados,
    }
}

fn recortar_utf8(texto: &str, max_bytes: usize) -> String {
    if texto.len() <= max_bytes {
        return texto.to_string();
    }
    const SUFIJO: &str = "…";
    if max_bytes <= SUFIJO.len() {
        return String::new();
    }
    let mut corte = max_bytes - SUFIJO.len();
    while corte > 0 && !texto.is_char_boundary(corte) {
        corte -= 1;
    }
    format!("{}{SUFIJO}", &texto[..corte])
}

fn bloque_acotado(origen: &str, titulo: &str, texto: &str, disponible_total: usize) -> Option<BloqueContexto> {
    let origen_limpio = crate::secretos::redactar(origen);
    let titulo_limpio = crate::secretos::redactar(titulo);
    let texto_limpio = crate::secretos::redactar(texto);
    let limite_bloque = MAX_BLOQUE_CONTEXTO.min(disponible_total);
    let fijo = origen_limpio.len() + titulo_limpio.len();
    if fijo >= limite_bloque {
        return None;
    }
    let cuerpo = recortar_utf8(&texto_limpio, limite_bloque - fijo);
    if cuerpo.trim().is_empty() {
        return None;
    }
    Some(BloqueContexto {
        origen: origen_limpio,
        titulo: titulo_limpio,
        texto: cuerpo,
    })
}

pub(super) fn bloque_acotado_externo(
    origen: &str,
    titulo: &str,
    texto: &str,
    disponible_total: usize,
) -> Option<BloqueContexto> {
    bloque_acotado(origen, titulo, texto, disponible_total)
}

fn segmento_slug(crudo: &str) -> Option<String> {
    let limpio: String = crudo
        .trim()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') {
                c
            } else {
                '-'
            }
        })
        .collect();
    let sin_puntos = limpio.trim_matches(['.', '-']);
    if sin_puntos.is_empty() || sin_puntos.contains("..") {
        return None;
    }
    Some(sin_puntos.chars().take(48).collect())
}

fn slug_elemento(el: &ElementoInstalado) -> String {
    let partes: Vec<String> = el
        .path
        .split('/')
        .filter_map(segmento_slug)
        .take(3)
        .collect();
    if partes.is_empty() {
        sha256_hex(el.id.as_bytes())[..12].to_string()
    } else {
        partes.join("/")
    }
}

fn ruta_aporte_archivo(
    el: &ElementoInstalado,
    ruta_relativa: &str,
    usados: &mut BTreeSet<String>,
) -> Result<String, String> {
    let slug = slug_elemento(el);
    let candidata = format!("biblioteca/{}/{}/{}", el.tipo.clave(), slug, ruta_relativa);
    let valida = crate::scope_audit::ruta_relativa_valida(&candidata)
        && !crate::secretos::contiene(&candidata)
        && !usados.iter().any(|ruta| {
            ruta == &candidata || (ruta.ends_with('/') && candidata.to_lowercase().starts_with(ruta))
        });
    let elegida = if valida {
        candidata
    } else {
        let respaldo = format!(
            "biblioteca/{}/{}/{}",
            el.tipo.clave(),
            &sha256_hex(el.id.as_bytes())[..12],
            ruta_relativa
        );
        if !crate::scope_audit::ruta_relativa_valida(&respaldo)
            || crate::secretos::contiene(&respaldo)
            || usados.iter().any(|ruta| {
                ruta == &respaldo || (ruta.ends_with('/') && respaldo.to_lowercase().starts_with(ruta))
            })
        {
            return Err(format!(
                "BIBLIOTECA_RUTA: no se pudo asignar ruta segura en aportes para '{}'.",
                el.id
            ));
        }
        respaldo
    };
    usados.insert(elegida.clone());
    Ok(elegida)
}

fn orden_tipo(tipo: TipoElemento) -> u8 {
    match tipo {
        TipoElemento::Skills => 0,
        TipoElemento::Commands => 1,
        TipoElemento::Agents => 2,
        _ => 3,
    }
}

fn etiqueta_tipo_es(tipo: TipoElemento) -> &'static str {
    match tipo {
        TipoElemento::Skills => "Skill",
        TipoElemento::Commands => "Comando",
        TipoElemento::Agents => "Agente",
        _ => "Elemento",
    }
}

/// Resuelve la carpeta de datos `biblioteca/` a partir del directorio de datos activo
/// (admite carpeta directa, subcarpeta `biblioteca/` o hermana de `fiber/`).
pub fn resolver_carpeta_biblioteca(datos_dir: &Path) -> Option<PathBuf> {
    let mut candidatos = vec![datos_dir.to_path_buf(), datos_dir.join("biblioteca")];
    if datos_dir.file_name().and_then(|s| s.to_str()) == Some("fiber") {
        if let Some(padre) = datos_dir.parent() {
            candidatos.push(padre.join("biblioteca"));
        }
    }
    for cand in candidatos {
        if !fs::symlink_metadata(cand.join("proyectos"))
            .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
            return Some(cand);
        }
    }
    None
}

/// Limpia aportes previos de `biblioteca/` en una copia reutilizada solo si ya existen
/// como directorios reales (nunca crea carpetas ni sigue enlaces simbólicos).
pub fn limpiar_aportes_previos(copia: &Path) {
    let mut actual = copia.to_path_buf();
    for seg in [".quimera", "aportes", "biblioteca"] {
        actual.push(seg);
        match fs::symlink_metadata(&actual) {
            Ok(meta) if !meta.file_type().is_symlink() && meta.is_dir() => {}
            _ => return,
        }
    }
    let _ = eliminar_arbol_seguro(&actual);
}

pub fn preparar_entrega_proyecto(data: &Path, proyecto_id_crudo: &str) -> Result<EntregaBiblioteca, String> {
    validar_raiz_datos_quimera(data)?;
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let mut elementos_l3 = leer_manifiesto(data, &proyecto_id)?
        .map(|m| m.elementos)
        .unwrap_or_default();
    let equipo = leer_manifiesto(data, PROYECTO_EQUIPO)?.map(|m| m.elementos).unwrap_or_default();
    let ids_equipo: BTreeSet<String> = equipo.iter().map(|e| e.id.clone()).collect();
    elementos_l3.retain(|e| !ids_equipo.contains(&e.id));
    elementos_l3.extend(equipo);
    // Una skill instalada solo llega al agente si el proyecto la marcó o está en «usar siempre».
    let marcadas = super::skills_marcadas::en_uso(data, &proyecto_id)?;
    elementos_l3.retain(|e| e.tipo != TipoElemento::Skills || marcadas.contains(&e.id));

    let mut bytes_declarados = 0usize;
    let mut archivos_declarados = 0usize;
    for el in elementos_l3.iter().filter(|el| es_tipo_instalable(el.tipo)) {
        archivos_declarados = archivos_declarados.saturating_add(el.archivos.len());
        for archivo in &el.archivos {
            bytes_declarados = bytes_declarados.saturating_add(archivo.bytes);
        }
    }
    validar_limite_entrega(bytes_declarados, archivos_declarados)?;

    elementos_l3.sort_by(|a, b| {
        orden_tipo(a.tipo)
            .cmp(&orden_tipo(b.tipo))
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            .then_with(|| a.id.cmp(&b.id))
    });

    let local = super::skills_locales_disco::entrega(data, &proyecto_id)?;
    validar_limite_entrega(
        bytes_declarados.saturating_add(local.archivos.iter().map(|a| a.contenido.len()).sum()),
        archivos_declarados.saturating_add(local.archivos.len()),
    )?;
    let mut archivos = Vec::new();
    let mut elementos = Vec::new();
    let mut problemas_integridad = Vec::new();
    let mut usados: BTreeSet<String> = local.elementos.iter().filter(|e| e.integro)
        .map(|e| format!("biblioteca/skills/{}/", e.name.to_ascii_lowercase())).collect();
    let mut instrucciones_agentes: Vec<(String, String, Vec<String>, String)> = Vec::new();
    let mut bytes_leidos = 0usize;

    for el in &elementos_l3 {
        if !es_tipo_instalable(el.tipo) {
            continue;
        }
        let dueno = if ids_equipo.contains(&el.id) { PROYECTO_EQUIPO } else { proyecto_id.as_str() };
        let detalle = match leer_instalado(data, dueno, &el.id) {
            Ok(d) => d,
            Err(err) => {
                problemas_integridad.push(format!("{}: {err}", el.name));
                elementos.push(ResumenElementoActivo {
                    id: el.id.clone(),
                    tipo: el.tipo,
                    name: el.name.clone(),
                    commit_sha: el.commit_sha.clone(),
                    sha256_total: el.sha256_total.clone(),
                    rutas_aportes: Vec::new(),
                    campos_ignorados: Vec::new(),
                    integro: false,
                });
                continue;
            }
        };

        for archivo in &detalle.archivos {
            bytes_leidos = bytes_leidos.saturating_add(archivo.contenido.len());
        }
        validar_limite_entrega(bytes_leidos, archivos.len().saturating_add(detalle.archivos.len()))?;

        let alterados: Vec<&str> = detalle
            .archivos
            .iter()
            .filter(|a| !a.integro)
            .map(|a| a.ruta_relativa.as_str())
            .collect();
        if detalle.archivos.is_empty() || !alterados.is_empty() {
            problemas_integridad.push(format!(
                "{}: verificación SHA-256 fallida en {}; no se entrega al agente.",
                el.name,
                if alterados.is_empty() {
                    "archivos vacíos".into()
                } else {
                    alterados.join(", ")
                }
            ));
            elementos.push(ResumenElementoActivo {
                id: el.id.clone(),
                tipo: el.tipo,
                name: el.name.clone(),
                commit_sha: el.commit_sha.clone(),
                sha256_total: el.sha256_total.clone(),
                rutas_aportes: Vec::new(),
                campos_ignorados: Vec::new(),
                integro: false,
            });
            continue;
        }

        let mut rutas_aportes = Vec::with_capacity(detalle.archivos.len());
        let mut campos_ignorados = Vec::new();
        let mut cuerpo_agente_principal: Option<(String, String)> = None;

        for arch in &detalle.archivos {
            let ruta_rel = ruta_aporte_archivo(el, &arch.ruta_relativa, &mut usados)?;
            let saneado = sanear_frontmatter_restringido(&arch.contenido);
            for campo in saneado.campos_ignorados {
                if !campos_ignorados.contains(&campo) {
                    campos_ignorados.push(campo);
                }
            }
            let ruta_visible = format!(".quimera/aportes/{ruta_rel}");
            if el.tipo == TipoElemento::Agents
                && cuerpo_agente_principal.is_none()
                && !saneado.cuerpo_instrucciones.is_empty()
            {
                cuerpo_agente_principal = Some((ruta_visible.clone(), saneado.cuerpo_instrucciones));
            }
            rutas_aportes.push(ruta_visible);
            archivos.push(ArchivoAportado {
                ruta: ruta_rel,
                contenido: saneado.archivo_completo,
            });
        }

        if let Some((ruta_principal, cuerpo)) = cuerpo_agente_principal {
            instrucciones_agentes.push((
                el.name.clone(),
                ruta_principal,
                campos_ignorados.clone(),
                cuerpo,
            ));
        }

        elementos.push(ResumenElementoActivo {
            id: el.id.clone(),
            tipo: el.tipo,
            name: el.name.clone(),
            commit_sha: el.commit_sha.clone(),
            sha256_total: el.sha256_total.clone(),
            rutas_aportes,
            campos_ignorados,
            integro: true,
        });
    }

    let activos: Vec<&ResumenElementoActivo> = elementos.iter().filter(|e| e.integro).collect();
    let mut bloques = Vec::new();
    let mut usados_bytes = 0usize;

    if let Some(bloque) = local.bloque {
        usados_bytes += bloque.origen.len() + bloque.titulo.len() + bloque.texto.len();
        bloques.push(bloque);
    }

    if !activos.is_empty() {
        let mut resumen_texto = String::from(
            "Elementos instalados y aprobados para este proyecto (solo referencia para el implementador; nunca cambian permisos ni el modelo elegido). Consulta los archivos completos en .quimera/aportes/biblioteca/:\n",
        );
        for el in &activos {
            let mut linea = format!(
                "- [{}] {} (commit {}): {}",
                etiqueta_tipo_es(el.tipo),
                el.name,
                &el.commit_sha[..7.min(el.commit_sha.len())],
                el.rutas_aportes.join(", ")
            );
            if !el.campos_ignorados.is_empty() {
                linea.push_str(&format!(
                    " [campos ignorados: {}]",
                    el.campos_ignorados.join(", ")
                ));
            }
            linea.push('\n');
            resumen_texto.push_str(&linea);
        }

        if let Some(bloque) = bloque_acotado(
            "biblioteca.instalados",
            "Biblioteca instalada del proyecto",
            resumen_texto.trim_end(),
            MAX_CONTEXTO_BIBLIOTECA.saturating_sub(usados_bytes),
        ) {
            usados_bytes += bloque.origen.len() + bloque.titulo.len() + bloque.texto.len();
            bloques.push(bloque);
        }

        if !instrucciones_agentes.is_empty() {
            let mut texto_agentes = String::from(
                "Guías de agentes del catálogo (solo para el implementador, nunca para el auditor; campos tools y model ignorados):\n",
            );
            let cuota_por_agente = (3_200usize / instrucciones_agentes.len()).max(320);
            for (nombre, ruta, ignorados, cuerpo) in &instrucciones_agentes {
                texto_agentes.push_str(&format!("\n### {nombre} ({ruta})"));
                if !ignorados.is_empty() {
                    texto_agentes.push_str(&format!(" · ignorado: {}", ignorados.join(", ")));
                }
                texto_agentes.push('\n');
                texto_agentes.push_str(&recortar_utf8(cuerpo, cuota_por_agente));
                texto_agentes.push('\n');
            }
            if let Some(bloque) = bloque_acotado(
                "biblioteca.agentes",
                "Instrucciones de agentes del catálogo (solo implementador)",
                texto_agentes.trim_end(),
                MAX_CONTEXTO_BIBLIOTECA.saturating_sub(usados_bytes),
            ) {
                usados_bytes += bloque.origen.len() + bloque.titulo.len() + bloque.texto.len();
                bloques.push(bloque);
            }
        }
    }

    archivos.extend(local.archivos);
    elementos.extend(local.elementos);
    problemas_integridad.extend(local.problemas);

    let entrega_ref = preparar_entrega_reforzados(data, &proyecto_id, usados_bytes)?;
    archivos.extend(entrega_ref.archivos);
    bloques.extend(entrega_ref.bloques);
    problemas_integridad.extend(entrega_ref.problemas_integridad);

    Ok(EntregaBiblioteca {
        archivos,
        bloques,
        elementos,
        problemas_integridad,
        reforzados_activos: entrega_ref.elementos_activos,
        servidores_mcp_activos: entrega_ref.servidores_mcp_activos,
    })
}

pub fn comprobar_integridad_proyecto(data: &Path, proyecto_id_crudo: &str) -> Vec<Hallazgo> {
    match preparar_entrega_proyecto(data, proyecto_id_crudo) {
        Ok(entrega) => entrega
            .problemas_integridad
            .into_iter()
            .map(|mensaje| Hallazgo {
                origen: "biblioteca.integridad".into(),
                nivel: Nivel::Revisar,
                mensaje: crate::secretos::redactar(&mensaje),
                archivo: None,
                linea: None,
            })
            .collect(),
        Err(err) => vec![Hallazgo {
            origen: "biblioteca.integridad".into(),
            nivel: Nivel::Revisar,
            mensaje: crate::secretos::redactar(&err),
            archivo: None,
            linea: None,
        }],
    }
}

pub fn agentes_soportados() -> Vec<AgenteSoportadoUso> {
    vec![
        AgenteSoportadoUso {
            id: "claude".into(),
            nombre: "Claude".into(),
            estado: "simulado_verificado".into(),
            entrega: "Copia archivos en .quimera/aportes/biblioteca/ y adjunta contexto solo al implementador.".into(),
            restricciones: "Nunca se envía al auditor; conserva --disallowedTools Bash y el modelo elegido.".into(),
            nota_real: "Verificado con ejecutor simulado; falta prueba con agente real.".into(),
        },
        AgenteSoportadoUso {
            id: "codex".into(),
            nombre: "Codex".into(),
            estado: "simulado_verificado".into(),
            entrega: "Copia archivos en .quimera/aportes/biblioteca/ y adjunta contexto solo al implementador.".into(),
            restricciones: "Mantiene --ignore-user-config y nunca toca ~/.codex; ignora tools y model del catálogo.".into(),
            nota_real: "Verificado con ejecutor simulado; falta prueba con agente real.".into(),
        },
        AgenteSoportadoUso {
            id: "antigravity".into(),
            nombre: "Gravity".into(),
            estado: "simulado_verificado".into(),
            entrega: "Copia archivos en .quimera/aportes/biblioteca/ y adjunta contexto solo al implementador.".into(),
            restricciones: "Conserva --sandbox, --settings y el modelo elegido; nunca toca ~/.gemini.".into(),
            nota_real: "Verificado con ejecutor simulado; falta prueba con agente real.".into(),
        },
    ]
}

pub fn estado_uso_agentes(data: &Path, proyecto_id_crudo: &str) -> Result<EstadoUsoAgentes, String> {
    let proyecto_id = validar_proyecto_id(proyecto_id_crudo)?;
    let entrega = preparar_entrega_proyecto(data, &proyecto_id)?;
    let mut conteos = BTreeMap::new();
    for t in [TipoElemento::Skills, TipoElemento::Agents, TipoElemento::Commands] {
        conteos.insert(t.clave().to_string(), 0usize);
    }
    let mut total_activos = 0usize;
    for el in &entrega.elementos {
        if el.integro {
            total_activos += 1;
            *conteos.entry(el.tipo.clave().to_string()).or_insert(0) += 1;
        }
    }
    let skills_locales_activas = entrega.elementos.iter().filter(|e| e.integro && e.id.starts_with("local:")).count();
    let mut agentes = agentes_soportados();
    if skills_locales_activas > 0 {
        for agente in &mut agentes {
            agente.entrega.push_str(&format!(" Incluye {skills_locales_activas} skills locales activadas."));
        }
    }
    let bytes_contexto: usize = entrega
        .bloques
        .iter()
        .map(|b| b.origen.len() + b.titulo.len() + b.texto.len())
        .sum();

    Ok(EstadoUsoAgentes {
        version: VERSION_USO_AGENTES,
        proyecto_id,
        carpeta_aportes: CARPETA_APORTES_BIBLIOTECA.into(),
        activo: total_activos > 0 || entrega.reforzados_activos > 0,
        total_activos,
        total_archivos_aportados: entrega.archivos.len(),
        bytes_contexto,
        limite_contexto: MAX_CONTEXTO_BIBLIOTECA,
        conteos,
        elementos: entrega.elementos,
        problemas_integridad: entrega.problemas_integridad,
        agentes_soportados: agentes,
        skills_locales_activas,
        reglas: vec![
            "Se copia a .quimera/aportes/biblioteca/ al iniciar cada tarea del implementador y nunca se sube a Git.".into(),
            "Nunca se escribe en ~/.claude, ~/.codex, ~/.agents ni ~/.gemini.".into(),
            "Un agente del catálogo solo agrega instrucciones al implementador, nunca al auditor.".into(),
            "Los campos tools y model del catálogo se ignoran: no dan permisos ni cambian el modelo elegido.".into(),
            "MCPs y plugins quedan apagados por defecto, exigen doble confirmación, nunca activan hooks/ajustes/mods y los servidores MCP solo se entregan a Claude aislado (nunca a Codex ni Gravity).".into(),
        ],
        pendiente_prueba_real: true,
        reforzados_activos: entrega.reforzados_activos,
        servidores_mcp_activos: entrega.servidores_mcp_activos,
        agentes_mcp: compatibilidad_agentes_reforzados(true, true),
    })
}

pub fn comando_estado_agentes(data: &Path, datos: Value) -> Result<Value, String> {
    let proyecto_id = datos
        .get("proyectoId")
        .and_then(Value::as_str)
        .ok_or("BIBLIOTECA_PROYECTO: falta el identificador del proyecto.")?;
    let estado = estado_uso_agentes(data, proyecto_id)?;
    serde_json::to_value(estado)
        .map_err(|_| "BIBLIOTECA_DATOS: no se pudo serializar el estado de uso en agentes.".into())
}
