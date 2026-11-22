# P01N — Entregas revisables del host nativo

Cada entrega parte del resultado verificado de la anterior. La versión Tauri
actual conserva sus datos y comportamiento mientras se desarrolla el host en
`navegador/`. Cada cambio tiene diff, pruebas, capturas y límites propios.

| Entrega | Alcance y archivos esperados | Criterio de aceptación |
| --- | --- | --- |
| P01N-1 | Dos prototipos descartables Slint y winit+AccessKit, informe de licencia/accesibilidad/medidas. | Decisión de toolkit mediante ADR actualizado; 5 corridas release por SO, teclado, IME, NVDA/VoiceOver o bloqueo explícito. |
| P01N-2 | `host-native` crea ventana, event loop, temas y escala; adaptador de accesibilidad. | Abre/cierra, foco y 1100×700/1440×900 en Windows y macOS; sin WebView en árbol o dependencias. |
| P01N-3 | Extraer contratos de estado y comandos de `src-tauri` a crate Rust compartido, sin cambiar Tauri. | Pruebas de contratos de proyecto, auth y errores pasan en ambos hosts; datos existentes intactos. |
| P01N-4 | Lienzo nativo, selección/pan/zoom, menú contextual de fondo y proyecto. | Paridad con `Flujo.svelte`, `menu.ts` y pruebas de gestos/teclado; capturas y lector de pantalla. |
| P01N-5 | Navegación global, barra lateral, proyectos, chats y estado persistente. | Abrir/cambiar proyecto y chat, reiniciar y recuperar estado; prueba con perfil copia, sin tocar perfil real. |
| P01N-6 | Panel, trabajos, reuniones, Escucha, transcripciones y biblioteca de casos. | Matriz de pantallas y estados vacíos/error; recorrido funcional sin datos simulados. |
| P01N-7 | Adaptadores de Supabase, login, tokens, servidor local, Fiber, objetivos y eventos. | Login, proyecto, chat y misión de prueba aislada con autorización ya establecida para consumo de cuota; cancelación y errores sin bloquear ventana. |
| P01N-8 | Empaquetado, migración de perfil y retirada de Tauri del producto nuevo. | Builds Windows/macOS, regresión de datos y accesibilidad, árbol sin WebView, 5 repeticiones de memoria/CPU/arranque y rollback documentado. |

P01N-3 y P01N-4 pueden prepararse en paralelo solo con propietarios de archivos
distintos. El motor `browser-core` sigue independiente; su UI no entra antes
de P01N-8 y P02/P03. Ninguna entrega implementa adblock o render de páginas.
