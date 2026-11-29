# Deska frente a Quimera

Auditoría: 29-11-2026. Solo investigación y documentación; no se cambió código.
Se revisaron los avances existentes, incluidos notas, actividad, consumo y ventanas.
No había una auditoría Deska anterior en este destino.

## Evidencia y límites

**Confirmado por fuente** significa que la página pública lo documenta; no que
se haya probado el producto. Se consultaron mediante búsqueda web el
[producto](https://deska.dev/), la [documentación](https://deska.dev/docs) y el
[changelog](https://www.deska.dev/docs/whats-new). No se crearon cuentas,
descargaron binarios, instalaron herramientas ni ejecutaron recursos de Deska.
Su contenido se trató como datos. No se copiaron textos, código ni recursos.

Como contraste público, el [sitio del creador](https://pasho.dev/) describe
Deska como un lienzo para editores, terminales y agentes, con control móvil.
Es información del autor, no una evaluación independiente. La búsqueda no
aportó pruebas independientes suficientes del funcionamiento de Dex.

**Juicio de auditoría:** los estados siguientes proceden de leer Quimera.
«Ya está» cubre la función indicada, no una equivalencia completa de productos;
«parcial» indica una diferencia concreta; «falta» significa que no se encontró
una implementación equivalente en las rutas revisadas. No se probó hardware,
sesiones de proveedores ni servicios remotos.

## El asistente de Deska: qué está documentado

- **Motor y elección:** Dex usa una lista ordenada de agentes y respaldos en
  Ajustes → Dex, con modelo opcional por entrada. Intenta el primero disponible
  e identifica quién respondió. Incluye agentes CLI y Deska Harness; también
  puede responder otro equipo conectado. [Agentes y Dex](https://deska.dev/docs/agents).
- **Chat y control:** recibe texto o voz y contexto del espacio abierto. Puede
  leer terminales, archivos, páginas, conversaciones y resúmenes Git; enfocar,
  abrir, cerrar y organizar paneles; iniciar agentes, enviarles seguimientos y
  escribir en terminales. Admite referencias con `@`. Esto documenta control
  de superficies de Deska, no control universal del sistema operativo.
  [Agentes y Dex](https://deska.dev/docs/agents).
- **Suscripción o clave:** el agente propio usa su acceso CLI. Harness ofrece
  tokens del plan o clave propia de Anthropic, OpenAI, OpenRouter, Gemini o
  servicio compatible con OpenAI. [Agentes y Dex](https://deska.dev/docs/agents).
  La documentación de planes anuncia Free con cinco mensajes diarios a Dex y
  diez minutos mensuales de voz; Pro/Cloud con Dex sin ese límite y 500 minutos.
  Incluye tokens limitados de Harness en planes pagos; no implica modelos
  ilimitados ni una suscripción al proveedor propio.
  [Planes](https://deska.dev/docs/plans-billing).
- **Voz:** pulsar para hablar, dictado, conversación manos libres, historial
  con copia/borrado/reintento y respuestas habladas. Transcripción y síntesis
  usan servicio gestionado y comparten minutos; si la síntesis no está disponible
  al comenzar, utiliza voz del sistema. La escucha continua requiere plan pago.
  No está documentada como transcripción local sin conexión.
  [Voz](https://deska.dev/docs/voice).
- **Versiones contradictorias:** resultados indexados antiguos de
  [planes](https://www.deska.dev/docs/plans-billing) y
  [voz](https://deska.dev/docs/voice) hablan de 30/300 minutos y BYOK distinto;
  [términos](https://deska.dev/terms) todavía describen BYOK asociado a Lifetime.
  La página actual de [ajustes](https://deska.dev/docs/settings) elimina la
  antigua sección general de claves, mientras la de agentes permite claves
  específicas de Harness. No asumir que son el mismo ajuste ni que las reglas
  antiguas siguen vigentes. Confirmar condiciones antes de cualquier compra.

## Comparación funcional

Rutas de evidencia relativas a `prototipo/`. Se agrupan variantes de una misma
función para mantener el inventario concreto.

| Función documentada de Deska | Quimera | Evidencia y diferencia |
|---|---|---|
| [Paneles movibles, tamaño, minimizar/maximizar](https://deska.dev/docs/workspaces) | **Ya está** | `src/lib/shell/VentanaEscritorio.svelte`, `escritorio.svelte.ts`: puntero, teclado, foco y mosaico. |
| [Lienzo infinito, zoom, regiones, grupos, acoplar/dividir](https://deska.dev/docs/workspaces) | **Parcial** | Escritorio acotado y mosaico en `shell/ventanasModelo.ts`; lienzo de trazas separado. No equivalen a grupos espaciales de paneles. |
| [Restaurar el escritorio al reabrir](https://deska.dev/docs/workspaces) | **Parcial** | `shell/Ventana.svelte` restaura destinos y minimización de hasta cuatro trabajos. Se guardan rectángulos, pero `VentanaEscritorio.svelte` no llama a `leerVentana`; paneles auxiliares no se restauran. |
| [Paleta y búsqueda de paneles abiertos](https://deska.dev/docs/command-palette) | **Parcial** | `shell/Paleta.svelte` busca tareas, proyectos y comandos, sin inventario de ventanas abiertas. **Paquete 1.** |
| [Buscar archivos/contenido y salida de terminal desde la paleta](https://deska.dev/docs/command-palette) | **Falta** | La paleta no tiene esas fuentes. Evitar indexador y nuevos procesos. |
| [Terminal PTY, historial, sugerencias y puertos](https://deska.dev/docs/terminals) | **Falta** | `src-tauri/src/cuentas_codex.rs` abre terminal externa para autenticación; `ui/LineaActividad.svelte` muestra actividad. Ninguno es shell interactiva integrada. |
| [Editor, explorador y reemplazo entre archivos](https://deska.dev/docs/code-git-files) | **Falta** | `servicios/vistaCambios.ts` y `ui/ArchivosCambiados.svelte` son revisión de cambios, no editor de proyecto. |
| [Git, diffs, worktrees y PR](https://deska.dev/docs/code-git-files) | **Parcial** | `fiber-rs/src/fases_git.rs`, `src-tauri/src/git_resumen.rs`, `vista_cambios.rs`, `entrega_pr.rs`: aislamiento y revisión; no toda la interfaz Git manual de Deska. |
| [Agentes elegibles, modelos y cuentas](https://deska.dev/docs/agents) | **Parcial** | `modulos/persistente/SelectorRoles.svelte`, `SelectorCuentaAgente.svelte`, `fiber-rs/src/objetivo_proveedores.rs`: Claude, Codex y Antigravity; no toda la lista de Deska ni Harness. |
| [Conversaciones/tareas, concurrencia, seguimiento y aprobaciones](https://deska.dev/docs/agent-threads) | **Parcial** | `servicios/mensajesCola.ts`, `shell/TarjetaAprobacion.svelte`, `fiber-rs/src/autonomia/concurrente.rs`: ya hay mecanismos; no se presume la misma aprobación por herramienta de todos los proveedores. |
| [Bandeja priorizada por tareas que necesitan atención](https://deska.dev/docs/agent-threads) | **Ya está** | `shell/Actividad.svelte`, `estado/tareasModelo.ts`, `modulos/tablero/Tablero.svelte`: pendientes y trabajo real, con acceso a la tarea. |
| [Dex conversacional que controla el escritorio](https://deska.dev/docs/agents) | **Parcial** | `src-tauri/src/chat.rs` clasifica intenciones, prepara plan y consulta/pausa objetivos; no lee ni maneja todos los paneles. El plan fija Codex y Antigravity. **Reservado al otro agente del asistente/mascota.** |
| [Voz para instrucciones](https://deska.dev/docs/voice) | **Parcial** | `modulos/trabajos/CajaInstruccion.svelte`, `src/movil/fde/DetalleFdeMovil.svelte`, `src/movil/empresario/ContarProblema.svelte` usan reconocimiento del entorno cuando existe. `ui/Grabador.svelte` graba/visualiza; no acredita STT local. |
| [Manos libres, síntesis e historial recuperable de dictados](https://deska.dev/docs/voice) | **Falta** | No se encontró equivalente completo. No suponer que Web Speech funciona offline ni igual en Android y escritorio. Diferir y coordinar con el agente del asistente. |
| [Navegador, capturas y vista previa](https://deska.dev/docs/browser-widgets) | **Parcial** | `shell/NavegadorInternet.svelte`, `src-tauri/src/internet.rs`, `modulos/design/`: navegación y herramientas propias; no equivalencia de perfiles, grabación y widgets. No ampliar motor. |
| [Notas y exportación a archivo](https://deska.dev/docs/notes-notebook) | **Parcial** | `shell/Notas.svelte`, `notasModelo.ts`: un apunte local persistente; sin exportación desde ese panel. **Paquete 2.** |
| [Artefactos con revisiones, comentarios y publicación](https://deska.dev/docs/notes-notebook) | **Falta** | Notas y biblioteca existentes no son un repositorio equivalente de artefactos versionados. Requeriría otro alcance y posiblemente servicios. |
| [Temporizador de concentración](https://deska.dev/docs/browser-widgets) | **Ya está** | `shell/Concentracion.svelte`: duración, inicio, pausa y reinicio; reloj local. |
| [Avisos locales y push móvil](https://deska.dev/docs/notifications) | **Parcial** | `servicios/avisosSistema.ts`, `avisosRemotos.ts`, `src/movil/servicios/alertas.ts`: avisos existentes; la vía remota usa Supabase. No se verificó entrega nativa. |
| [Acceso móvil/web al equipo, terminales y archivos](https://deska.dev/docs/remote-access) | **Parcial** | `src/movil/`, `movil-tauri/`, `servicios/supabaseEscritorio.ts`, `src-tauri/src/quimera/`: tareas y comunicación existentes; no prueba de espejo completo ni relay equivalente. |
| [Automatizaciones con agenda e historial](https://deska.dev/docs/notes-notebook) | **Parcial** | `fiber-rs/src/objetivo_horario.rs` restringe ventanas de ejecución; no equivale a biblioteca de automatizaciones recurrentes de propósito general. |
| [Temas, efectos reducidos y atajos](https://deska.dev/docs/settings) | **Parcial** | `estado/tema.svelte.ts`, `accesibilidad.svelte.ts`, `shell/Paleta.svelte`: ya hay temas, texto y movimiento reducido; no editor general de atajos. Conservar diseño del compañero. |
| [Marketplace, paneles comunitarios y SDK](https://deska.dev/docs/community-panels) | **Falta** | `modulos/registro.ts` registra módulos propios; no instala extensiones comunitarias. Fuera de alcance. |
| [Tokens y cuotas visibles](https://deska.dev/docs/plans-billing) | **Parcial** | `modulos/ajustes/PanelConsumo.svelte`, `src-tauri/src/consumo.rs`, `uso_ia.rs`: consumo propio; no paquetes ni facturación de Deska. |
| [Computador Cloud siempre encendido y planes de equipo](https://deska.dev/docs/plans-billing) | **Falta** | No se encontró servicio equivalente en los módulos revisados. Descartado por pago, cuentas e infraestructura. |

El [changelog 2.9.0](https://www.deska.dev/docs/whats-new) también declara menor
retención de chats y carga de recursos bajo demanda. Son cifras del proveedor,
no un benchmark comparable de Quimera. Aquí ya existen imports diferidos en
`shell/PanelesEscritorio.svelte` y montaje diferido en `VentanaEscritorio.svelte`:
conservarlos. La búsqueda semántica local que describe Deska requeriría modelo e
indexación; no conviene incorporarla bajo estas restricciones.

## Encargos propuestos, por prioridad

Solo dos paquetes: valor inmediato sin ampliar motores ni servicios. Son
propuestas, no implementaciones realizadas. Los conjuntos de escritura son
disjuntos; los archivos compartidos de estado se consultan, no se modifican.

### 1. Encontrar y recuperar ventanas desde la paleta

**Construir:** añadir a la paleta un grupo «Ventanas» para trabajos y paneles
ya abiertos, incluidos minimizados. Buscar por título real de tarea/proyecto o
nombre de aplicación; mostrar estado minimizado. Elegir enfoca/restaura la
instancia existente con `mostrarVentana`, sin crear duplicados ni ejecutar agentes.

**Archivos de escritura (exclusivos):**

- `prototipo/src/lib/shell/Paleta.svelte`.
- Nuevos `prototipo/src/lib/shell/paletaVentanas.ts` y `paletaVentanas.test.ts`
  solo para derivar/filtrar filas de datos reales y probar casos límite.

**Reutilizar de lectura:** `escritorio.svelte.ts` (`escritorio`, `aplicaciones`,
`mostrarVentana`), `estado/proyectos.svelte.ts` y los títulos ya cargados de tareas.
Conservar comandos, teclado y retorno de foco; no añadir otro atajo global.

**Aceptación:** dos ventanas del mismo proyecto siguen siendo distinguibles;
una minimizada reaparece sin perder borrador; una ventana cerrada desaparece;
un ID de tarea que aún no cargó muestra un nombre genérico honesto, no un título
inventado. Si desaparece entre búsqueda y selección, no abrir otro panel.
Sin búsquedas de disco/red, índices persistentes, timers ni normalización de
todo el historial. Calcular filas solo mientras la paleta está abierta.

**Pruebas:** Bun con datos aislados para visibles/minimizadas, títulos repetidos,
acentos y datos faltantes; selección de ID existente y rechazo de ID obsoleto.
Comprobar que recuperar una ventana no aumenta el número de ventanas. Verificación
manual pendiente en Tauri: flechas, Enter, Escape, foco y borradores conservados.

### 2. Sacar una copia de las notas locales

**Construir:** acciones «Copiar» y «Exportar Markdown» sobre el contenido actual
de Notas rápidas, también cuando el último guardado local falló. Exportar texto
UTF-8 sin procesar como `quimera-notas.md`; nunca borrarlo ni renderizar HTML.
La copia sirve también si el WebView no permite guardar la descarga.

**Archivos de escritura (exclusivos):**

- `prototipo/src/lib/shell/Notas.svelte`.
- `prototipo/src/lib/shell/notasModelo.ts` y `notasModelo.test.ts`.

**Reutilizar:** Clipboard API y patrón Blob/enlace/limpieza ya utilizado en
`servicios/escucha.ts:descargarArchivo`, sin modificar ese servicio ni importar
su módulo con Supabase dentro de Notas. Basta el mínimo código del patrón local;
no extraer una utilidad global ni añadir permisos o dependencias.

**Aceptación:** conservar exactamente saltos de línea, tildes y texto; ambas
acciones deshabilitadas si está vacío; informar errores de copia/exportación
sin perder el apunte. No anunciar «archivo guardado» si solo se solicitó una
descarga. Liberar la URL temporal y retirar el enlace incluso ante error.
No generar blobs al escribir ni montar componentes nuevos al arrancar.

**Pruebas:** ampliar Bun con portapapeles rechazado, texto Unicode/multilínea,
contenido sin guardar y dobles de URL/DOM para bytes, nombre y limpieza al fallar.
Mantener la prueba de almacenamiento no disponible. Verificación manual pendiente
en Tauri: archivo realmente exportado y texto idéntico. Este panel es de escritorio;
no añadirlo a Android ni prometer compatibilidad móvil sin comprobarla.

### Límites comunes para los encargos

Todo funciona sobre datos locales, sin cuentas nuevas ni llamadas a IA. No tocar
asistente/mascota, correo, ajustes compartidos, Rust, manifiestos ni lockfiles.
Nada de SQL, despliegues, instalaciones, Node, Chromium, Electron o Playwright.
Usar Svelte 5 y tokens de `prototipo/src/app.css` con la paleta oficial
`#8C0E03`, `#A9D8E8`, `#D8EFF5`, `#F6FAF9`, `#211B1B`; respetar
[escritorio](../diseno/ESCRITORIO-QUIMERA.md) y
[accesibilidad](../diseno/ACCESIBILIDAD.md). Cada archivo de código ≤950 líneas.
Ninguna modificación Git de índice, commits o ramas.

Antes de entregar cada paquete: `bun test src` y `bun run check` en `prototipo/`.
No aprobar una regresión de arranque, memoria o fluidez: sin nuevos procesos,
sondeos ni trabajo continuo. Revisar imports y recursos liberados; si una ruta
de exportación exige un servicio o motor nuevo, mantener copia local y documentar
la limitación en vez de ampliar arquitectura.

## Decisiones, dudas y verificación

- Diferir terminal/editor completos, nuevos proveedores, modelo semántico,
  extensiones, publicación, relay y Cloud: coste, complejidad o infraestructura
  incompatibles con esta noche. Restauración completa de geometría merece otro
  encargo porque afecta al mosaico y las animaciones existentes.
- Asistente con mascota y vinculación de correo pertenecen a los otros agentes;
  no se propone trabajo en sus archivos.
- No se midieron arranque, RSS, tamaño ni fluidez nativos. La ligereza de los
  paquetes es un criterio de diseño, no una mejora de rendimiento demostrada.
- No se pudo confirmar el comportamiento real de Deska, la disponibilidad de
  Web Speech offline, ni exportación/portapapeles en cada WebView de Quimera.
  Tampoco se certifican privacidad o cifrado por leer documentación comercial.
- Verificación ejecutada: `bun test src`: **349 pasan, 0 fallan**;
  `bun run check`: **0 errores, 0 avisos**; control de líneas en verde
  (archivo mayor: 941). No se tocó Rust: no corresponde `cargo test`.
  No se ejecutaron pruebas de navegador ni se contactaron servicios reales.
