#[path = "../examples/validar_plantilla.rs"]
mod validador;

use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::Write;
use tempfile::NamedTempFile;
use validador::{validar_archivo_zip, validar_bytes_zip};

fn crc32_simple(bytes: &[u8]) -> u32 {
    let mut crc = 0xffff_ffffu32;
    for &byte in bytes {
        let mut x = (crc ^ byte as u32) & 0xff;
        for _ in 0..8 {
            x = if x & 1 != 0 {
                0xedb8_8320 ^ (x >> 1)
            } else {
                x >> 1
            };
        }
        crc = (crc >> 8) ^ x;
    }
    !crc
}

fn crear_zip(entradas: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();

    for (nombre, data) in entradas {
        let offset = out.len() as u32;
        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data).unwrap();
        let packed = enc.finish().unwrap();

        let crc = crc32_simple(data);
        let name_bytes = nombre.as_bytes();

        // Local header: PK\x03\x04
        out.extend(b"PK\x03\x04");
        out.extend(20u16.to_le_bytes()); // version needed
        out.extend(0u16.to_le_bytes()); // flags
        out.extend(8u16.to_le_bytes()); // method (deflate)
        out.extend(0u32.to_le_bytes()); // time/date
        out.extend(crc.to_le_bytes());
        out.extend((packed.len() as u32).to_le_bytes());
        out.extend((data.len() as u32).to_le_bytes());
        out.extend((name_bytes.len() as u16).to_le_bytes());
        out.extend(0u16.to_le_bytes()); // extra len
        out.extend(name_bytes);
        out.extend(&packed);

        // Central directory entry: PK\x01\x02
        central.extend(b"PK\x01\x02");
        central.extend(20u16.to_le_bytes()); // version made by
        central.extend(20u16.to_le_bytes()); // version needed
        central.extend(0u16.to_le_bytes()); // flags
        central.extend(8u16.to_le_bytes()); // method
        central.extend(0u32.to_le_bytes()); // time/date
        central.extend(crc.to_le_bytes());
        central.extend((packed.len() as u32).to_le_bytes());
        central.extend((data.len() as u32).to_le_bytes());
        central.extend((name_bytes.len() as u16).to_le_bytes());
        central.extend(0u16.to_le_bytes()); // extra len
        central.extend(0u16.to_le_bytes()); // comment len
        central.extend(0u16.to_le_bytes()); // disk num
        central.extend(0u16.to_le_bytes()); // internal attrs
        central.extend(0u32.to_le_bytes()); // external attrs
        central.extend(offset.to_le_bytes());
        central.extend(name_bytes);
    }

    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend(&central);

    // EOCD: PK\x05\x06
    out.extend(b"PK\x05\x06");
    out.extend(0u16.to_le_bytes()); // disk
    out.extend(0u16.to_le_bytes()); // cd disk
    out.extend((entradas.len() as u16).to_le_bytes()); // disk entries
    out.extend((entradas.len() as u16).to_le_bytes()); // total entries
    out.extend(cd_size.to_le_bytes());
    out.extend(cd_offset.to_le_bytes());
    out.extend(0u16.to_le_bytes()); // comment len

    out
}

#[test]
fn test_plantilla_valida_minima() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            r#"{
                "nombre": "Plantilla Mínima",
                "version": 1,
                "salida": "index.html",
                "campos": {
                    "titulo": {
                        "descripcion": "Título principal",
                        "max": 80
                    }
                }
            }"#
            .as_bytes(),
        ),
        (
            "LICENSE-ATRIBUCION.md",
            "# Atribución\n\nCreado por Equipo Weir. Licencia MIT. https://github.com/weir/plantillas".as_bytes(),
        ),
        (
            "index.html",
            b"<!doctype html><html><body><h1>{{titulo}}</h1></body></html>",
        ),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "test_minima.zip");
    assert!(res.es_valido(), "Errores inesperados: {:?}", res.errores);
    assert_eq!(res.nombre_plantilla, "Plantilla Mínima");
    assert_eq!(res.version, 1);
    assert_eq!(res.salida, "index.html");
    assert_eq!(res.licencia_reconocida.as_deref(), Some("MIT"));
    assert!(res.tiene_atribucion);
    assert_eq!(res.campos_declarados, vec!["titulo"]);
    assert_eq!(res.campos_usados, vec!["titulo"]);
}

#[test]
fn test_plantilla_valida_con_lista_y_recursos_externos() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{
                "nombre": "Dashboard con Lista",
                "version": 1,
                "salida": "panel.html",
                "permite_externos": ["https://fonts.googleapis.com"],
                "campos": {
                    "encabezado": {
                        "descripcion": "Encabezado principal",
                        "max": 80
                    },
                    "elementos": {
                        "tipo": "lista",
                        "descripcion": "Elementos del panel",
                        "max_items": 10,
                        "campos_item": {
                            "nombre": { "descripcion": "Nombre", "max": 80 },
                            "valor": { "descripcion": "Valor", "max": 40 }
                        }
                    }
                }
            }"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            "# Atribución\n\nCopyright (c) 2026 Acme Corp. Distribuido bajo licencia Apache-2.0. Fuente: https://acme.org/dashboard".as_bytes(),
        ),
        (
            "panel.html",
            br#"<!doctype html>
            <html>
            <head>
              <link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Roboto">
            </head>
            <body>
              <h1>{{encabezado}}</h1>
              <ul>
                {{#elementos}}
                <li><span>{{nombre}}</span>: <span>{{valor}}</span></li>
                {{/elementos}}
              </ul>
            </body>
            </html>"#,
        ),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "test_lista.zip");
    assert!(res.es_valido(), "Errores inesperados: {:?}", res.errores);
    assert_eq!(res.licencia_reconocida.as_deref(), Some("Apache-2.0"));
    assert!(res.tiene_atribucion);
    assert_eq!(res.salida, "panel.html");
    assert!(res.campos_usados.contains(&"encabezado".to_string()));
    assert!(res.campos_usados.contains(&"elementos".to_string()));
}

#[test]
fn test_rechazo_zip_slip_y_rutas_inseguras() {
    // 1. Segmentos de directorio padre '..'
    let zip_slip = crear_zip(&[
        ("plantilla.json", b"{}"),
        ("LICENSE-ATRIBUCION.md", b"MIT (c) autor"),
        ("../secreto.txt", b"contenido malicioso"),
    ]);
    let res = validar_bytes_zip(&zip_slip, "zip_slip.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Zip-Slip") || e.contains("..")));

    // 2. Ruta absoluta con barra inicial '/'
    let zip_abs = crear_zip(&[
        ("plantilla.json", b"{}"),
        ("LICENSE-ATRIBUCION.md", b"MIT (c) autor"),
        ("/etc/passwd", b"root:x:0:0:..."),
    ]);
    let res_abs = validar_bytes_zip(&zip_abs, "zip_abs.zip");
    assert!(!res_abs.es_valido());
    assert!(res_abs.errores.iter().any(|e| e.contains("Ruta absoluta")));

    // 3. Dos puntos ':'
    let zip_colon = crear_zip(&[
        ("plantilla.json", b"{}"),
        ("LICENSE-ATRIBUCION.md", b"MIT (c) autor"),
        ("archivo:stream.txt", b"stream"),
    ]);
    let res_colon = validar_bytes_zip(&zip_colon, "zip_colon.zip");
    assert!(!res_colon.es_valido());
    assert!(res_colon.errores.iter().any(|e| e.contains("':'")));
}

#[test]
fn test_rechazo_limite_archivos() {
    // Límite es 64 archivos. Creamos un paquete con 65 entradas.
    let mut entradas: Vec<(String, Vec<u8>)> = Vec::new();
    entradas.push((
        "plantilla.json".to_string(),
        br#"{"nombre":"Exceso Archivos","version":1,"campos":{"tit":{"max":50}}}"#.to_vec(),
    ));
    entradas.push((
        "LICENSE-ATRIBUCION.md".to_string(),
        b"MIT (c) 2026 Autor https://github.com/weir".to_vec(),
    ));
    entradas.push(("index.html".to_string(), b"<h1>{{tit}}</h1>".to_vec()));

    for i in 0..63 {
        entradas.push((format!("extra_{}.txt", i), b"dato".to_vec()));
    }

    assert_eq!(entradas.len(), 66); // Supera los 64 archivos permitidos

    let refs: Vec<(&str, &[u8])> = entradas
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .collect();

    let zip_bytes = crear_zip(&refs);
    let res = validar_bytes_zip(&zip_bytes, "muchos_archivos.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Límite de cantidad de archivos excedido")));
}

#[test]
fn test_modo_repo_acepta_limites_y_marcadores_del_motor() {
    let mut entradas: Vec<(String, Vec<u8>)> = vec![
        (
            "plantilla.json".to_string(),
            br#"{"nombre":"Repo","version":1,"modo":"repo","campos_en":["src/config.json","src/messages/es.json"],"campos":{"texto":{"max":80}}}"#.to_vec(),
        ),
        (
            "LICENSE-ATRIBUCION.md".to_string(),
            b"MIT (c) 2026 Autor https://github.com/weir".to_vec(),
        ),
        ("src/config.json".to_string(), b"{\"texto\":\"{{texto}}\"}".to_vec()),
        (
            "src/messages/es.json".to_string(),
            b"{count, plural, one {# a} other {# b{{@cierra}}".to_vec(),
        ),
    ];
    for i in 0..61 {
        entradas.push((format!("assets/{i}.bin"), b"dato".to_vec()));
    }
    assert_eq!(entradas.len(), 65);
    let refs: Vec<(&str, &[u8])> = entradas
        .iter()
        .map(|(n, d)| (n.as_str(), d.as_slice()))
        .collect();
    let res = validar_bytes_zip(&crear_zip(&refs), "repo.zip");
    assert!(res.es_valido(), "Errores inesperados: {:?}", res.errores);
}

#[test]
fn test_rechazo_limite_tamano_descomprimido() {
    // Crear un archivo descomprimido de 1.1 MB (supera el límite de 1,048,576 bytes)
    let grande = vec![b'a'; 1_100_000];
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Grande","version":1,"campos":{"tit":{"max":50}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>{{tit}}</h1>"),
        ("datos.bin", &grande),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "grande.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Límite de tamaño descomprimido excedido")));
}

#[test]
fn test_rechazo_limite_campo_simple_max_superado() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{
                "nombre": "Campo Muy Largo",
                "version": 1,
                "salida": "index.html",
                "campos": {
                    "descripcion_larga": {
                        "descripcion": "Texto que excede 80 caracteres",
                        "max": 120
                    }
                }
            }"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<p>{{descripcion_larga}}</p>"),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "campo_largo.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("supera el límite máximo de caracteres permitido")));
}

#[test]
fn test_rechazo_limite_lista_max_items_superado() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{
                "nombre": "Demasiados Items",
                "version": 1,
                "campos": {
                    "lista_excesiva": {
                        "tipo": "lista",
                        "max_items": 25,
                        "campos_item": {
                            "item": { "max": 50 }
                        }
                    }
                }
            }"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        (
            "index.html",
            b"{{#lista_excesiva}}<li>{{item}}</li>{{/lista_excesiva}}",
        ),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "lista_excesiva.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("supera el límite máximo de items permitido")));
}

#[test]
fn test_rechazo_falta_archivos_obligatorios() {
    // 1. Falta plantilla.json
    let sin_manifest = crear_zip(&[
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>Hola</h1>"),
    ]);
    let res1 = validar_bytes_zip(&sin_manifest, "sin_manifest.zip");
    assert!(!res1.es_valido());
    assert!(res1
        .errores
        .iter()
        .any(|e| e.contains("Falta el archivo obligatorio 'plantilla.json'")));

    // 2. Falta LICENSE-ATRIBUCION.md
    let sin_lic = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Sin Lic","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        ("index.html", b"<p>{{x}}</p>"),
    ]);
    let res2 = validar_bytes_zip(&sin_lic, "sin_lic.zip");
    assert!(!res2.es_valido());
    assert!(res2
        .errores
        .iter()
        .any(|e| e.contains("Falta el archivo obligatorio 'LICENSE-ATRIBUCION.md'")));

    // 3. Archivo de salida indicado no existe
    let salida_fantasma = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"salida":"no_existe.html","campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<p>{{x}}</p>"),
    ]);
    let res3 = validar_bytes_zip(&salida_fantasma, "salida_fantasma.zip");
    assert!(!res3.es_valido());
    assert!(res3.errores.iter().any(|e| e
        .contains("El archivo de salida principal 'no_existe.html'")
        && e.contains("no existe")));
}

#[test]
fn test_rechazo_licencia_invalida_o_sin_atribucion() {
    // 1. Licencia prohibida (GPL-3.0)
    let lic_gpl = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"GPL App","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            "# Atribución\n\nLicenciado bajo GNU General Public License GPL v3. Autor: Fulano https://example.com".as_bytes(),
        ),
        ("index.html", b"<p>{{x}}</p>"),
    ]);
    let res1 = validar_bytes_zip(&lic_gpl, "gpl.zip");
    assert!(!res1.es_valido());
    assert!(res1
        .errores
        .iter()
        .any(|e| e.contains("Licencia prohibida") || e.contains("GPL")));

    // 2. Sin atribución (solo menciona MIT sin autor ni origen)
    let sin_atrib = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Sin Atrib","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        ("LICENSE-ATRIBUCION.md", b"MIT"),
        ("index.html", b"<p>{{x}}</p>"),
    ]);
    let res2 = validar_bytes_zip(&sin_atrib, "sin_atrib.zip");
    assert!(!res2.es_valido());
    assert!(res2
        .errores
        .iter()
        .any(|e| e.contains("carece de información de atribución")));
}

#[test]
fn test_rechazo_recursos_externos_no_autorizados() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"App Externa","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        (
            "index.html",
            br#"<!doctype html>
            <html>
            <head>
              <script src="https://cdn.malicioso.com/tracker.js"></script>
            </head>
            <body><p>{{x}}</p></body>
            </html>"#,
        ),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "externo.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Recurso externo no autorizado") && e.contains("cdn.malicioso.com")));
}

#[test]
fn test_rechazo_marcadores_en_codigo_javascript() {
    // 1. Archivo app.js con marcador
    let zip_js = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"JS con Marcador","version":1,"campos":{"usuario":{"max":20}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<p>Bienvenido</p>"),
        ("app.js", b"const usuarioActual = '{{usuario}}';"),
    ]);
    let res1 = validar_bytes_zip(&zip_js, "js_marcador.zip");
    assert!(!res1.es_valido());
    assert!(res1
        .errores
        .iter()
        .any(|e| e.contains("código ejecutable") && e.contains("app.js")));

    // 2. Bloque <script> ejecutable dentro de index.html con marcador
    let zip_script_inline = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Script Inline","version":1,"campos":{"usuario":{"max":20}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        (
            "index.html",
            b"<script>console.log('Usuario: ' + '{{usuario}}');</script>",
        ),
    ]);
    let res2 = validar_bytes_zip(&zip_script_inline, "script_inline.zip");
    assert!(!res2.es_valido());
    assert!(res2
        .errores
        .iter()
        .any(|e| e.contains("etiqueta <script> ejecutable")));
}

#[test]
fn test_rechazo_marcadores_mal_formados() {
    // 1. Llave sin cerrar
    let zip_sin_cierre = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>{{x</h1>"),
    ]);
    let res1 = validar_bytes_zip(&zip_sin_cierre, "sin_cierre.zip");
    assert!(!res1.es_valido());
    assert!(res1.errores.iter().any(|e| e.contains("sin cierre '}}'")));

    // 2. Cierre huérfano
    let zip_huerfano = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>{{x}}</h1>}}"),
    ]);
    let res2 = validar_bytes_zip(&zip_huerfano, "huerfano.zip");
    assert!(!res2.es_valido());
    assert!(res2.errores.iter().any(|e| e.contains("huérfano")));

    // 3. Lista sin cerrar
    let zip_lista_abierta = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"campos":{"items":{"tipo":"lista","max_items":5}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<div>{{#items}}<span>item</span></div>"),
    ]);
    let res3 = validar_bytes_zip(&zip_lista_abierta, "lista_abierta.zip");
    assert!(!res3.es_valido());
    assert!(res3.errores.iter().any(|e| e.contains("sin cerrar")));

    // 4. Desbalance de listas
    let zip_desbalance = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"campos":{"items":{"tipo":"lista","max_items":5},"otras":{"tipo":"lista","max_items":5}}}"#,
        ),
        ("LICENSE-ATRIBUCION.md", b"MIT (c) 2026 Autor https://github.com"),
        ("index.html", b"{{#items}}x{{/otras}}"),
    ]);
    let res4 = validar_bytes_zip(&zip_desbalance, "desbalance.zip");
    assert!(!res4.es_valido());
    assert!(res4
        .errores
        .iter()
        .any(|e| e.contains("Desbalance de lista")));
}

#[test]
fn test_rechazo_correspondencia_biyectiva() {
    // 1. Marcador no declarado en plantilla.json
    let zip_no_declarado = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Test","version":1,"campos":{"titulo":{"max":50}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>{{titulo}}</h1><p>{{desconocido}}</p>"),
    ]);
    let res1 = validar_bytes_zip(&zip_no_declarado, "no_decl.zip");
    assert!(!res1.es_valido());
    assert!(res1
        .errores
        .iter()
        .any(|e| e.contains("Marcador '{{desconocido}}'") && e.contains("no está declarado")));

    // 2. Campo declarado pero no utilizado en ningún archivo
    let zip_huerfano = crear_zip(&[
        (
            "plantilla.json",
            br#"{
                "nombre": "Test",
                "version": 1,
                "campos": {
                    "titulo": { "max": 50 },
                    "subtitulo": { "max": 50 }
                }
            }"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        ("index.html", b"<h1>{{titulo}}</h1>"),
    ]);
    let res2 = validar_bytes_zip(&zip_huerfano, "huerfano.zip");
    assert!(!res2.es_valido());
    assert!(res2
        .errores
        .iter()
        .any(|e| e.contains("El campo 'subtitulo' declarado en plantilla.json no fue utilizado")));
}

#[test]
fn test_rechazo_candado_html() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Candado","version":1,"campos":{"x":{"max":10}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://github.com",
        ),
        (
            "index.html",
            br#"<!doctype html>
            <html>
            <body onload="iniciar()">
              <iframe src="https://sitio.com"></iframe>
              <a href="javascript:alert(1)">{{x}}</a>
            </body>
            </html>"#,
        ),
    ]);

    let res = validar_bytes_zip(&zip_bytes, "candado.zip");
    assert!(!res.es_valido());
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Candado HTML") && e.contains("<iframe")));
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Candado HTML") && e.contains("onload")));
    assert!(res
        .errores
        .iter()
        .any(|e| e.contains("Candado HTML") && e.contains("javascript:")));
}

#[test]
fn test_validacion_desde_archivo_tempfile() {
    let zip_bytes = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"Tempfile Test","version":1,"campos":{"saludo":{"max":40}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"ISC license Copyright 2026 Autor https://weir.dev",
        ),
        ("index.html", b"<h1>{{saludo}}</h1>"),
    ]);

    let mut temp = NamedTempFile::new().unwrap();
    temp.write_all(&zip_bytes).unwrap();
    temp.flush().unwrap();

    let res = validar_archivo_zip(temp.path());
    assert!(res.es_valido(), "Errores: {:?}", res.errores);
    assert_eq!(res.licencia_reconocida.as_deref(), Some("ISC"));
    assert_eq!(res.nombre_plantilla, "Tempfile Test");
}

#[test]
fn test_ejecucion_proceso_cli() {
    let zip_valido = crear_zip(&[
        (
            "plantilla.json",
            br#"{"nombre":"CLI Test","version":1,"campos":{"txt":{"max":40}}}"#,
        ),
        (
            "LICENSE-ATRIBUCION.md",
            b"MIT (c) 2026 Autor https://weir.dev",
        ),
        ("index.html", b"<h1>{{txt}}</h1>"),
    ]);
    let mut temp_valido = NamedTempFile::new().unwrap();
    temp_valido.write_all(&zip_valido).unwrap();
    temp_valido.flush().unwrap();

    let zip_invalido = crear_zip(&[("plantilla.json", b"{}")]);
    let mut temp_invalido = NamedTempFile::new().unwrap();
    temp_invalido.write_all(&zip_invalido).unwrap();
    temp_invalido.flush().unwrap();

    let mut bin = std::env::current_exe().unwrap();
    bin.pop();
    if bin.file_name().and_then(|f| f.to_str()) == Some("deps") {
        bin.pop();
    }
    bin.push("examples");
    bin.push("validar_plantilla");
    if cfg!(windows) {
        bin.set_extension("exe");
    }

    if bin.exists() {
        let output_ok = std::process::Command::new(&bin)
            .arg(temp_valido.path())
            .output()
            .expect("ejecutar validar_plantilla");
        assert!(
            output_ok.status.success(),
            "Salida CLI esperada 0: {:?}",
            output_ok
        );

        let output_err = std::process::Command::new(&bin)
            .arg(temp_invalido.path())
            .output()
            .expect("ejecutar validar_plantilla");
        assert!(
            !output_err.status.success(),
            "Salida CLI esperada != 0: {:?}",
            output_err
        );
    }
}
