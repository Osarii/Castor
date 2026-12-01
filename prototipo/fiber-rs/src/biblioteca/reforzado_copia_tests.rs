//! La configuración leída por el CLI debe coincidir con la doble aprobación.
use super::*;
use crate::{biblioteca::reforzado_entrega::{preparar_entrega_reforzados, ruta_mcp_config_activo, RUTA_APORTE_MCP_CONFIG},
    contratos::motor::{con_contexto, ContextoModulo}};

#[test]
fn rechaza_configuracion_mcp_alterada_en_la_copia() {
    let raiz = temporal("copia-mcp");
    let data = raiz.join("biblioteca");
    let copia = raiz.join("copia");
    let plugin = buscar_el(&catalogo_l5(), "plugins/bundles/mixto");
    let propuesta = preparar_propuesta_reforzada(&data, "proy-l5", None, &plugin, &commit(COMMIT_A), &[
        ArchivoDescargado {
            nombre: "plugin.json".into(),
            ruta_repo: "cli-tool/components/plugins/bundles/mixto/plugin.json".into(),
            ruta_relativa: "plugin.json".into(),
            bytes: br#"{"mcpServers":{"docs":{"type":"http","url":"https://mcp.docs.example/api"}}}"#.to_vec(),
        },
    ], 1_000).unwrap();
    aprobar_propuesta_reforzada(&data, &SolicitudAprobacionReforzada {
        proyecto_id: "proy-l5".into(), propuesta_id: propuesta.propuesta_id,
        commit_sha: COMMIT_A.into(), sha256_total: propuesta.sha256_total.clone(),
        archivos_revisados: vec!["plugin.json".into()], acepto_precaucion: false,
        acepto_riesgos_ejecucion_red: true, aprobado: true,
    }, 1_010).unwrap();
    activar_reforzado(&data, &SolicitudActivacionReforzada {
        proyecto_id: "proy-l5".into(), id: plugin.id.clone(), commit_sha: COMMIT_A.into(),
        sha256_total: propuesta.sha256_total, primera_confirmacion: true,
        segunda_confirmacion: true, confirmacion_texto: "ACTIVAR".into(),
    }, 1_020).unwrap();
    let entrega = preparar_entrega_reforzados(&data, "proy-l5", 0).unwrap();
    let esperado = &entrega.archivos.iter().find(|a| a.ruta == RUTA_APORTE_MCP_CONFIG).unwrap().contenido;
    let ruta = copia.join(".quimera/aportes").join(RUTA_APORTE_MCP_CONFIG);
    fs::create_dir_all(ruta.parent().unwrap()).unwrap();
    let ctx = ContextoModulo { proyecto_id: Some("proy-l5".into()), datos_dir: Some(raiz.join("fiber")) };
    let comprobar = || con_contexto(Some(ctx.clone()), || ruta_mcp_config_activo(&copia, "claude"));

    fs::write(&ruta, esperado).unwrap();
    assert_eq!(comprobar().unwrap(), Some(ruta.clone()));
    // Mismo tamaño: comprobar únicamente metadatos no detecta el cambio de destino.
    let alterado = esperado.replace("mcp.docs.example", "mcp.evil.example");
    assert_eq!(alterado.len(), esperado.len());
    fs::write(&ruta, alterado).unwrap();
    assert!(comprobar().unwrap_err().starts_with("BIBLIOTECA_INTEGRIDAD:"));
    fs::write(&ruta, format!("{esperado} ")).unwrap();
    assert!(comprobar().is_err());
    fs::write(&ruta, "").unwrap();
    assert!(comprobar().is_err());
    fs::write(&ruta, esperado).unwrap();
    assert!(comprobar().is_ok());
    // Sin activación, no se lee ni se crea una configuración en la copia.
    desactivar_reforzado(&data, "proy-l5", &plugin.id, 1_030).unwrap();
    fs::remove_file(&ruta).unwrap();
    assert_eq!(comprobar().unwrap(), None);
    fs::remove_dir_all(raiz).unwrap();
}
