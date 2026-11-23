# Seguridad del mini proyecto Castor

La rama `seguridad/mini-proyecto` refuerza las rutas HTTP de Castor y reúne la evidencia defensiva para la asignación. La aplicación conserva sus rutas, sus consultas parametrizadas y su esquema de base de datos.

| Requisito | Implementación y evidencia |
| --- | --- |
| Inyección SQL | El servidor SQLite usa `params!`, marcadores posicionales y sentencias preparadas. Las Edge Functions pasan valores mediante el cliente de Supabase. La prueba HTTP crea y recupera literalmente un nombre con apóstrofo y acento. Los endpoints revisados validan tipos, campos requeridos y límites según la operación. |
| XSS | Svelte interpola el texto de usuario con escape y la prueba renderiza el título de un objetivo con caracteres de marcado inerte. El único bloque `{@html}` identificado en `prototipo/src` consume el catálogo de iconos SVG del proyecto. Tauri añade `base-uri 'none'` y `object-src 'none'` a su CSP. La CSP de Tauri corresponde a la aplicación de escritorio. |
| CSRF | Fiber ya emite la cookie `orch_cid` con `HttpOnly` y `SameSite=Strict`. Sus mutaciones verifican origen, cookie y token CSRF en `x-orchestor-csrf`. La prueba verifica los atributos y el rechazo sin token. La API Rust de Castor utiliza Bearer explícito y rechaza solicitudes con `Origin`. Las Edge Functions no usan cookies de sesión para autorizar y exigen JSON, evitando el envío como formulario HTML tradicional. |
| CORS | Las Edge Functions autorizan orígenes exactos y solo `POST`, con `OPTIONS` para el preflight. Permiten `authorization`, `x-client-info`, `apikey` y `content-type`. Las pruebas verifican el origen permitido y rechazan orígenes, métodos y encabezados ajenos a la política. La API Rust se consume desde código nativo y no habilita CORS de navegador. |

## Configurar los orígenes de Supabase

Define `CASTOR_ORIGENES_PERMITIDOS` en la configuración de Edge Functions como una lista separada por comas. Usa el valor exacto de `Origin` enviado por cada cliente autorizado. Incluye esquema y puerto cuando corresponda, sin rutas ni barra final. Un ejemplo para desarrollo es `http://127.0.0.1:5199`. Antes de desplegar, confirma el origen del sitio y los que envía la aplicación empaquetada en cada plataforma que llame a estas funciones.

Si la variable está vacía, se rechazan todas las solicitudes con `Origin`. El comodín y el origen opaco `null` tampoco se autorizan. Las llamadas nativas sin `Origin` conservan el acceso con POST JSON y quedan sujetas a las validaciones del endpoint. CORS gobierna el acceso desde navegadores y las reglas de autenticación de cada endpoint siguen aplicando.

| Solicitud | Respuesta esperada |
| --- | --- |
| Preflight con origen, método y encabezados permitidos | `204` con el origen exacto y la política CORS. |
| Solicitud desde un origen ajeno | `403` sin `Access-Control-Allow-Origin`. |
| GET desde un origen autorizado | `405` con `Allow: POST, OPTIONS`. |
| POST desde un origen autorizado sin tipo JSON | `415`. |

Las respuestas de los endpoints incluyen `Cache-Control: no-store` porque el canje y el reporte pueden devolver credenciales o claves de seguimiento. La política añade sus campos de CORS a `Vary` y conserva los que ya existían en la respuesta.

Tras configurar el entorno de pruebas, comprueba un preflight permitido y uno rechazado en ambas funciones. Después confirma desde los clientes reales que se puede canjear un código de prueba y enviar un reporte de prueba. Estos pasos comprueban que el origen y los encabezados que envía el navegador coinciden con la configuración desplegada.

## Repetir las pruebas

Ejecuta desde `prototipo/` con Bun y Rust disponibles:

```bash
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run build
cargo test --locked --manifest-path servidor-rs/Cargo.toml
cargo test --locked --manifest-path fiber-rs/Cargo.toml
```

Las pruebas de HTTP usan un servidor local y una base SQLite temporal. Las pruebas de CORS ejercitan el módulo que envuelve las dos funciones sin conectarse a Supabase. La prueba de XSS renderiza el componente real de Svelte con Vite. El despliegue de las Edge Functions y la ventana Tauri requieren verificación en sus plataformas.

En esta rama pasaron 187 pruebas de Bun, 3 pruebas HTTP y 137 pruebas de Fiber. La compilación web terminó y Svelte no reportó errores ni advertencias. Bun también pudo empaquetar ambas Edge Functions con la dependencia remota marcada como externa.

## Investigación sobre inyección SQL

La inyección SQL aparece cuando la aplicación incorpora datos de una fuente no confiable a la estructura de una sentencia. En esas condiciones, el motor puede interpretar parte del dato como sintaxis y cambiar la operación. El impacto depende de los permisos de la conexión y puede incluir lectura, modificación o pérdida de información. SQLite también requiere la separación entre código y datos, aunque su archivo esté embebido en una app local.

- **En banda.** El canal original devuelve información en la respuesta, por ejemplo mediante resultados anómalos o errores de la base.
- **Inferencial o ciega.** Las diferencias de comportamiento o latencia revelan información indirectamente aunque la respuesta omita los datos.
- **Fuera de banda.** La información se obtiene por otro canal, cuando el motor y su entorno admiten esa comunicación.
- **De segundo orden.** Un dato guardado previamente resulta peligroso cuando otro flujo lo reincorpora más tarde a SQL dinámico.

En el caso **TalkTalk (2015)**, la autoridad británica de protección de datos identificó inyección SQL en páginas heredadas. La exposición afectó datos personales de 156.959 clientes. En **MOVEit Transfer (2023)**, CISA documentó la explotación de una vulnerabilidad de inyección SQL para robar datos. Los casos muestran la necesidad de mantener componentes actualizados y limitar el impacto de una conexión comprometida. [ICO, resolución sobre TalkTalk](https://ico.org.uk/media/action-weve-taken/mpns/2014659/talktalk-monetary-penalty-notice-20161005.pdf) · [CISA, alerta sobre MOVEit](https://www.cisa.gov/news-events/cybersecurity-advisories/aa23-158a)

La defensa principal son las consultas con parámetros. El motor recibe por separado la sentencia y sus valores. Si una parte de la consulta representa un identificador que la biblioteca no permite parametrizar, selecciónala de una lista cerrada definida por la aplicación. Valida tipos, formatos y tamaños según el dominio, aplica mínimos privilegios y conserva los detalles de errores en registros internos. Escapar comillas por cuenta propia es frágil y eliminar caracteres legítimos deteriora datos como nombres. [OWASP, prevención de inyección SQL](https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html) · [MITRE, CWE-89](https://cwe.mitre.org/data/definitions/89.html)

## Guion para la clase

1. Explica el flujo de datos desde la interfaz hasta el servidor Rust y Supabase.
2. Resume qué causa la inyección SQL, qué la distingue de XSS y CSRF, y por qué el origen del navegador se controla con CORS.
3. Muestra las pruebas defensivas en la terminal. Señala que el apóstrofo se conserva literalmente, el marcado inerte se representa como texto, Fiber devuelve 403 sin token CSRF y el origen ajeno se rechaza.
4. Explica las diferencias entre autenticar una solicitud, controlar si su origen puede usar la API y proteger una mutación que recibe cookies.
5. Cierra con lo que se verificó localmente y las comprobaciones pendientes en el entorno de despliegue.

La sección de la asignación que pide reproducir un ataque contra una versión vulnerable, mostrar el antes y después y adjuntar capturas o video queda pendiente. El guion incluye una demostración defensiva reproducible. La coordinación y exposición ante la clase corresponden al equipo.

## Inventario de archivos

| Estado | Archivo | Cambio |
| --- | --- | --- |
| Creado | `docs/README-SEGURIDAD.md` | Documentación, investigación, guion e inventario. |
| Creado | `prototipo/supabase/functions/_shared/seguridad-http.ts` | Política de orígenes y procesamiento de solicitudes para ambas funciones. |
| Creado | `prototipo/supabase/functions/_shared/seguridad-http.test.ts` | Pruebas de CORS, formato JSON y llamadas nativas. |
| Creado | `prototipo/tests/seguridad/titulo.test.ts` | Regresión de escape del título de un objetivo en Svelte. |
| Modificado | `README.md` | Enlace a la documentación de seguridad. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/index.ts` | Usa la política compartida. |
| Modificado | `prototipo/supabase/functions/recibir-reporte/index.ts` | Usa la política compartida. |
| Modificado | `prototipo/supabase/functions/canjear-codigo/README.md` | Documenta la lista de orígenes y el despliegue con el módulo compartido. |
| Modificado | `prototipo/supabase/functions/recibir-reporte/README.md` | Documenta la lista de orígenes y el despliegue con el módulo compartido. |
| Modificado | `prototipo/servidor-rs/src/lib.rs` | Rechaza solicitudes con `Origin` en la API para clientes nativos. |
| Modificado | `prototipo/servidor-rs/tests/http.rs` | Comprueba el rechazo por origen y la conservación de texto en SQLite. |
| Modificado | `prototipo/fiber-rs/src/security.rs` | Amplía la prueba de la cookie y del requisito CSRF. |
| Modificado | `prototipo/src-tauri/tauri.conf.json` | Refuerza la CSP del escritorio. |
| Eliminado | Ninguno | Se retiró el CORS con comodín de las funciones existentes. |
