# ADR 0001 — Sustituir el host Tauri/Svelte

Estado: **aceptada la migración; toolkit pendiente de prototipos** (P01, 20-11-2026).
Base examinada: `d22897f`, rama `navegador/fase-1`.

## Contexto

Quimera usa Svelte 5 dentro de Tauri 2. En Windows, Tauri usa Edge WebView2;
en macOS usa WKWebView/WebKit. El arranque actual registra comandos Rust en
`prototipo/src-tauri/src/lib.rs`, llama al servidor local y a Fiber, mientras
`prototipo/src/lib/modulos/registro.ts` monta las pantallas Svelte. La meta del
producto excluye esos motores también para la interfaz de Quimera. Una vista de
página propia dentro del host Tauri no cumpliría la meta.

## Decisión

Crear un ejecutable de host en Rust, sin Tauri ni WebView, que consuma la lógica
existente mediante contratos Rust tipados. Conservar `fiber-rs`, `servidor-rs`,
identificador `cr.castor.fde`, formato de datos y rutas de perfil hasta que una
migración versionada y probada requiera cambiar alguno. Mantener la versión
Tauri como producto anterior separado durante la transición. Para desarrollo
del host experimental en Windows se elige Slint 1.16.1 tras P01N-1, con
evidencia en `p01n-1-comparacion.md`. La adopción para distribución sigue
condicionada a licencia, NVDA, IME, DPI y macOS/VoiceOver.

El navegador seguirá siendo una biblioteca con feature `navegador` apagada por
defecto, inicializada al abrirla, con contenido remoto fuera de la UI confiable.
La privacidad inicial es Estándar; cada solicitud pasa la política antes de
salir a red. El contador de bloqueos será exacto por decisión; datos y tiempo
ahorrados serán estimaciones. JavaScript queda aplazado hasta después de DOM,
estilo, layout, render y eventos. El aislamiento por proceso de contenido se
decidirá y verificará antes de distribución general; la UI nativa no ejecuta
HTML remoto.

## Opciones para el host

| Opción | Encaje y costo de implementación | Accesibilidad | Estado |
| --- | --- | --- | --- |
| Slint con backend winit y renderer software/FemtoVG | Widgets declarativos Rust y backend multiplataforma; portar pantallas y canvas exige adaptar modelos y probar el costo de imágenes o dibujo personalizado. Sin WebView en esta configuración. Licencia GPLv3, royalty-free con atribución o comercial: confirmar términos del producto antes de adoptarla. | Su feature `accessibility` está activada por defecto e integra APIs del SO; verificar NVDA y VoiceOver con controles reales, no inferir cobertura del canvas. | Candidato principal para prototipo, sin compromiso de adopción. |
| winit + renderer propio + AccessKit | Ventana/eventos Windows/macOS, control directo del canvas y futura display list. Hay que construir widgets, foco, texto/IME, menús y árbol accesible; costo de ingeniería alto. `winit` por sí solo no dibuja. | AccessKit permite un árbol semántico, que habría que mantener para cada control y región. | Candidato de control y reserva si Slint no sirve. |
| iced | UI Rust multiplataforma y arquitectura de mensajes; portar el canvas y render propio exige prueba. | La integración de lector de pantalla sigue abierta en el proyecto; la accesibilidad requerida bloquea adoptarlo sin evidencia práctica. | Descartado para P01N-1 salvo cambio verificado. |
| egui/eframe | Iteración veloz, pero UI de modo inmediato y renderer propio elevan el trabajo de integración con un documento accesible. | La documentación describe soporte de lector de pantalla experimental y, en eframe, solo web. | Descartado para host final hoy. |

**Evidencia técnica consultada:** [versiones de WebView de Tauri](https://v2.tauri.app/reference/webview-versions/), [winit y su límite de dibujo](https://docs.rs/winit/latest/winit/), [backends y accesibilidad de Slint](https://docs.slint.dev/latest/docs/rust/slint/docs/cargo_features/), [licencias de Slint](https://slint.dev/faqs), [estado de accesibilidad de iced](https://github.com/iced-rs/iced/issues/552), [egui screen_reader](https://docs.rs/egui/latest/egui/struct.Options.html). Son evidencias documentales, **no prototipos medidos**. Se revisarán licencia, versiones y comportamiento en P01N-1.

## Costos y riesgos concretos

- `tauri::AppHandle` aparece en comandos, rutas, eventos y arranque. La lógica
  de dominio debe salir de esos adaptadores sin cambiar su contrato observable.
- Svelte guarda estado y llama a `invoke`; la migración requiere inventario de
  pantallas, persistencia local, auth, Supabase, Fiber y errores antes de retirar
  el frontend. `@xyflow/svelte` dibuja el lienzo; recrear sus gestos y foco es
  trabajo propio de P01N, no del motor de páginas.
- Slint puede introducir costo de binario/render y condiciones de licencia;
  winit+AccessKit implica mucho código y riesgo de accesibilidad. El dato
  decisivo será un prototipo medido con controles y canvas, no la reputación.
- La presencia de WebView2 en procesos del host actual debe verificarse con
  árbol de PID. El release nativo se auditará por dependencias y procesos.

## Criterios de selección y salida

P01N-1 construirá dos ejecutables mínimos con la misma ventana 1440×900,
barra, menú de fondo, texto editable y canvas de 100 nodos, sin red ni Fiber.
Cinco arranques por opción y plataforma con binario release; Private Bytes,
Working Set, CPU en reposo, tiempo hasta ventana y tamaño. Se comprobará
teclado, foco, IME, escala 125/200 %, tema, NVDA en Windows y VoiceOver en
macOS. Se registrará evidencia de licencias y de ausencia de WebView. Si
ninguna opción supera acceso y costo, se cambia la decisión antes de portar.

La salida de P01N exige paridad funcional de Quimera y datos, build Windows y
macOS sin dependencias Tauri/WebView y una nueva línea base. No autoriza
publicación, push ni PR por sí misma.
