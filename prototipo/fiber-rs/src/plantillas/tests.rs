    use super::*;
    #[test]
    fn crc32_standard_vectors() {
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }
    fn zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let offset = out.len() as u32;
            let packed = data;
            out.extend(b"PK\x03\x04\x14\0\0\0\0\0\0\0\0\0");
            out.extend(crc32(data).to_le_bytes());
            out.extend((packed.len() as u32).to_le_bytes());
            out.extend((data.len() as u32).to_le_bytes());
            out.extend((name.len() as u16).to_le_bytes());
            out.extend(0u16.to_le_bytes());
            out.extend(name.as_bytes());
            out.extend_from_slice(packed);
            central.extend(b"PK\x01\x02\x14\0\x14\0\0\0\0\0\0\0\0\0");
            central.extend(crc32(data).to_le_bytes());
            central.extend((packed.len() as u32).to_le_bytes());
            central.extend((data.len() as u32).to_le_bytes());
            central.extend((name.len() as u16).to_le_bytes());
            central.extend([0; 8]);
            central.extend(0u32.to_le_bytes());
            central.extend(offset.to_le_bytes());
            central.extend(name.as_bytes());
        }
        let cd = out.len() as u32;
        out.extend(&central);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend((entries.len() as u16).to_le_bytes());
        out.extend((central.len() as u32).to_le_bytes());
        out.extend(cd.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }
    fn template() -> Template {
        load_template_zip(&zip(&[
            (
                "index.html",
                b"<!doctype html><html><body><p>{{titulo}}</p></body></html>",
            ),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"descripcion":"title","max":5}}}"#,
            ),
        ]))
        .unwrap()
    }
    #[test]
    fn renders_and_escapes() {
        assert!(
            render_template(&template(), &serde_json::json!({"titulo":"<x>"}))
                .unwrap()
                .contains("&lt;x&gt;")
        );
    }
    #[test]
    fn rejects_bad_values_and_markers() {
        for v in [
            serde_json::json!({}),
            serde_json::json!({"titulo":"123456"}),
            serde_json::json!({"titulo":"ok","other":"x"}),
        ] {
            assert!(render_template(&template(), &v).is_err());
        }
        assert!(load_template_zip(&zip(&[
            ("index.html", b"<p>{{missing}}</p>"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":5}}}"#
            )
        ]))
        .is_err());
    }
    #[test]
    fn rejects_zip_slip_and_bomb() {
        assert!(
            load_template_zip(&zip(&[("../index.html", b"x"), ("plantilla.json", b"{}")])).is_err()
        );
        assert!(load_template_zip(&zip(&[
            ("index.html", &vec![b'x'; TEMPLATE_MAX_BYTES]),
            ("plantilla.json", b"{}")
        ]))
        .is_err());
    }
    #[test]
    fn accepts_800_template_files() {
        let mut names = Vec::new();
        let mut entries = vec![
            ("index.html", b"<p>{{titulo}}</p>".as_slice()),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":80}}}"#.as_slice(),
            ),
        ];
        for n in 0..798 {
            names.push(format!("assets/{n}.css"));
        }
        for name in &names {
            entries.push((name, b""));
        }
        assert_eq!(entries.len(), TEMPLATE_MAX_FILES);
        assert!(load_template_zip(&zip(&entries)).is_ok());
    }
    #[test]
    fn preserves_binary_files_and_omits_locks() {
        let image = [0, 0xff, 0x89, b'P', b'N', b'G'];
        let template = load_template_zip(&zip(&[
            ("index.html", b"<p>{{titulo}}</p>"),
            ("assets/logo.png", &image),
            ("node_modules/pkg/index.js", b"ignored"),
            ("package-lock.json", b"ignored"),
            ("pnpm-lock.yaml", b"ignored"),
            ("yarn.lock", b"ignored"),
            ("bun.lockb", b"ignored"),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"titulo":{"max":80}}}"#,
            ),
        ]))
        .unwrap();
        let files =
            rendered_template_files(&template, &serde_json::json!({"titulo":"ok"})).unwrap();
        assert_eq!(files["assets/logo.png"], image);
        assert!(!files.keys().any(|name| ignored_name(name)));
    }
    #[test]
    fn renders_multi_file_lists_and_json() {
        let template = load_template_zip(&zip(&[
            ("site/index.html", b"<ul>{{#items}}<li>{{nombre}}</li>{{/items}}</ul>"),
            ("site/config.json", b"{\"title\":\"{{titulo}}\"}"),
            ("site/logo.svg", b"<svg/>"),
            ("plantilla.json", br#"{"version":1,"salida":"src/app","campos":{"titulo":{"max":80},"items":{"tipo":"lista","max_items":2,"item":{"nombre":{"max":80}}}}}"#),
        ])).unwrap();
        let files = rendered_template_files(
            &template,
            &serde_json::json!({"titulo":"</script> \"", "items":[{"nombre":"<uno>"}]}),
        )
        .unwrap();
        assert_eq!(template.salida.as_deref(), Some("src/app"));
        assert!(String::from_utf8_lossy(&files["site/index.html"]).contains("&lt;uno&gt;"));
        assert!(String::from_utf8_lossy(&files["site/config.json"]).contains("\\u003c/script>"));
    }
    #[test]
    fn rejects_list_keys_and_remote_resources() {
        let template = load_template_zip(&zip(&[
            ("index.html", b"{{#items}}<p>{{nombre}}</p>{{/items}}"),
            ("plantilla.json", br#"{"version":1,"campos":{"items":{"tipo":"lista","max_items":1,"item":{"nombre":{"max":80}}}}}"#),
        ])).unwrap();
        assert!(render_template(
            &template,
            &serde_json::json!({"items":[{"nombre":"a","extra":"b"}]})
        )
        .is_err());
        assert!(load_template_zip(&zip(&[
            (
                "index.html",
                b"<script src=\"https://bad\"></script><p>{{x}}</p>"
            ),
            (
                "plantilla.json",
                br#"{"version":1,"campos":{"x":{"max":80}}}"#
            )
        ]))
        .is_err());
    }
    #[test]
    fn repo_keeps_opaque_bytes_and_escapes_each_code_marker() {
        let opaque = b"export const view = <div style={{a:1}}>{{not_a_marker}}</div>;";
        let binary_ts = [0xff, b'{', b'{'];
        let template = load_template_zip(&zip(&[
            ("src/view.tsx", opaque),
            ("src/raw.ts", &binary_ts),
            (".gitignore", b".next\n"),
            ("src/config.ts", b"const a = '{{titulo}}'; const b = `{{titulo}}`;"),
            ("LICENSE", b"MIT"),
            ("plantilla.json", br#"{"version":1,"modo":"repo","campos_en":["src/config.ts"],"campos":{"titulo":{"max":80}}}"#),
        ])).unwrap();
        let files =
            rendered_template_files(&template, &serde_json::json!({"titulo":"a'\\${x}"})).unwrap();
        assert_eq!(files["src/view.tsx"], opaque);
        assert_eq!(files["src/raw.ts"], binary_ts);
        assert_eq!(files[".gitignore"], b".next\n");
        let config = String::from_utf8(files["src/config.ts"].clone()).unwrap();
        assert!(config.contains("a\\'\\\\"));
        assert!(config.contains("\\${x}"));
    }
    #[test]
    fn repo_rejects_missing_campos_en_file() {
        assert!(load_template_zip(&zip(&[
            ("LICENSE", b"MIT"),
            ("plantilla.json", br#"{"version":1,"modo":"repo","campos_en":["missing.ts"],"campos":{"x":{"max":2}}}"#),
        ])).is_err());
    }
    #[test]
    fn repo_renders_literal_brace_markers_without_rescanning_values() {
        let template = load_template_zip(&zip(&[
            (
                "src/messages/es.json",
                b"{count, plural, one {# a} other {# b{{@cierra}}",
            ),
            ("src/config.json", b"{\"texto\":\"{{texto}}\"}"),
            ("LICENSE", b"MIT"),
            (
                "plantilla.json",
                br#"{"version":1,"modo":"repo","campos_en":["src/messages/es.json","src/config.json"],"campos":{"texto":{"max":80}}}"#,
            ),
        ]))
        .unwrap();
        assert!(rendered_template_files(&template, &serde_json::json!({"texto":"{{x}}"})).is_err());
    }

    #[test]
    fn list_separator_is_emitted_only_between_items() {
        let template = load_template_zip(&zip(&[
            ("LICENSE", b"MIT"),
            (
                "seed.json",
                b"[\n{{#items}}  \"{{nombre}}\"{{@sep}},\n{{/items}}\n]",
            ),
            (
                "plantilla.json",
                br#"{"version":1,"modo":"repo","campos_en":["seed.json"],"campos":{"items":{"tipo":"lista","max_items":3,"item":{"nombre":{"max":9}}}}}"#,
            ),
        ]))
        .unwrap();
        let out = rendered_template_files(
            &template,
            &serde_json::json!({"items":[{"nombre":"a"},{"nombre":"b"},{"nombre":"c"}]}),
        )
        .unwrap();
        let text = String::from_utf8(out["seed.json"].clone()).unwrap();
        assert_eq!(text, "[\n  \"a\",\n  \"b\",\n  \"c\"\n]");
        assert!(serde_json::from_str::<serde_json::Value>(&text).is_ok());
    }

    #[test]
    fn resuelve_directos_y_valida_redaccion() {
        let template = load_template_zip(&zip(&[
            ("index.html", b"<h1>{{empresa.nombre}}</h1><p>{{hero.titulo}}</p><span>{{contacto.telefono}}</span>"),
            ("plantilla.json", br#"{"version":1,"campos":{"empresa.nombre":{"fuente":"proyecto.empresa.nombre","max":80},"contacto.telefono":{"fuente":"proyecto.contacto.telefono","max":80},"hero.titulo":{"fuente":"redactar","descripcion":"Titular","max":12}}}"#),
        ])).unwrap();
        let datos =
            serde_json::json!({"empresa":{"nombre":"<Acme>"},"contacto":{"telefono":"123"}});
        let values = resolver_valores(
            &template,
            &datos,
            &serde_json::json!({"hero.titulo":"Hola"}),
        )
        .unwrap();
        assert!(render_template(&template, &values)
            .unwrap()
            .contains("&lt;Acme&gt;"));
        assert!(!template_prompt(&template).contains("empresa.nombre"));
        for bad in [
            serde_json::json!({}),
            serde_json::json!({"hero.titulo":"x","extra":"y"}),
            serde_json::json!({"hero.titulo":"1234567890123"}),
            serde_json::json!({"hero.titulo":"{{x}}"}),
        ] {
            assert!(resolver_valores(&template, &datos, &bad).is_err());
        }
        let error = resolver_valores(
            &template,
            &serde_json::json!({}),
            &serde_json::json!({"hero.titulo":"Hola"}),
        )
        .unwrap_err();
        assert!(
            error.contains("proyecto.empresa.nombre")
                && error.contains("proyecto.contacto.telefono")
        );
    }

    #[test]
    fn rechaza_nombre_con_parent_dir() {
        assert!(cargar_plantilla_local(std::path::Path::new("/tmp"), "../crm").is_err());
    }

    fn crm_basico() -> Template {
        let ruta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plantillas");
        cargar_plantilla_local(&ruta, "crm-basico").expect("crm-basico.zip carga")
    }

    #[test]
    fn crm_basico_real_se_rellena_solo_con_datos_del_proyecto() {
        let t = crm_basico();
        assert!(t.license.is_some());
        let info = describir_plantilla("crm-basico", &t);
        assert!(info.huecos.iter().all(|h| h.origen == "proyecto"));
        assert!(info.archivos.contains(&"src/crm/index.html".to_string()));
        assert!(info.archivos.iter().all(|a| a.starts_with("src/crm/")));
        let datos = serde_json::json!({
            "empresa": {"nombre": "Taller <Díaz> & Hijos", "rubro": "Mecánica"},
            "contacto": {"nombre": "Marta Díaz"}
        });
        let valores = resolver_valores(&t, &datos, &serde_json::json!({})).unwrap();
        let salida = rendered_template_files(&t, &valores).unwrap();
        let html = String::from_utf8(salida["index.html"].clone()).unwrap();
        assert!(html.contains("Taller &lt;Díaz&gt; &amp; Hijos"));
        assert!(!html.contains("{{"));
        let js = String::from_utf8(salida["datos.js"].clone()).unwrap();
        assert!(js.contains("rubro: \"Mecánica\"") && js.contains("diasSeguimiento: \"\""));
        assert!(salida.contains_key("LICENSE") && salida.contains_key("app.js"));
    }

    #[test]
    fn crm_basico_lista_todos_los_datos_faltantes() {
        let t = crm_basico();
        let e = resolver_valores(&t, &serde_json::json!({"empresa": {"nombre": "A"}}), &serde_json::json!({}))
            .unwrap_err();
        assert!(e.contains("proyecto.empresa.rubro") && e.contains("proyecto.contacto.nombre"), "{e}");
        assert!(!e.contains("correo"));
    }

    #[test]
    fn lista_plantillas_de_una_carpeta() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../plantillas");
        let (ok, errores) = listar_plantillas_locales(&dir);
        assert!(errores.is_empty(), "{errores:?}");
        assert!(ok.iter().any(|p| p.nombre == "crm-basico" && !p.descripcion.is_empty()));
        assert!(listar_plantillas_locales(&dir.join("no-existe")).0.is_empty());
    }
