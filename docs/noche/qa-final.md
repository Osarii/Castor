# QF · Auditoría de QA final con MCP

Fecha: 2026-11-27. Carpeta: `final`. Se continuó desde los informes de las rondas anteriores. No se iniciaron agentes, no se escribió en servidores, no se borraron datos y no se cerró ninguna sesión.

## Hallazgos y corrección

| ID | Área | Resultado |
| --- | --- | --- |
| QF-001 | Puente UI de Quimera | `ui_snapshot` y `ui_texto` devolvieron HTTP 400, «Tiempo de espera del webview agotado». La captura MCP de tipo **ventana** para `Quimera` no encontró el proceso (`System Events`, -1719). Sigue bloqueado el recorrido interactivo; sin ventana observable no hay evidencia para modificar el puente. |
| QF-002 | Navegador de Internet | La barra convertía `localhost:3000` en `https://localhost:3000/`, que falla con servidores locales HTTP habituales. Se corrigió para usar HTTP por defecto con `localhost` y `127.0.0.1`; las direcciones explícitas y los dominios externos conservan su esquema. El test de normalización cubre ambos hosts. |
| QF-003 | Entorno visual local | `captura_pantalla` de tipo **ventana** para `Google Chrome` indicó que no hay ventana visible. El intento de iniciar Vite aislado de Supabase real falló al abrir los puertos 5173, 5189 y 0. No se usó captura de tipo URL ni Playwright. |

## Probado

- MCP de Quimera: respuesta del puente UI y disponibilidad de ventanas para Quimera y Chrome. No se llamó ninguna herramienta MCP que mutara objetivos, tareas o cuentas.
- `bun test src` en `prototipo/`: **289 correctos, 0 fallos** (62 archivos). Incluye servicios, estados, componentes y lógica del navegador en Svelte.
- `bun run check`: **0 errores y 0 advertencias**; ningún archivo de código supera 950 líneas.
- `bun run build` y `bun run build:movil`: ambas compilaciones correctas. La compilación móvil cubre empaquetado web, no ejecución Android.
- `git diff --check`: sin errores de formato.
- Se intentó `cargo test --offline -p browser-core` en `navegador/`; Cargo se detuvo antes de compilar porque falta `accesskit v0.22.0` en la caché. No se descargó nada.

## No probado

- Recorrido interactivo de entrada, sesión, ventanas, dock, proyectos, tareas, chat, fases, ajustes, reuniones, reportes, biblioteca, portal público, temas y accesibilidad: QF-001 impidió leer o accionar la UI.
- Navegación real, pestañas, historial, renderizado y protecciones del navegador integrado: no hubo ventana nativa disponible. El cambio de dirección solo quedó verificado con test y compilación.
- Uso real en Android, cámara, QR, vinculación y notificaciones: no había dispositivo o emulador de prueba; solo compiló el frontend móvil.
- Suite Rust del motor del navegador: la dependencia ausente impidió ejecutarla offline. No se ejecutaron pruebas contra servicios reales, ni flujos que envían formularios o consumen cuota.

## Dudas para la próxima sesión

- Confirmar que la app Tauri de desarrollo está abierta y visible, y que su webview responde antes de repetir `ui_snapshot`.
- Aclarar por qué este entorno informa todos los puertos locales probados como ocupados; hace falta un servidor local aislado para probar la UI con Chrome sin conectar Supabase real.
- Repetir `cargo test --offline -p browser-core` cuando la dependencia ya esté disponible localmente, sin descargarla durante esta auditoría.
