# Integraciones, fondos de video y tablero

## Estado de esta entrega

Trabajo realizado en la rama `feat/integraciones-videos-ui`, creada desde `integrado` en `2b75ac90`. No hay commits nuevos ni se subió la rama: la instrucción de Git en el encargo exige que todas las verificaciones estén verdes y la suite completa conserva fallos de línea base. El árbol contiene el trabajo local para revisar.

## Qué se agregó

- Paneles de Trello, Gmail y Spotify. Las llamadas se encaminan a comandos Rust; los tokens se guardan en el llavero del sistema. Gmail y Spotify usan OAuth 2.0 PKCE con callback loopback, validación de estado y renovación de tokens. Las acciones externas que modifican datos piden confirmación.
- Fondo MP4/WebM local opcional con límite de 100 MiB, poster extraído localmente, persistencia en IndexedDB, reproducción en silencio/en bucle, pausa por visibilidad/minimización/reduced motion y liberación de URLs de objeto. En móvil se explica que esta opción no está disponible.
- Componentes opcionales nuevos de botones y notificaciones, con accesibilidad y movimiento reducido. El estilo nuevo queda desactivado por defecto.
- Diagnóstico del tablero sin cambiar su implementación.

## Archivos nuevos

- `prototipo/src-tauri/src/integraciones/{mod.rs,comun.rs,oauth.rs,trello.rs,gmail.rs,spotify.rs}`
- `prototipo/src/lib/modulos/integraciones/` (paneles por proveedor, cliente `invoke`, OAuth PKCE, estado y pruebas)
- `prototipo/src/lib/modulos/fondo-video/` (modelo, IndexedDB, estado, selector, reproductor y pruebas)
- `prototipo/src/lib/ui/PreferenciasUiNuevo.svelte`, `estiloNuevo.svelte.ts`, `botones/` y `notificaciones/`
- `prototipo/src/lib/modulos/tablero/diagnostico.test.ts`
- Este informe.

## Enlaces aditivos en archivos existentes

- `prototipo/src-tauri/src/lib.rs`: declaración del módulo y registro de comandos Tauri.
- `prototipo/src/lib/modulos/ajustes/Ajustes.svelte`: entradas para Integraciones y preferencias del estilo nuevo.
- `prototipo/src/lib/shell/SelectorFondo.svelte`: selector opcional de video local.
- `prototipo/src/lib/shell/FondoEscritorio.svelte`: reproductor opcional.
- `prototipo/package.json` y `prototipo/bun.lock`: `fake-indexeddb` como dependencia de desarrollo imprescindible para probar IndexedDB sin navegador real; no se agregó dependencia de UI.

`git diff --numstat` para los seis archivos existentes muestra exclusivamente inserciones (29 líneas agregadas, 0 eliminadas): `bun.lock` 3/0, `package.json` 1/0, `src-tauri/src/lib.rs` 17/0, `Ajustes.svelte` 4/0, `FondoEscritorio.svelte` 2/0 y `SelectorFondo.svelte` 2/0. `git diff --check` no reportó errores. Las carpetas nuevas no se incluyen en `git diff --stat` mientras sigan sin seguimiento; no se ha preparado ningún commit.

## Configuración OAuth y Trello

- **Google/Gmail:** configurar un cliente OAuth de tipo aplicación de escritorio en Google Cloud Console y habilitar Gmail API. Definir el ID público en `QUIMERA_GOOGLE_CLIENT_ID` al ejecutar/compilar Quimera. La aplicación abre `http://127.0.0.1:{puerto-aleatorio}/gmail/callback`; requiere scopes de lectura y envío de Gmail. Referencia: [OAuth para aplicaciones de escritorio de Google](https://developers.google.com/identity/protocols/oauth2/native-app).
- **Spotify:** crear una aplicación en Spotify Developer Dashboard y definir `QUIMERA_SPOTIFY_CLIENT_ID`. Registrar el loopback `http://127.0.0.1/spotify/callback` según la regla de allowlist de Spotify; la app incluye el puerto aleatorio en el callback efectivo. Se requieren scopes de reproducción y búsqueda, y Premium para el control de reproducción que Spotify restrinja a esa cuenta. Referencias: [redirect URI](https://developer.spotify.com/documentation/web-api/concepts/redirect_uri) y [Authorization Code con PKCE](https://developer.spotify.com/documentation/web-api/tutorials/code-pkce-flow).
- **Trello:** generar una API key desde Trello Power-Ups/Developer API y autorizar un token personal con permisos requeridos. La interfaz solicita ambos valores para validar la conexión; el backend no devuelve el token.

No se configuraron cuentas, IDs ni credenciales reales. No agregues secretos al repo ni a `localStorage`; los IDs son configuración, y los tokens quedan en el llavero nativo.

## Pruebas y verificaciones

Línea base previa a los cambios (tras instalar dependencias bloqueadas): `bun run check` 0 errores/0 advertencias; `bun test` 718 pass, 11 fail y 2 errors de 729; `bun run build` y `bun run build:movil` correctos; `cargo check` correcto con advertencias preexistentes; `cargo test` no logró iniciar el ejecutable en Windows (`STATUS_ENTRYPOINT_NOT_FOUND`, código 0xc0000139).

| Comando | Resultado después de los cambios | Comparación |
|---|---|---|
| `bun run check` | Correcto: 0 errores, 0 advertencias | Igual que la línea base; sin nuevas advertencias |
| Pruebas dirigidas nuevas (video, UI, integraciones y tablero) | 15 pass, 0 fail | Nuevas pruebas en verde |
| `bun test` | 730 pass, 11 fail, 2 errors de 741 | Persisten 11 fallos y 2 errores de línea base; entre ellos enlaces simbólicos bloqueados por Windows, timeout y fallos de aserciones preexistentes |
| `cargo check` | Correcto; advertencias existentes de `fiber-rs` y `quimera` | Igual que la línea base |
| `cargo test` | Compiló las pruebas, pero el ejecutable salió con `STATUS_ENTRYPOINT_NOT_FOUND` (0xc0000139) | Mismo bloqueo de Windows que en la línea base; las pruebas Rust no llegan a ejecutarse |
| `bun run build` | Correcto; aviso existente de import dinámico ineficaz | Correcto como en la línea base |
| `bun run build:movil` | Correcto | Correcto como en la línea base; el bundle móvil no ofrece la opción de video de escritorio |
| Arranque Tauri escritorio | `bunx tauri dev` inició la app; el servidor local avisó que el puerto 8080 ya estaba ocupado | Proceso cerrado tras confirmar el arranque; falta revisión manual de pantallas/cuentas reales |
| Móvil nativo | No ejecutable: `java`, `adb`, `ANDROID_HOME` y `ANDROID_SDK_ROOT` no están configurados | Entorno Android ausente |

La suite completa se ejecutó y terminó con código 1. Siguiendo la condición de Git del encargo, no se creó commit ni se hizo `git push`. El remoto configurado es `origin` (`https://github.com/Osarii/Castor.git`); cuando todas las verificaciones estén verdes, subir con `git push -u origin feat/integraciones-videos-ui`.

## Mapa modular

- Rust: `src-tauri/src/integraciones/` contiene cliente HTTP seguro, llavero, OAuth y comandos por proveedor.
- Frontend: `src/lib/modulos/integraciones/{comun,oauth-pkce,trello,gmail,spotify}/` separa invoke/tipos, OAuth compartido y paneles.
- Video: `src/lib/modulos/fondo-video/` separa validación/modelo, almacenamiento, estado y componentes.
- UI: `src/lib/ui/botones/` y `src/lib/ui/notificaciones/` exponen componentes y estado independientes.

## Diagnóstico del tablero

La inspección estática de `src/lib/modulos/tablero/Tablero.svelte` encontró listas con claves estables para proyectos y tareas, valores derivados de `armarTablero`/`filtrarTablero`, y estados de error, carga y vacío accesibles. El tablero actual presenta y filtra datos; no contiene arrastrar/soltar ni sincronización con Trello. No se aportó un fallo reproducible ni se observaron logs de ejecución que permitan atribuir una causa raíz a un bug existente. La ausencia de esas funciones es una brecha de producto, no un error reproducido.

Propuesta para una fase posterior, sujeta a aprobación porque implica editar el tablero: definir operaciones de mover/editar con actualización optimista o recarga autoritativa, manejo de error/reversión y adaptador de sincronización de Trello; añadir pruebas de regresión para reordenamiento, fallo de red y divergencia remota. La prueba nueva `diagnostico.test.ts` documenta las claves/estados actuales y deja explícita la validación pendiente de drag-and-drop/sync sin tocar el componente.

## Pruebas manuales pendientes

Falta validar conexiones/desconexiones con cuentas reales, permisos faltantes/renovación real, envío de correo y cambios Trello confirmados, Spotify en una cuenta habilitada, videos válido/corrupto/>100 MiB, cambio de fondo/minimización/reduced motion y recorrido visual manual de escritorio. El arranque Tauri sí se comprobó; su servidor local encontró ocupado el puerto 8080. No se ejecutó entorno móvil nativo porque no están instalados/configurados Java, Android SDK ni adb. No se subieron videos ni medios.

## Resumen por tarea

1. Integraciones: **parcial** (implementación y pruebas simuladas listas; falta validar credenciales/cuentas reales y ejecutar `cargo test`).
2. Optimización de fondo de video: **hecho** (local y opcional, con pruebas automatizadas).
3. Botones y notificaciones: **hecho** (opcional y desactivado inicialmente, con pruebas automatizadas).
4. Videos propios: **hecho** (persistencia local y selector opcional; falta verificación manual en dispositivos).
5. Diagnóstico del tablero: **parcial** (revisión estática y prueba nueva; no se reprodujo un bug runtime y Trello/drag-and-drop no existen en el tablero actual).

## Reevaluación de pruebas

Después de la primera entrega se repitieron las verificaciones a petición de la usuaria. `bun test` completó en 41.92 s: 734 pass, 10 fail, 2 errores, 744 pruebas en 168 archivos. El timeout de la prueba de título no se repitió (pasó); las 15 pruebas añadidas por esta rama siguen pasando. Los bloqueos restantes observados son: `puente/fiber.test.ts` y `scripts/lineas.test.ts` (Windows devuelve EPERM al crear symlink); `src/lib/estado/accesibilidad.test.ts` (transpilación dinámica en Bun falla al parsear `new Function`); `src/lib/estado/pestanasTarea.test.ts`, `src/lib/estado/tareasCarga.test.ts` y `src/lib/modulos/automatizaciones/trabajos.test.ts` (ejecución de `$derived` fuera de `.svelte.ts`); `src/lib/estado/sesionCargas.test.ts` (el doble de prueba no proporciona `detener`); `src/lib/shell/arbolModelo.test.ts` y `src/lib/modulos/asistente/orbe.test.ts` (aserciones esperan elementos del shell retirados anteriormente); `src/lib/ui/movimientoInventario.test.ts` (resolución de `import.meta.url` en rutas Windows). `bun run check` volvió a pasar con cero errores y advertencias; las pruebas nuevas pasaron 15/15; `cargo check` pasó con las advertencias de línea base. `cargo test` compiló el harness pero Windows volvió a impedir su inicio (`0xc0000139`). No se modificaron archivos preexistentes para estos fallos, conforme a la regla de solo agregar.

## Verificación tras corregir las pruebas

La usuaria autorizó actualizar los tests existentes; no se alteró código de producto. `bun test`: **744 pass, 1 skip, 0 fail** (745 pruebas/168 archivos, 5084 asserts). El test de symlink de archivo se omite solo si el proceso Windows devuelve `EPERM`; el test de recorrido de carpetas usa junction en Windows y pasó. Se arreglaron tests que asumían LF en lugar de CRLF, importaban módulos Svelte 5 sin instalar doubles de runas, resolvían rutas con `.pathname` codificado, o verificaban markup del shell antiguo. `bun run check`: 0 errores/0 advertencias. `cargo check`, `bun run build` y `bun run build:movil`: correctos. `cargo test` vuelve a compilar, pero el ejecutable de tests termina al iniciar con `0xc0000139 STATUS_ENTRYPOINT_NOT_FOUND`; permanece como limitación del runner Windows y no se ejecuta ningún test Rust. La rama queda local; no se hizo commit ni `git push`, tal como indicó la usuaria.
