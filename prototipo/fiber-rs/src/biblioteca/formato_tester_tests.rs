//! Regresiones del formato publicado: metadatos, nunca permisos ni órdenes.
use super::{esquema::{parsear_catalogo, parsear_tendencias, parsear_empresas}, rankings::{consultar_ranking, FiltroRanking}, empresas::{consultar_empresas, FiltroEmpresas}};
use serde_json::json;

#[test]
fn plantillas_sin_ruta_no_bloquean_las_ocho_categorias() {
    let mut dato = json!({"templates":[{
        "name":"typescript", "id":"typescript", "type":"template", "subtype":"language",
        "category":"languages", "files":["CLAUDE.md"], "downloads":12
    }]});
    for tipo in super::esquema::TipoElemento::PRINCIPALES {
        dato[tipo.clave()] = json!([{"name":"demo", "path":"dev/demo"}]);
    }
    let catalogo = parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).unwrap();
    assert_eq!(catalogo.elementos.len(), 8);
    assert_eq!(catalogo.conteos["templates"], 0);
    assert!(catalogo.elementos.iter().any(|e| e.id == "skills/dev/demo"));
    // Una ruta insegura nunca se acepta: el elemento se omite sin rechazar el resto del catálogo.
    dato["templates"][0]["path"] = json!("../fuera");
    let catalogo = parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).unwrap();
    assert_eq!(catalogo.conteos["templates"], 0);
    assert!(catalogo.elementos.iter().all(|e| !e.path.contains("..")));
    // Un tipo inválido en la ruta sigue siendo un error de formato.
    for ruta in [json!(42), json!(null)] {
        dato["templates"][0]["path"] = ruta;
        assert!(parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).is_err());
    }
    // Una referencia no ASCII (caso real de aitmpl.com, 2026-12-04) se omite y el elemento queda.
    dato["templates"] = json!([]);
    dato["plugins"][0]["references"] = json!(["examples/\u{9762}\u{819c}.md", "docs/guia.md"]);
    let catalogo = parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).unwrap();
    let plugin = catalogo.elementos.iter().find(|e| e.id == "plugins/dev/demo").unwrap();
    assert_eq!(plugin.references, vec!["docs/guia.md".to_string()]);
    dato["skills"][0].as_object_mut().unwrap().remove("path");
    dato["templates"] = json!([]);
    assert!(parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).is_err());
}

#[test]
fn plugin_con_origen_estructurado_no_bloquea_el_catalogo() {
    let mut dato = json!({"plugins":[{
        "name":"plugin", "path":"dev/plugin",
        "source":{"repo":"autor/repositorio", "path":"plugins/demo", "commit":"a".repeat(40)}
    }]});
    let catalogo = parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).unwrap();
    assert_eq!(catalogo.elementos[0].source.as_deref(), Some("autor/repositorio"));
    dato["plugins"][0]["source"]["repo"] = json!(false);
    assert!(parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).is_err());
    dato["plugins"][0]["source"] = json!({});
    assert!(parsear_catalogo(&serde_json::to_vec(&dato).unwrap()).is_err());
}

#[test]
fn tendencias_sin_path_conservan_identidad_cifras_y_detalle_del_catalogo() {
    let mut dato = json!({"lastUpdated":"2026-10-31T03:13:28Z", "trending":{
        "skills":[{"id":"skill-frontend-design", "name":"frontend-design", "category":"creative-design",
          "downloadsToday":10, "downloadsWeek":1059, "downloadsTotal":52111}],
        "all":[{"id":"skill-frontend-design", "name":"frontend-design", "category":"creative-design",
          "downloadsToday":10, "downloadsWeek":1059, "downloadsTotal":52111}]
    }, "rising":[{"type":"skill", "name":"frontend-design", "category":"creative-design", "installersWeek":20,"installersPrevWeek":10}]});
    let catalogo = parsear_catalogo(&serde_json::to_vec(&json!({"skills":[{
        "name":"frontend-design", "path":"creative-design/frontend-design", "license":"MIT"
    }]})).unwrap()).unwrap();
    let tendencias = parsear_tendencias(&serde_json::to_vec(&dato).unwrap()).unwrap();
    for lista in ["dia", "semana", "instalados", "subida"] {
        let respuesta = consultar_ranking(&tendencias, Some(&catalogo), &FiltroRanking {
            lista: Some(lista.into()), ..Default::default()
        }, "fuente de prueba".into(), 123, false, String::new()).unwrap();
        assert_eq!(respuesta.items.len(), 1, "{lista}");
        assert_eq!(respuesta.items[0].catalogo_id.as_deref(), Some("skills/creative-design/frontend-design"));
        assert_eq!(respuesta.items[0].license.as_deref(), Some("MIT"));
    }
    dato["trending"]["skills"][0]["category"] = json!("../privado");
    assert!(parsear_tendencias(&serde_json::to_vec(&dato).unwrap()).is_err());
    dato["trending"]["skills"][0]["path"] = json!(42);
    assert!(parsear_tendencias(&serde_json::to_vec(&dato).unwrap()).is_err());
}

#[test]
fn empresas_con_conteo_oficial_conservan_el_origen_mixto_sin_inventar_componentes() {
    let mut dato = json!({"companies":[{
        "slug":"vercel", "name":"Vercel", "official":1, "components":29, "installs":36000
    }]});
    let empresas = parsear_empresas(&serde_json::to_vec(&dato).unwrap()).unwrap();
    for origen in ["todas", "oficial", "comunidad"] {
        let respuesta = consultar_empresas(&empresas, None, &FiltroEmpresas {
            origen: Some(origen.into()), ..Default::default()
        }, "fuente de prueba".into(), 123, false, String::new()).unwrap();
        assert_eq!(respuesta.items.len(), 1);
        assert_eq!(respuesta.items[0].componentes_oficiales, Some(1));
        assert_eq!(respuesta.items[0].componentes_comunidad, Some(28));
        assert_eq!(respuesta.items[0].componentes_declarados, 0);
        assert_eq!(respuesta.total_comunidad, 1);
    }
    for invalido in [json!(-1), json!(1.5), json!("true"), json!(30), json!([])] {
        dato["companies"][0]["official"] = invalido;
        assert!(parsear_empresas(&serde_json::to_vec(&dato).unwrap()).is_err());
    }
}
