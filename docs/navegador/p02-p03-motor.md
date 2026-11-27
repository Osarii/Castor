# P02/P03 — Núcleo de navegación y vista básica

Fecha: 20-11-2026. Implementación experimental en `navegador/browser-core`.
No está integrada aún con el producto Quimera ni habilitada para distribución.

## Contratos implementados

- `network::parse_http_url` admite solo HTTP(S); `file:` y `data:` se rechazan.
- `NetworkClient::get_document` limita conexión (10 s), petición (30 s),
  operación total (60 s), redirects (10) y cuerpo (8 MiB) por defecto. Lee
  el cuerpo por fragmentos, con tope durante la lectura además de revisar
  `Content-Length`. Descomprime gzip, Brotli y deflate dentro del mismo tope.
  No sigue redirects automáticamente: cada destino nuevo pasa por
  `RequestPolicy` antes de abrir red. Un salto HTTPS→HTTP se rechaza.
- La entrada de URL sin esquema usa HTTPS. El cliente envía `Sec-GPC: 1` y no
  construye cabecera `Referer`; estos dos comportamientos tienen prueba local.
- `CancellationToken` interrumpe espera de conexión y lectura. `NavigationState`
  cancela una navegación al iniciar otra y rechaza el resultado tardío por ID
  de generación.
- `extraction::extract_html` usa html5ever para recuperar título, texto visible
  y enlaces HTTP(S) resueltos contra la URL. Límite de entrada 1 MiB, 25 000
  nodos visitados, 512 caracteres de título, 200 000 caracteres de texto y
  2 000 enlaces. Usa BOM o
  `charset` de la cabecera HTTP, con UTF-8 por defecto. No ejecuta scripts.

## Límites actuales

- La lista de 25 000 nodos limita la **extracción**, después del parseo del
  documento. El parser aún puede construir más nodos a partir de un HTML de
  hasta 1 MiB. P06 sustituirá el DOM temporal y P12 debe aislar entradas
  hostiles antes de distribución.
- Los enlaces no aceptan esquemas no HTTP(S). Aún no se implementan `<base>`,
  detección de codificación desde `<meta>`, `srcset`, CSS, imágenes ni JS.
- `AllowAll` existe para pruebas del cliente. La feature experimental usa
  `HostBlocklist` para documentos y redirects; P05 sigue pendiente de
  actualización segura, UI de excepciones y cobertura de subrecursos.
- El cuerpo se acumula en memoria hasta el tope. El documento visual, caché y
  subrecursos todavía no existen; estas cifras no predicen memoria de un
  navegador completo.

## Verificación ejecutada en Windows

- `cargo test --workspace --all-features`: 23 pruebas pasaron; dos pruebas HTTPS
  reales se ignoran en la suite determinista. La suite cubre además pestañas,
  historial aislado, datos comprimidos, GPC y rechazo de downgrade. Las pruebas
  iniciales de P02 cubrieron servidor HTTP local, redirects, bloqueo, límites,
  timeout, cancelación, TLS local con certificado no confiable,
  generaciones de navegación, HTML malformado, entidades, enlaces relativos,
  cabecera de codificación y límites de extracción.
- `cargo test -p castor-browser-core --test basic_page
  https_real_hasta_titulo_y_texto -- --ignored --nocapture`: `https://example.org/`
  llegó desde esta PC hasta título y texto extraídos.
- `cargo test -p castor-browser-core --test network https_real_etiquetado --
  --ignored --nocapture`: una petición real a `https://example.org/` pasó.
  Es evidencia de conectividad/TLS desde esta PC el 20-11-2026, no una prueba
  de compatibilidad general de sitios.
- `cargo clippy --workspace --all-features --all-targets -- -D warnings`: limpio.
- `cargo fmt --all` aplicado; repetir `cargo fmt --all --check` antes de cerrar.
