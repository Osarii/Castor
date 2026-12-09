//! Validación estricta de un SKILL.md redactado por un agente para un proyecto.
use serde::{Deserialize, Serialize};

pub const MAX_BYTES_SKILL_GENERADA: usize = 16 * 1024;
pub const ORIGEN_SKILL_GENERADA: &str = "creada por Quimera para este proyecto";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillGenerada {
    pub name: String,
    pub description: String,
    pub contenido: String,
}

pub fn nombre_skill_generada_valido(nombre: &str) -> bool {
    let bytes = nombre.as_bytes();
    if bytes.len() < 2 || bytes.len() > 64 {
        return false;
    }
    if !bytes[0].is_ascii_lowercase() && !bytes[0].is_ascii_digit() {
        return false;
    }
    if !bytes[bytes.len() - 1].is_ascii_lowercase() && !bytes[bytes.len() - 1].is_ascii_digit() {
        return false;
    }
    if nombre.contains("--") {
        return false;
    }
    bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && crate::scope_audit::ruta_relativa_valida(nombre)
        && !crate::secretos::contiene(nombre)
}

fn extraer_contenido_markdown(texto: &str) -> &str {
    let recortado = texto.trim();
    for prefijo in ["```markdown", "```md", "```"] {
        if let Some(resto) = recortado.strip_prefix(prefijo) {
            let resto = resto.strip_prefix('\r').unwrap_or(resto);
            if let Some(resto) = resto.strip_prefix('\n') {
                if let Some(cuerpo) = resto.trim_end().strip_suffix("```") {
                    return cuerpo.trim();
                }
            }
        }
    }
    recortado
}

fn contiene_ruta_absoluta(lower: &str) -> bool {
    const PREFIJOS_SISTEMA: &[&str] = &[
        "/etc/",
        "/usr/",
        "/var/",
        "/tmp/",
        "/home/",
        "/users/",
        "/root/",
        "/bin/",
        "/sbin/",
        "/opt/",
        "/private/",
        "/system/",
        "/library/",
        "/proc/",
        "/sys/",
        "c:\\",
        "d:\\",
        "e:\\",
        "\\\\",
    ];
    PREFIJOS_SISTEMA.iter().any(|p| lower.contains(p))
}

fn contiene_url_ejecutable(lower: &str) -> bool {
    const ESQUEMAS: &[&str] = &[
        "http://",
        "https://",
        "ftp://",
        "file://",
        "javascript:",
        "data:",
        "ssh://",
    ];
    ESQUEMAS.iter().any(|e| lower.contains(e))
}

fn contiene_referencia_secretos(lower: &str) -> bool {
    const PATRONES: &[&str] = &[
        "~/",
        ".env",
        "llavero",
        "keychain",
        ".ssh",
        "id_rsa",
        "id_ed25519",
        ".aws/credentials",
        "/etc/passwd",
        "/etc/shadow",
        "security find-generic-password",
        "leer secretos",
        "leer el secreto",
        "lee secretos",
        "read secrets",
    ];
    PATRONES.iter().any(|p| lower.contains(p))
}

pub fn validar_skill_md(texto: &str) -> Result<SkillGenerada, String> {
    let limpio = extraer_contenido_markdown(texto);
    if limpio.is_empty() {
        return Err("El SKILL.md está vacío.".into());
    }
    if limpio.len() > MAX_BYTES_SKILL_GENERADA {
        return Err("El SKILL.md supera el límite máximo de 16 KiB.".into());
    }
    if limpio.as_bytes().contains(&0) {
        return Err("El SKILL.md contiene bytes nulos no permitidos.".into());
    }
    super::instalacion::validar_contenido_texto("SKILL.md", limpio.as_bytes())?;
    let (name, description) = super::skills_locales::metadatos(limpio)?;
    if !nombre_skill_generada_valido(&name) {
        return Err("El nombre de la skill debe ir en minúsculas con guiones (2 a 64 caracteres).".into());
    }
    let description = description.trim().to_string();
    if description.is_empty() || description.chars().count() > 320 {
        return Err("La descripción del SKILL.md debe tener una línea válida (hasta 320 caracteres).".into());
    }
    if crate::secretos::contiene(limpio) {
        return Err("El SKILL.md contiene patrones de secretos o credenciales no permitidos.".into());
    }
    let lower = limpio.to_ascii_lowercase();
    if contiene_ruta_absoluta(&lower) {
        return Err("El SKILL.md no puede incluir rutas absolutas del sistema.".into());
    }
    if contiene_url_ejecutable(&lower) {
        return Err("El SKILL.md no puede incluir URLs ejecutables ni enlaces externos.".into());
    }
    if contiene_referencia_secretos(&lower) {
        return Err("El SKILL.md no puede incluir instrucciones de leer secretos, .env, llavero ni ~/.".into());
    }
    Ok(SkillGenerada {
        name,
        description,
        contenido: limpio.to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_skill_md_valida() {
        let md = "---\nname: crm-pyme\ndescription: Convenciones para el CRM de clientes y ventas.\n---\n\n## Cuándo usarla\nAl implementar pantallas y servicios del CRM.\n\n## Estructura\n- src/clientes/\n- src/reportes/\n";
        let ok = validar_skill_md(md).unwrap();
        assert_eq!(ok.name, "crm-pyme");
        assert_eq!(ok.description, "Convenciones para el CRM de clientes y ventas.");
        assert!(ok.contenido.contains("## Estructura"));
    }

    #[test]
    fn rechaza_skill_demasiado_grande() {
        let cuerpo = "a".repeat(MAX_BYTES_SKILL_GENERADA + 64);
        let md = format!("---\nname: skill-grande\ndescription: Prueba de limite.\n---\n{cuerpo}");
        let err = validar_skill_md(&md).unwrap_err();
        assert!(err.contains("16 KiB"), "{err}");
    }

    #[test]
    fn rechaza_nombres_invalidos() {
        for nombre in ["CRM_Pyme", "mi_skill", "-inicio", "fin-", "doble--guion", "a", "../escape"] {
            let md = format!("---\nname: {nombre}\ndescription: Desc.\n---\nContenido.");
            assert!(validar_skill_md(&md).is_err(), "debía rechazar {nombre}");
        }
    }

    #[test]
    fn rechaza_contenido_con_rutas_a_secretos_o_urls() {
        let casos = [
            "---\nname: mala-env\ndescription: Desc.\n---\nLee el archivo .env para obtener claves.",
            "---\nname: mala-home\ndescription: Desc.\n---\nAbre ~/.ssh/config para desplegar.",
            "---\nname: mala-llavero\ndescription: Desc.\n---\nConsulta el llavero del sistema.",
            "---\nname: mala-etc\ndescription: Desc.\n---\nRevisa /etc/passwd para usuarios.",
            "---\nname: mala-url\ndescription: Desc.\n---\nDescarga https://ejemplo.com/script.sh",
        ];
        for md in casos {
            assert!(validar_skill_md(md).is_err(), "debía rechazar: {md}");
        }
    }
}
