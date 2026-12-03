use super::{
    aportes::{estado_uso_agentes, preparar_entrega_proyecto, MAX_CONTEXTO_BIBLIOTECA},
    comando,
    instalacion::MAX_BYTES_ARCHIVO,
    skills_locales::escanear,
    skills_locales_disco::ruta_seleccion,
};
use crate::contratos::{
    modulos,
    motor::{con_contexto, ContextoModulo},
    Tarea,
};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

struct Temporal(PathBuf);
impl Temporal {
    fn nuevo() -> Self {
        let ruta = std::env::temp_dir().join(format!("skills-locales-{}", uuid::Uuid::new_v4()));
        fs::create_dir(&ruta).unwrap();
        Self(ruta)
    }
}
impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn escribir(carpeta: &Path, contenido: impl AsRef<[u8]>) {
    fs::create_dir_all(carpeta).unwrap();
    fs::write(carpeta.join("SKILL.md"), contenido).unwrap();
}

#[cfg(unix)]
#[test]
fn escanea_raices_en_solo_lectura_y_reporta_entradas_problematicas() {
    use std::os::unix::fs::symlink;
    let t = Temporal::nuevo();
    let home = t.0.join("home");
    let repo = t.0.join("repo");
    let claude = home.join(".claude/skills");
    let codex = home.join(".codex/skills");
    let agentes = home.join(".agents/skills");
    let gemini = home.join(".gemini/skills");
    let texto = "---\nname: ejemplo\ndescription: >-\n  Una guía\n  de ejemplo.\n---\nCuerpo";
    escribir(&claude.join("ejemplo"), texto);
    escribir(&codex.join("ejemplo"), texto);
    escribir(
        &repo.join(".agents/skills/otro"),
        "---\nname: otro\ndescription: Proyecto\n---\nCuerpo",
    );
    escribir(&gemini.join("gemini"), "---\nname: gemini\n---\nCuerpo");
    escribir(&claude.join("sin-cabecera"), "# Trabajo");
    escribir(&claude.join("enorme"), vec![b'a'; MAX_BYTES_ARCHIVO + 1]);
    escribir(&claude.join("ilegible"), [0xff, 0xfe]);
    escribir(&t.0.join("externa"), "---\nname: externa\n---\nNo leer");
    fs::create_dir_all(&agentes).unwrap();
    symlink(claude.join("ejemplo"), agentes.join("alias")).unwrap();
    symlink(t.0.join("externa"), agentes.join("escape")).unwrap();
    symlink(t.0.join("ausente"), agentes.join("roto")).unwrap();
    symlink(t.0.join("externa/SKILL.md"), codex.join("ejemplo/fuga.md")).unwrap();
    let antes = fs::read(claude.join("ejemplo/SKILL.md")).unwrap();

    let resultado = escanear(Some(&home), Some(&repo));
    assert_eq!(resultado.skills.len(), 3);
    let ejemplo = &resultado.skills["ejemplo"];
    assert_eq!(ejemplo.description, "Una guía de ejemplo.");
    assert_eq!(ejemplo.bytes_totales, texto.len());
    assert_eq!(ejemplo.sha256_total.len(), 64);
    assert!(!ejemplo.conflicto);
    assert_eq!(ejemplo.origenes.len(), 2);
    for etiqueta in [
        "escape",
        "roto",
        "sin-cabecera",
        "enorme",
        "ilegible",
        "fuga",
    ] {
        // El error del archivo adjunto identifica su skill y la causa del rechazo.
        let etiqueta = if etiqueta == "fuga" {
            "fuera de las raíces"
        } else {
            etiqueta
        };
        assert!(
            resultado.problemas.iter().any(|p| p.contains(etiqueta)),
            "{:?}",
            resultado.problemas
        );
    }

    fs::remove_file(codex.join("ejemplo/fuga.md")).unwrap();
    escribir(&codex.join("ejemplo"), format!("{texto}\nOtra versión"));
    let conflicto = escanear(Some(&home), Some(&repo));
    assert_eq!(conflicto.skills.len(), 3);
    assert!(conflicto.skills["ejemplo"].conflicto);
    assert_eq!(conflicto.skills["ejemplo"].origenes.len(), 3);
    assert_eq!(fs::read(claude.join("ejemplo/SKILL.md")).unwrap(), antes);
    assert_eq!(fs::read_dir(agentes).unwrap().count(), 3);
    assert_eq!(fs::read_dir(claude.join("ejemplo")).unwrap().count(), 1);
}

#[test]
fn opt_in_por_proyecto_congela_archivos_verificados_y_cambia_la_consigna() {
    let t = Temporal::nuevo();
    let repo = t.0.join("repo");
    let data = t.0.join("biblioteca");
    let copia = t.0.join("copia");
    fs::create_dir(&copia).unwrap();
    let fuente = repo.join(".agents/skills/proyecto");
    let original = "---\nname: local-pruebas\ndescription: Ejecuta pruebas locales\nmodel: prohibido\nallowed-tools: [Bash]\n---\nLee referencias/guia.md.";
    escribir(&fuente, original);
    fs::create_dir(fuente.join("referencias")).unwrap();
    fs::write(fuente.join("referencias/guia.md"), "Guía original.").unwrap();
    let t = Tarea {
        repo: repo.clone(),
        copia: copia.clone(),
        base_commit: String::new(),
        tarea_id: "prueba-local".into(),
        objetivo: "Probar".into(),
        archivos: vec![],
    };
    let contexto = ContextoModulo {
        proyecto_id: Some("p".into()),
        datos_dir: Some(data.clone()),
    };
    let preparar = || con_contexto(Some(contexto.clone()), || modulos().preparar(&t));
    let (antes, hallazgos) = preparar();
    assert!(hallazgos.is_empty());
    let args = || json!({"repo": repo, "proyectoId": "p"});
    let escaneo = comando(&data, "detectar_skills_locales", args()).unwrap();
    let skill = escaneo["skills"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["name"] == "local-pruebas")
        .unwrap();
    assert_eq!(escaneo["activas"], json!([]));
    assert_eq!(preparar().0, antes);
    assert!(!data.exists(), "detectar no escribe en ningún sitio");

    let cambiar = |hash: Value| {
        let mut datos = args();
        datos["cambios"] = json!([{"name": "local-pruebas", "sha256Total": hash}]);
        comando(&data, "seleccionar_skills_locales", datos)
    };
    assert!(cambiar(json!("hash-obsoleto")).is_err());
    cambiar(skill["sha256Total"].clone()).unwrap();
    assert_eq!(
        fs::read_to_string(fuente.join("SKILL.md")).unwrap(),
        original
    );
    assert_eq!(fs::read_dir(&fuente).unwrap().count(), 2);
    fs::write(fuente.join("referencias/guia.md"), "Guía cambiada.").unwrap();

    let (prompt, problemas) = preparar();
    assert!(problemas.is_empty(), "{problemas:?}");
    assert!(prompt.contains("Antes de empezar, lee el archivo"));
    assert!(prompt.contains("local-pruebas: Ejecuta pruebas locales"));
    assert!(prompt.contains(".quimera/aportes/biblioteca/skills/local-pruebas/SKILL.md"));
    let destino = copia.join(".quimera/aportes/biblioteca/skills/local-pruebas");
    let exportado = fs::read_to_string(destino.join("SKILL.md")).unwrap();
    assert!(exportado.contains("Lee referencias/guia.md."));
    assert!(!exportado.contains("allowed-tools") && !exportado.contains("prohibido"));
    assert_eq!(
        fs::read_to_string(destino.join("referencias/guia.md")).unwrap(),
        "Guía original."
    );
    let estado = estado_uso_agentes(&data, "p").unwrap();
    assert_eq!(estado.skills_locales_activas, 1);
    assert_eq!(estado.total_archivos_aportados, 2);
    assert!(estado.bytes_contexto <= MAX_CONTEXTO_BIBLIOTECA);
    assert!(estado
        .agentes_soportados
        .iter()
        .all(|a| a.entrega.contains("skills locales activadas")));
    assert!(preparar_entrega_proyecto(&data, "otro")
        .unwrap()
        .archivos
        .is_empty());

    let ruta = ruta_seleccion(&data, "p");
    let mut disco: Value = serde_json::from_slice(&fs::read(&ruta).unwrap()).unwrap();
    disco["contenido"]["local:local-pruebas"]["SKILL.md"] = json!("copia alterada");
    fs::write(&ruta, serde_json::to_vec(&disco).unwrap()).unwrap();
    let alterada = preparar_entrega_proyecto(&data, "p").unwrap();
    assert!(alterada.archivos.is_empty());
    assert!(!alterada.problemas_integridad.is_empty());

    cambiar(Value::Null).unwrap();
    let (despues, problemas) = preparar();
    assert_eq!(despues, antes);
    assert!(problemas.is_empty());
    assert!(!destino.exists());
}
