//! Contrato de preparación; el comando de arranque se obtiene de package.json.
use super::{buscar_programa, leer, ruta_segura, Path, PREFIJO_SISTEMA};
pub const EJEMPLO_ARRANQUE: &str = r#"{"requisitos_sistema":[{"programa":"psql","servicio":"PostgreSQL","comando":"brew install postgresql@17"}],"endpoints":["/api/salud"]}"#;
pub const CONTRATO_ARRANQUE: &str = concat!(
    "Solo se admiten requisitos_sistema (lista de {programa, servicio, comando}) y endpoints (lista de rutas locales de salud). ",
    "El comando de arranque va en package.json, como script quimera:dev o dev. Ejemplo válido: ",
    r#"{"requisitos_sistema":[{"programa":"psql","servicio":"PostgreSQL","comando":"brew install postgresql@17"}],"endpoints":["/api/salud"]}"#
);
pub const AVISO_COMANDO_RAIZ: &str = "Se ignoró el campo comando en la raíz de quimera.arranque.json; el arranque se toma del script quimera:dev/dev de package.json. Este aviso no bloquea la fase ni requiere reparación.";

pub fn comprobar_requisitos(repo: &Path) -> Result<Vec<String>, String> {
    let ruta = ruta_segura(repo, "quimera.arranque.json")?;
    if !ruta.exists() {
        return Ok(vec![]);
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Config {
        #[serde(default)]
        requisitos_sistema: Vec<Requisito>,
        #[serde(default)]
        endpoints: Vec<String>,
    }
    #[derive(serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Requisito {
        programa: String,
        servicio: String,
        comando: String,
    }
    let texto = leer(&ruta, 16 * 1024).ok_or("No se pudo leer quimera.arranque.json.")?;
    let invalido = |e| format!("quimera.arranque.json es inválido: {e}. {CONTRATO_ARRANQUE}");
    let mut valor: serde_json::Value = serde_json::from_str(&texto).map_err(invalido)?;
    if !valor.is_object() { return Err(format!("quimera.arranque.json debe ser un objeto JSON. {CONTRATO_ARRANQUE}")); }
    let mut avisos = vec![];
    if let Some(raiz) = valor.as_object_mut() {
        let desconocidos: Vec<_> = raiz.keys().filter(|k| !["requisitos_sistema", "endpoints", "comando"].contains(&k.as_str())).cloned().collect();
        if !desconocidos.is_empty() {
            return Err(format!("quimera.arranque.json: campos desconocidos en la raíz: {}. Elimina esos campos. {CONTRATO_ARRANQUE}", desconocidos.join(", ")));
        }
        if raiz.remove("comando").is_some() { avisos.push(AVISO_COMANDO_RAIZ.to_owned()); }
    }
    let config: Config = serde_json::from_value(valor).map_err(|e| format!("quimera.arranque.json es inválido: {e}. {CONTRATO_ARRANQUE}"))?;
    if config
        .endpoints
        .iter()
        .any(|ruta| !crate::planificacion_fases::ruta_local(ruta))
    {
        return Err(
            "Los endpoints de quimera.arranque.json deben ser rutas locales de lectura.".into(),
        );
    }
    for r in config.requisitos_sistema {
        if r.programa.is_empty()
            || !r
                .programa
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
            || r.servicio.trim().is_empty()
            || r.comando.trim().is_empty()
        {
            return Err(
                "Cada requisito del sistema debe declarar programa, servicio y comando exacto."
                    .into(),
            );
        }
        if buscar_programa(&r.programa).is_none() {
            return Err(format!(
                "{PREFIJO_SISTEMA} Falta {} ({}). Ejecuta este comando en tu terminal.\n{}\nDespués, vuelve a verificar.",
                r.servicio, r.programa, r.comando
            ));
        }
    }
    Ok(avisos)
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    fn comprobar(texto: &str) -> Result<Vec<String>, String> {
        let dir = std::env::temp_dir().join(format!("contrato-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&dir).unwrap();
        fs::write(dir.join("quimera.arranque.json"), texto).unwrap();
        let resultado = comprobar_requisitos(&dir);
        fs::remove_dir_all(dir).unwrap();
        resultado
    }
    #[test] fn comando_raiz_se_ignora_sin_ejecutarlo_y_avisa() {
        assert_eq!(comprobar(r#"{"comando":{"no":"ejecutar"},"requisitos_sistema":[],"endpoints":["/api/salud"]}"#).unwrap(), [AVISO_COMANDO_RAIZ]);
    }
    #[test] fn campo_inventado_indica_nombre_y_contrato_completo() {
        let error = comprobar(r#"{"comando":"bun dev","inventado":true}"#).unwrap_err();
        assert!(error.contains("campos desconocidos en la raíz: inventado"));
        assert!(error.contains(CONTRATO_ARRANQUE));
        assert!(error.contains(EJEMPLO_ARRANQUE));
    }
    #[test] fn comando_raiz_no_oculta_otros_errores() {
        for texto in [r#"{"comando":"x","endpoints":["https://externo.invalid/"]}"#, r#"{"comando":"x","requisitos_sistema":[{"programa":"psql"}]}"#, r#"{"comando":"x","endpoints":3}"#, "[]", "null"] {
            assert!(comprobar(texto).is_err(), "{texto}");
        }
    }
    #[test] fn guia_y_diagnostico_comparten_un_ejemplo_json_valido() {
        assert!(crate::guia_web::ENTREGA_LOCAL.contains(EJEMPLO_ARRANQUE));
        let mut ejemplo: serde_json::Value = serde_json::from_str(EJEMPLO_ARRANQUE).unwrap();
        ejemplo["requisitos_sistema"][0]["programa"] = if cfg!(windows) { "cmd.exe" } else { "sh" }.into();
        assert!(comprobar(&ejemplo.to_string()).unwrap().is_empty());
    }
}
