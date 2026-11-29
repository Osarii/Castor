# Inicio y protecciones del navegador de Quimera

## Alcance

Esta integración añade un inicio con dirección local, reloj y accesos visitados en la sesión, y un panel de protecciones con actividad y controles reales. Usa la paleta C, Grafito y rojo, de Quimera y conserva el inspector, los archivos, la anotación y las capturas.

El motor es [`adblock` 0.13.6](https://crates.io/crates/adblock/0.13.6), procedente de [brave/adblock-rust](https://github.com/brave/adblock-rust). Ese repositorio proporciona la biblioteca, no una interfaz de dashboard. Los componentes Svelte de Quimera implementan una organización inspirada en el inicio y panel de protecciones de Brave; no incorporan el navegador Brave completo ni su interfaz original.

## Funcionamiento real

- Chromium/CDP pausa las solicitudes mediante `Fetch.requestPaused` antes de enviarlas.
- El motor evalúa reglas de red, incluidas excepciones, sobre HTTP(S), con el tipo de recurso y la dirección de origen.
- Se incluyen los dominios de la lista de Steven Black ya versionada en el proyecto y se aceptan reglas adicionales de red en formato Adblock.
- Las solicitudes rechazadas se cancelan con `Fetch.failRequest`; las permitidas continúan normalmente.
- La política de red local y el proxy de contención del navegador permanecen activos al pausar el bloqueo. Una excepción Adblock no autoriza destinos fuera de esa política.
- Cada solicitud rechazada se atribuye a una única causa: filtro Adblock, si coincide con un filtro activo; en otro caso, política local si esta la rechaza. Los contadores de ambas causas no duplican una misma solicitud interceptada.
- La actividad por dominio conserva hasta 30 combinaciones dominio/motivo; no registra rutas, parámetros ni contenido de páginas.

El panel permite activar/pausar el bloqueo, editar reglas adicionales, consultar actividad por dominio y reiniciar contadores. Los cambios afectan solicitudes futuras; recargar la página permite volver a evaluar los recursos que ya estaban cargados.

Las reglas adicionales admiten hasta 64 KiB y 1000 líneas, sin caracteres nulos. Son filtros de red, no código ejecutable. Solo se decide bloquear o permitir: no se aplican reescrituras de URL, filtros cosméticos, scriptlets ni recursos de reemplazo. Los filtros no reconocidos por la biblioteca pueden ignorarse; guardar texto no demuestra que cada línea haya producido una regla válida.

## Inicio y datos mostrados

Los contadores proceden del motor nativo de esta sesión. Antes de abrir el proyecto se muestran como no disponibles, no como resultados de una navegación ya realizada. No se estiman segundos, RAM ni datos ahorrados.

Los accesos proceden de direcciones visitadas mediante la navegación de esta sesión. No hay sitios patrocinados ni historial global inventado. La dirección acepta el contrato del navegador existente: servidores HTTP(S) locales sin credenciales. El inicio no habilita búsquedas web ni navegación remota general.

La configuración, los contadores, los dominios y los accesos son de sesión; no se conservan tras cerrar su instancia del navegador. No hay descargas automáticas de listas externas, sincronización, VPN ni protección nueva frente a huellas digitales.

## Archivos

| Área | Archivos |
| --- | --- |
| Motor y estado | `navegador/design-mode/src/protections.rs` |
| Interceptación CDP | `navegador/design-mode/src/browser.rs` |
| Comandos de escritorio | `prototipo/src-tauri/src/design.rs` |
| Serialización por proyecto | `prototipo/src/lib/modulos/design/transport.ts` |
| Inicio y panel | `BrowserStart.svelte`, `BrowserHub.svelte` en `prototipo/src/lib/modulos/design/` |
| Contrato de estado | `prototipo/src/lib/modulos/design/browserPrivacy.ts` |

Las operaciones `protection_status`, `protection_enabled`, `protection_rules` y `protection_reset` no reemplazan la página ni su identificador de selección. Requieren una sesión CDP de proyecto abierta y mantienen las restricciones de la ventana principal del puente Tauri.

La inspección de Diseño no bloquea un contenedor solo porque tenga controles en su interior. Excluye el propio input, textarea, contenido editable y elementos de script/estilo, junto con sus textos y nodos HTML; así se puede revisar el diseño alrededor de un formulario sin recoger valores de texto, contraseña, tarjeta, token o autofill.

## Validación

Desde la raíz, con Rust y Chromium instalados:

```bash
cargo test --locked --manifest-path navegador/Cargo.toml -p quimera-browser-core -p quimera-design-mode
CASTOR_CHROMIUM_BIN=/usr/bin/chromium cargo test --locked --manifest-path navegador/Cargo.toml -p quimera-design-mode -- --include-ignored
```

Desde `prototipo/`:

```bash
bun test
bun --bun svelte-check --tsconfig ./tsconfig.json
bun run lineas
bun run build
CASTOR_TEST_CHROMIUM_BIN=/usr/bin/chromium bun run test:design
```

Las rutas de Chromium del ejemplo corresponden al entorno de desarrollo utilizado y deben adaptarse al equipo. Hay pruebas unitarias con el motor real y una prueba CDP que demuestra que un script HTTP local no llega al servidor al estar bloqueado y sí se ejecuta al pausar el bloqueo. La misma prueba verifica que el acceso remoto sigue rechazado. Las pruebas Svelte usan IPC simulado para ejercitar estado, controles, reglas, navegación y errores; no sustituyen una instalación Tauri completa en Windows/macOS.

## Dependencias y atribución

La dependencia se fija a una versión exacta y queda registrada con checksums en `navegador/Cargo.lock` y `prototipo/src-tauri/Cargo.lock`. Se desactiva la característica `single-thread` de la biblioteca para poder usar el motor en el adaptador nativo compartido. Se conservan la resolución de dominios incorporada y el manejo de expresiones regulares de la biblioteca.

Consultar [avisos de terceros](../../THIRD_PARTY_NOTICES.md). La presencia del motor no equivale a incorporar todas las listas, funciones o protecciones del producto Brave.
