# Estado de Quimera

## Traspaso 2026-12-14 19:40 — demo de mañana: `radar-wifi` (leer primero)

El usuario presenta Quimera el 2026-12-15. Responderle en español neutro con «tú». Quimera construye la app; la sesión solo prepara el pedido y la lanza.

**Qué es:** app «¿Quién está en mi wifi?»: radar, categorías con iconos (móvil, PC, consola, TV, impresora…), avisos de desconocidos, medidor de consumo de ESTA Mac y semáforo «Protege tu red». Prioridad: que funcione, que consuma poco, que se vea muy bien.

**Stack decidido:** Bun + TypeScript + Svelte 5 + Vite, sin Node, Rust ni Tauri. Se pasó a Bun porque el instalador de Quimera mete las librerías de Rust en `package.json` y da 404. Swift tampoco sirve: el motor no acepta `swift test`.

**Pedido completo:** `/Users/osari/Library/Application Support/Claude/side-session-notes/local_6fc73c32-c880-46b9-8ca8-df30ea9873f4/radar-wifi-pedido.md` (incluye la regla: las cinco fases con area `otro`, para que no falle la validación).

**Estado en Quimera:** Apps → Nueva app, abierto, nombre `radar-wifi`, tipo Escritorio, pedido Bun ya cargado. NO autorizado ni enviado a revisión; sin fases. Carpeta `~/Quimera/Apps/radar-wifi` creada (puede tener restos `.quimera-deps` del intento con Rust). Implementa y supervisa Gravity (agy); planifica Codex, cuenta predeterminada (se renueva a las 22:16). `rust-pro` quedó instalada y ya no hace falta.

**Siguiente paso:** marcar la autorización → «Revisar pedido con IA» → comprobar que la especificación conserva la regla de áreas → «Planificar» → revisar fases y lanzar. No instalar skills ni cerrar la ventana mientras planifica. La primera autorización se desmarca sola si se crea la carpeta.

**Cómo ver y pulsar la app:** corre en desarrollo desde `/Users/osari/Documents/Castor` con puente de UI (`~/Library/Application Support/cr.castor.fde/ui-bridge.json`, el mismo del MCP `quimera_mcp`, que no está conectado): POST `/ui` con `{"accion":"snapshot"|"texto"|"click"|"escribir"}`. Los desplegables no se pueden cambiar así. No tocar ese checkout ni reiniciar la app.

**Ramas sin unir (no unir mientras haya algo corriendo):**
- `claude/gallant-heyrovsky-945284`: asistente por pantallas, fallo de la autorización, botón «Actualizar recomendaciones» y skills opcionales (`ac34986d`, toca Rust). Reportado por esa sesión, no probado en la app.
- `claude/planificador-sin-fallos-6c6464`: reintento con el error, reglas al planificador y corrección automática; además, encargos aprobados sobre Cargo/instalador y planificación reanudable (mensaje en cola, sin confirmar lectura). En curso.

**Última sesión documentada:** 2026-11-25 (MCP, puente de UI, rondas de Codex, cuentas multiagente): `docs/SESION_2026-11-25_mcp_ui_cuentas.md`.

## Navegador propio — P01 (rama `experimentos/servo-lodge`)

La línea base de `d22897f` y la migración obligatoria del host se documentan
en `docs/navegador/memory-budget.md` y `docs/navegador/adr-0001-host-nativo.md`.
El desglose revisable de P01N está en `docs/navegador/p01n-entregas.md`.
**Hecho y verificado:** 17 pruebas de `src-tauri`, 133 de `fiber-rs`, 168 de Bun, svelte-check,
build frontend/release, cinco mediciones Windows del árbol aislado (mediana
152.89 MiB Private Bytes a 60 s) y controles del workspace Rust de reserva. **Abierto:**
línea base macOS.
P01 no incorpora motor, bloqueo
ni UI del navegador. El plan preexistente en `plans/` se conserva intacto.

## Navegador propio — avance P01N/P02/P03/P04 experimental (2026-11-20)

- P01N-1: Slint y winit+AccessKit medidos cinco veces en Windows. Slint elegido
  provisionalmente para el shell por entrada de texto y UI Automation; informe
  en `docs/navegador/p01n-1-comparacion.md`. NVDA, IME real, DPI y macOS siguen
  pendientes.
- P01N-2: `host-native` abre ventana Slint sin WebView, con tema y campo de
  texto. La versión anterior a la regla de «solo terminal» se inspeccionó en
  claro/oscuro y aceptó texto Unicode por UI Automation.
- P02/P03: `browser-core` tiene HTTP(S) acotado, cancelación, redirects
  revisados, TLS, GPC, gzip/Brotli/deflate y extracción HTML básica. Prueba
  HTTPS real hasta título y texto pasó; ver `docs/navegador/p02-p03-motor.md`.
- P04 parcial: feature `navegador` apagada por defecto, vista de hasta cinco
  pestañas con URL, historial, recarga y parar; texto/enlaces como datos. Pruebas
  locales y Clippy pasan. Falta la inspección visual de esta versión, y el
  Quimera real sigue sin migrar al host. Ver `docs/navegador/p04-vista-basica.md`.
- P05 parcial: lista MIT fijada de 2 893 dominios para documentos y redirects,
  contador acumulado y excepciones reversibles en Rust. Almacén por hash con
  recuperación y descarga oficial probados por separado; faltan enlace con perfil,
  control de excepciones en UI y subrecursos. Ver
  `docs/navegador/p05-bloqueo-inicial.md`.
- P06 parcial: DOM, CSS y layout acotados conectados a la vista estática de
  Lodge en Slint, con cajas de texto y fondos por pestaña. Compila; falta
  inspección visual de esta versión y numerosas funciones web. Ver
  `docs/navegador/p06-vista-estatica.md`.
- Servo 0.8 se integró como prueba separada: el botón de Lodge le pasa la URL y
  abre una ventana Winit propia. `example.org` llegó a renderizarse. La ventana
  no se incrusta en Slint ni comparte pestañas/perfil. Se midieron ~242 MiB de
  Working Set en una sola observación debug; no es una comparación de RAM.
- P05–P13 y P01N-3…8 no están terminados. No distribuir ni describir como
  navegador privado/completo.

> **Rama `castor-v0.0.2` = base limpia (2026-11-20).** Es la línea de trabajo de Osarii y su compañero para las mejoras del producto final. Parte de `fiber-rust` (incluye trabajo persistente, Escucha, plantillas, chat de orquestación y la corrección de Windows) sin maquetas ni informes de agentes. Contexto del código: `docs/ARQUITECTURA.md`; cómo correr: `docs/EMPEZAR.md`. Lo que sigue más abajo es el historial de cierre de `fiber-rust`; trátalo como referencia, no como lista de tareas.
> Pendientes reales al abrir esta base: probar el chat de punta a punta en la app; autocompletar `repo`/`base_commit` en el chat; API de control local + servidor MCP; espejo de objetivos a Supabase (opcional); corregir/diagnosticar el arranque en Windows; dividir `Escucha.svelte` y `EscuchaPublico.svelte` (>950 líneas).

Actualizado: 2026-11-20. Se revisa al abrir cada sesión. Máximo dos frentes en curso.

## Objetivo de "terminado"
Una misión real corre de punta a punta, con agentes reales (Claude Code, Codex, agy) y veredicto del auditor, dentro de la app Quimera (Tauri), todo conectado y funcionando, en macOS y Windows.

Se comprueba así: desde la app se lanza una misión, se ven los eventos en vivo, el auditor emite PASS/REPAIR/BLOCK derivado de su salida real, queda evidencia en disco y la misión se puede cancelar. Sin Node en nada de lo empaquetado.

## Reparto actual (el asistente solo verifica, no construye)
- agy: sexta tanda en `prototipo/fiber-rs` (diff real al auditor, comando de pruebas fijado por Fiber, cancelación que mata al hijo). Prompt: carpeta de notas, `prompt-agy-sexta-tanda.md`. Lo lanzó el usuario; falta su reporte.
- Codex (por `codex exec`, sandbox workspace-write): integración en `prototipo/src-tauri`. Informe esperado en la carpeta de notas, `codex-integracion-informe.md`; registro en `codex-integracion.log`. Puede no haber podido hacer commit por el sandbox.
- Verificado: quinta tanda (52 pruebas, clippy limpio) y `cargo check` de fiber-rs en la PC Windows (sin residuos).
- Verificado (sexta tanda): 54 pruebas, clippy limpio en macOS; `cargo check --all-targets` OK en la PC Windows, sin residuos. Falta probar la cancelación real (`TerminateProcess`) en Windows.
- **Misión real mínima en macOS: PASS real (corrida 11, 2026-11-20).** `fiber-rs mision` corrió de punta a punta: Claude supervisor, Codex y agy implementadores, pruebas en candidato aislado, Claude auditor con PASS (4 invocaciones). Verificado fuera de Quimera: `cargo test` en el repo desechable pasa 2/2. Comandos: `ORCHESTOR_AGY_KEYCHAIN_CLI=1` (aceptado por el usuario) y stdin cerrado.
- Huecos que destapó el camino (todos arreglados y commiteados, 67–70 pruebas en fiber-rs, clippy limpio en fiber-rs y src-tauri): caché Darwin para Claude, Codex y agy (agy además `~/.gemini` y llavero opt-in); stdin nulo en los hijos; `git status -z` sin perder el primer carácter; timeout real (SIGTERM, 5 s, SIGKILL al grupo), límite de salida 8 MB y entorno mínimo; pruebas en worktree candidato con TMPDIR propio; sonda de canario previa (red con oyente local); alcance auditado por delta de cada invocación; Codex con su sandbox nativo en macOS (decisión del usuario: sandbox-exec anidado lo rompe).
- Pendiente: (1) `cargo check` de `src-tauri` y `fiber-rs` en la PC Windows (cambios nuevos en isolation/windows.rs: stdin NUL, timeout; la sonda de red usa `nc -G`, solo macOS, en Windows falla cerrado); (2) probar `TerminateProcess` real; (3) lanzar una misión desde la app Tauri; (4) el timeout en Windows aún no está probado.
- **Misión real desde la app Quimera: VERIFIED con PASS (2026-11-20, corrida 343f1ba9).** Lanzada con «Lanzar» en el detalle del trabajo (Tauri, macOS): Claude supervisor, Codex, agy y Claude auditor, 4 invocaciones, 72 s, `cargo test` pasa 2/2 en el repo desechable. Hay traza en vivo (`progreso_fiber`, `start_ms`/`end_ms` por recibo, `TrazaAgente.svelte`). Variables necesarias: `ORCHESTOR_SUPABASE_URL/ANON_KEY`, `ORCHESTOR_MISSION_MANIFEST`, `ORCHESTOR_MISSION_CODEX_HOME=$HOME/.codex`, `ORCHESTOR_CLAUDE_BIN/CODEX_BIN/AGY_BIN`, `ORCHESTOR_AGY_KEYCHAIN_CLI=1`; esquema Supabase `cambios-06.sql` y `cambios-07.sql`. Antes de repetir: `git checkout -- src` en el repo desechable. Cerrado después (commits 78e9c35 a eaf6d75): enlace proyecto↔trabajo guardado como evento `enlace_proyecto` en `eventos_trabajo` (selector «Vincular a un trabajo» en la vista de proyecto y trabajo «Quimera · proyecto» al crear desde una propuesta), clave única en Reuniones, botón «Cerrar sesión» en la barra, traza sin parpadeo. Las sesiones y proyectos «demo» y «ferretería» se traspasaron en `cuentas.db` al dispositivo «Equipo Quimera» (copia: `cuentas.db.bak-antes-traspaso`). Pendiente: piloto de misión con un requisito real de la ferretería (gasta cuota, pedir visto bueno) y elegir plantilla de partida (ver conversación: no hay plantilla Svelte famosa de menos de 6 meses).
- Pendiente después: revisar ambos reportes, correr una misión real en un repositorio desechable (gasta cuota; pedir visto bueno), repetir `cargo check` en Windows.

## En curso (máximo 2)
1. **Port de Fiber a Rust** (rama `fiber-rust`, `prototipo/fiber-rs`). Hecho: 4 tandas, 50 pruebas, clippy limpio. Falta la quinta tanda: `ProveedorMision` real, `EjecutorAgentes` con `ejecutar_mision_s0`, `LiveRunner` en hilos con cancelación real, código falso solo en pruebas. Detalle en `docs/fiber-rs-revision.md`.
2. **Integración en Tauri** (`prototipo/src-tauri`). No empezada; depende de cerrar el punto 1. Incluye reemplazar el puente Bun (`prototipo/puente`) y los scripts de servicio de macOS.

## Plantillas (2026-11-20)
- Primera plantilla real: `prototipo/plantillas/crm-basico.zip` (6,3 KB; CRM de una página con contactos, notas y seguimiento; obra propia de Quimera, MIT, `LICENSE` y `ATRIBUCION.md` dentro). Fuentes en `prototipo/plantillas/fuentes/crm-basico/`; `plantillas/construir.sh` regenera el zip. Escribe en `src/crm/`. Seis huecos, todos directos (`proyecto.empresa.nombre`, `.empresa.rubro`, `.contacto.nombre` obligatorios; `.contacto.correo`, `.contacto.telefono`, `.seguimiento.dias` opcionales): no invoca ningún modelo. Se descartaron las plantillas de ejemplo (Next.js de 2 a 12 MB): no son un CRM ni caben «sin zips grandes».
- Carpeta de plantillas: `ORCHESTOR_PLANTILLAS_DIR`; sin variable, en desarrollo se usa `prototipo/plantillas`. En producción hay que fijarla (la fase 2 de `mejoras-futuras.md` las traerá de Supabase).
- Comando Tauri `listar_plantillas_fiber` (nombre, descripción, huecos con origen y dato, archivos). `iniciar_mision_fiber` acepta `plantilla` y `datos_proyecto`: valida los datos con el motor, fija `plantilla`/`datos_proyecto` y deriva `assignments`/`authorized_files` de los archivos exactos del zip.
- `EjecutorAgentes` ahora despacha a `ejecutar_mision_plantilla` cuando el manifiesto trae `plantilla` (antes solo se llamaba en pruebas).
- UI: `SelectorPlantilla.svelte` en el diálogo «Lanzar» del detalle del trabajo; muestra cada hueco (listo, falta, opcional, lo escribe el agente) y pide en campos los datos que falten. Datos del trabajo: negocio, sector y nombre del empresario. Lo que completa el FDE se guarda solo en este equipo (localStorage por trabajo).
- Verificado: `cargo test --offline` fiber-rs (87), `cargo test --lib` src-tauri (6), clippy limpio en ambos, `bun test` (101), `svelte-check` 0 errores. NO verificado: la UI en la app (pide sesión de FDE), una misión real con plantilla (gasta cuota; pide visto bueno), Windows.
- Corregido después (Codex, verificado aquí: fiber-rs 89 pruebas, clippy limpio en ambos crates, src-tauri 6): la plantilla ahora escribe en un worktree candidato temporal, prueba y audita el diff real ahí, y no toca el repositorio hasta el veredicto; el proveedor real implementa `redactar` con Claude aislado (exige un objeto JSON). Sin probar con agentes reales.
- Pendiente: los datos que extrae Quimera de la entrevista aún no llegan al trabajo (solo negocio, sector y nombre); pedir los datos al crear el trabajo exige columnas nuevas en Supabase.

## Cierre del día 2026-11-20 (plantillas, Escucha, instalador)
- Subido a `https://github.com/Osarii/Castor`, rama `castor-v0.0.1` (privado). Guía: `docs/EMPEZAR.md` (Supabase compartido de Osarii, login de FDE con rol dado a mano en `perfiles`).
- **Panel sin simulación** (commit 261c337): fecha, sesiones, última llamada y casos salen del servidor Quimera; sin datos escritos a mano. Reuniones y Transcripciones con estados vacíos.
- **Instalador de Windows:** `.github/workflows/windows.yml` compila NSIS en GitHub Actions al subir a `castor-v0.0.1`; necesita los secretos `VITE_SUPABASE_URL` y `VITE_SUPABASE_ANON_KEY` (se incrustan). Corrida #1: éxito en 11 min; no probado instalándolo en Windows.
- **Escucha (portal de reportes, «Reportar bugs»):** recreación en Rust y Svelte del CRM de tu compañero (`crm/` en `amigo/feat-crm`), hecha por Gravity y verificada aquí: módulo Svelte, `src-tauri/src/escucha.rs`, `supabase/cambios-08.sql` (RLS por FDE; el seguimiento público recibe la clave y calcula el hash en la base). Reporte → trabajo de Supabase → «Lanzar». Botón «Reportar bugs» en la barra superior. Cambios-08 ya aplicado por Osarii. No probado de punta a punta con un reporte real.
- **Pendiente:** formulario público de reportes (función de borde), pruebas de los comandos Rust de Escucha, probar el instalador en Windows, dar rol de FDE al compañero (hecho por Osarii).
- **`feat-yubran` (Fiber de Weir, carpeta `orchestor/fiber` en `amigo/feat-yubran`):** objetivos persistentes con políticas e intentos, recuperación tras reinicio, programación de objetivos largos, división de tareas por alcance, concurrencia por proyecto, memoria semántica, reversión, comprobación de proveedores, validación del host y uso por intento. Es otro código que `prototipo/fiber-rs`; portarlo a `fiber-rs` es una decisión aparte. El PDF `Informe-Castor-Trabajo-Persistente-Inventario.pdf` no se pudo leer aquí (sin herramientas de PDF).

## Siguiente (en este orden)
- Recorrido mínimo de punta a punta en macOS con una misión simple.
- Repetir en Windows con `prototipo/puente-windows` (AppContainer para Codex y Claude, token restringido para agy). Instalar git en la PC para las pruebas.
- Medir memoria y CPU reales con una misión de prueba.
- Borrar el código Node/Bun viejo solo tras verificar la integración.

## Aparcado (no empezar hasta cerrar lo de arriba)
- Móvil y Supabase (ver memoria `castor-movil-supabase`).
- Aislamiento de carpetas para agy en modo token (idea: integridad Low + directorio etiquetado).
- SQLite detrás de `StateStore` (hoy JSON atómico).
- Cambios sin commit ajenos al port: `prototipo/.gitignore`, `bun.lock`, `package.json`, `vite.config.ts`, `supabase/cambios-05.sql`, `wrangler.jsonc`.
- Otras sesiones abiertas (cerrar-app-castor, empresario-v2, pulido-trabajos, castor-cierre): revisar qué dejaron y decidir si se cierran.

## Regla de cierre
Un frente se marca cerrado cuando alguien lo verifica ejecutando algo, no cuando un agente informa que terminó.

## Cierre: trabajo persistente y Escucha (2026-11-20)

Integrado y verificado en `fiber-rust` (fiber-rs 89+10 pruebas, src-tauri 17, bun 129, svelte-check 0 errores, clippy sin avisos):
- **Núcleo del trabajo persistente** (`pers-nucleo`): objetivos, almacén JSON atómico con bloqueo, intentos y reinicio, concurrencia por proyecto, comando Tauri `objetivos`. Informe: `docs/pers-nucleo-informe.md`.
- **Pruebas y endurecimiento de Escucha** (Codex): clave de seguimiento y análisis de adjuntos. Límite conocido: no se decodifican las imágenes.
- **Formulario público de Escucha**: servicio, interfaz, función de borde `recibir-reporte` y `cambios-09.sql`. Pendiente: aplicar la migración y desplegar la función en Supabase (no probado contra servicios reales).

No integrado (los agentes fallaron por permisos en modo sin supervisión y no dejaron código): reglas (horario, división, reversión), proveedores/git y la interfaz del trabajo persistente. El núcleo aún no los enchufa.

### Actualización (relanzamiento de los agentes fallidos)
Integrados también: `pers-reglas` (horario, división, validación del host), `pers-git` (reversión, proveedores, operaciones git seguras) y `pers-ui` (interfaz del trabajo persistente en el detalle del trabajo). Pruebas: fiber-rs 121 + 10, bun 149, svelte-check 0 errores.
Pendiente: enchufar horario, división, reversión y proveedores al núcleo (`autonomia.rs`), y comprobar que la interfaz usa todas las acciones del comando `objetivos`. La interfaz no se probó en la ventana gráfica.

### Empalme del trabajo persistente (`pers-empalme`)
Integrado: división, horario, reversión, proveedores y validación del host enchufados en `autonomia.rs` (sin valores fijos), y la interfaz con todas las acciones del comando `objetivos`. Pruebas: fiber-rs 121 + 16, src-tauri 17, bun 151, svelte-check 0 errores.
Sin verificar: interfaz en la ventana gráfica; `cambios-09.sql` y `recibir-reporte` en Supabase.

### Pruebas en Windows (PC Osari, 2026-11-20)
Con Git instalado (winget) `cargo test` de fiber-rs en Windows: 105 unitarias + 16 de integración del trabajo persistente + `main`, todo en verde (4 pruebas con script `sh` solo corren en Unix). Corregido: Git rechazaba rutas `\\?\` al crear worktrees (`git_worktrees::canonica`); las pruebas de `broker` y `trusted_runner` usan `git` en Windows en vez de `echo`.

### Pruebas de dominio y punta a punta del trabajo persistente (2026-11-20)
- `fiber-rs/tests/objetivos_dominio.rs` (7): portadas de la rama original y adaptadas al modelo de Quimera (sustitución a los 3 fallos y tope de 6, estancamiento y bloqueo, semiautónomo y dependencias, contratos, transacción fallida con reapertura, reordenar plan, objetivo pausado no despacha).
- `fiber-rs/tests/objetivos_extremo.rs` (1): flujo completo con ejecutor de prueba (sin misión real): crear, continuar, fallos, sustitución de agente, verificación, diario de eventos, reporte y reapertura sin repetir despachos.
- Corrección: la validación de objetivos ahora rechaza `max_repairs > 0` en las variantes (los reintentos los gobierna la política; la interfaz ya enviaba 0).
- No portadas (la arquitectura de Quimera no tiene `FiberBackend` ni SQLite): `objetivos_servicio.rs` y las pruebas de `Motor` simulado (procesos hijos, preflight, base integrada); sus reglas ya las cubren las 16 de `objetivos_persistentes.rs` y las unitarias de cada módulo.
- fiber-rs: 121 unitarias + 24 de integración, clippy limpio. Pendiente: que el usuario revise la interfaz tras reiniciar `tauri dev`; push solo con su permiso.

### Revisión de la interfaz del trabajo persistente (2026-11-20)
Probada en `tauri dev` por el usuario. Corregido: relleno lateral duplicado (la vista llevaba `tablero` dentro de otro `tablero`), comando `objetivos` síncrono en el hilo principal (ahora `spawn_blocking` con cerrojo para las acciones del almacén), diagnóstico de proveedores en paralelo (~0,8 s), iconos de carga sin animación (`.gira` en `app.css`) y desenfoque de fondo quitado de los modales. Nota: `tauri dev` con `vite.config.ts` deja colgada la ruta `/` por el plugin de Cloudflare; se arranca con `tauri dev --config '{"build":{"beforeDevCommand":"bun --bun vite --config vite.tauri.config.ts"}}'`. Pendiente: verificación completa previa al push (`bun test`, `svelte-check`, clippy de src-tauri) y push solo con permiso del usuario.

## PENDIENTE ESENCIAL: chat de orquestación (definido por el usuario 2026-11-20)
La idea original de Quimera, que se perdió al borrar el frontend React (`b215abd`; el chat era `orchestor/frontend/src/pages/chat-workspace.tsx`). En Quimera solo queda `fiber-rs/src/chat.rs` (clasificador mínimo, sin interfaz ni comando Tauri).

**Qué debe hacer:** el usuario escribe un mensaje corto («crm para tienda de empanadas»); el chat lo expande a un plan **por fases** y lo entrega al orquestador del proyecto (motor Fiber). También debe poder controlar el orquestador y pedir informes desde el chat (estado, informe de un objetivo, pausar, continuar, cancelar).

**Reglas de diseño acordadas:**
1. **Por fases con compuerta:** análisis, plan, implementación, pruebas, auditoría, entrega. Entre fase y fase se revisa el código; si una fase no queda correcta, **no se continúa** con la siguiente.
2. **Las pruebas y la revisión las hace el propio motor Fiber** (`test_command` del manifiesto, auditoría de alcance y auditor Claude con PASS), nunca la palabra del agente. Una fase solo es `Verificada` con evidencia `VERIFIED` + auditoría `PASS`.
3. **Encaje con lo ya hecho:** cada fase = una tarea de un objetivo persistente encadenada con `depende_de` (la siguiente exige la anterior verificada y la base Git confirmada con `confirmar_integracion`). Política: `max_repairs = 0`, reintentos y sustitución de agente por la política del objetivo.
4. **Antes de gastar cuota:** el chat muestra el plan con fases, el usuario lo ajusta y pulsa «Enviar al orquestador»; solo entonces se crea el objetivo (nace pausado) y se continúa. Nunca lanza directo.
5. **Dónde vive (decisión del usuario):** sección **Chats** en la barra lateral de Quimera (junto a «Proyectos» y la tarjeta DEVSEC), un chat por proyecto; el contexto sale del trabajo vinculado al proyecto (`Proyecto.trabajo_id`). Reutiliza la validación de «Lanzar» (sesión FDE).

**Piezas por hacer:** (a) `fiber-rs/src/chat.rs`: compilador determinista de plan por fases (mensaje → `NuevoObjetivo` con tareas encadenadas y criterios por fase), con pruebas; (b) comando Tauri `chat_castor` (intención + plan o respuesta de estado/informe); (c) módulo Svelte `chat` con historial; (d) conectar con `servicioObjetivos` (crear/continuar/pausar/reporte). Reutilizar el armado de manifiestos de `modulos/persistente/CrearObjetivo.svelte`.

### Chat de orquestación: motor Rust (Codex, rama `codex/chat-orquestacion`, 2026-11-20)
Hecho y verificado (worktree `../castor-chat-codex`, commit local, sin integrar a `fiber-rust` ni push): `fiber-rs/src/chat.rs` (clasificador + plan de seis fases encadenadas con `depende_de`), comando Tauri `chat_castor` (`src-tauri/src/chat.rs`) y `tests/chat_flujo.rs` (la fase 2 espera a la 1). Suite completa verde fuera del sandbox de Codex (122 + integración), clippy limpio. Contrato en `docs/codex-chat-orquestacion-informe.md`. **Limitaciones a corregir antes de usarlo con proyectos reales:** (1) el alcance de cada fase es un solo archivo con rutas fijas (`src/main.rs`, `tests/aceptacion.rs`, `docs/fases/*.md`); un proyecto real necesita rutas/carpetas del proyecto; (2) el prompt de cada fase es corto (petición + resultado esperado), sin instrucciones propias de la fase; (3) el clasificador usa la primera palabra: «estado de cuenta para clientes» se leería como orden de estado. Falta la interfaz (Gravity, rama `gravity/chat-ui`).

### Chat de orquestación: relevo (2026-11-20)
Ramas locales sin integrar ni push: `codex/chat-orquestacion` (motor Rust; worktree `../castor-chat-codex`; Codex corrigiendo rutas por proyecto, prompts de fase y clasificador, ver `prompt-codex-chat-correcciones.md` en la carpeta de notas) y `gravity/chat-ui` (interfaz en la barra lateral, commit `0c6af41`; esta carpeta quedó en esa rama; verificada: bun test 158, svelte-check 0).
**Orden acordado:** (1) esperar a Codex y verificar (cargo test/clippy fiber-rs y src-tauri) y commitear por él (su sandbox no puede); (2) segundo encargo corto a Gravity: campos de rutas de código/pruebas y `carpeta_docs` en la UI según el contrato final de `docs/codex-chat-orquestacion-informe.md` (hoy pide `repo` y `base_commit` a mano); (3) merge de ambas ramas en `fiber-rust` y prueba de punta a punta en `tauri dev` (arrancar con `--config '{"build":{"beforeDevCommand":"bun --bun vite --config vite.tauri.config.ts"}}'`), sin misión real; (4) push a `castor-v0.0.1` solo con permiso del usuario. Aviso: Gravity cambió la rama de la carpeta principal; para trabajos paralelos usar worktrees propios.

### Chat de orquestación integrado en `fiber-rust` (2026-11-20, sin push)
Mergeadas `gravity/chat-ui-rutas` (incluye `gravity/chat-ui`) y `codex/chat-orquestacion` en `fiber-rust` (merge `b4b74ba`). Verificado sobre el resultado: fiber-rs 148 pruebas, src-tauri 17, bun test 164, svelte-check 0 errores, clippy limpio en ambos crates. Visto funcionando en `tauri dev` (sección «Chats», chat de `demo`, panel de contexto). **Pendiente:** probar el flujo completo en la app (mensaje → plan de seis fases → «Enviar al orquestador» crea el objetivo pausado → continuar), sin misión real; autocompletar `repo`/`base_commit` desde el proyecto o el manifiesto base de Fiber (hoy se escriben a mano); push solo con permiso. Worktrees auxiliares a limpiar cuando ya no hagan falta: `../castor-chat-codex`, `../castor-chat-ui2`.

## PENDIENTE: API de control local + servidor MCP de Quimera (pedido del usuario 2026-11-20)
Objetivo: que Claude pueda controlar la app Quimera sin clics sobre la ventana. Diseño recomendado (solo Rust y Svelte): (1) API HTTP en `127.0.0.1` dentro de `src-tauri` (Rust), con token aleatorio en archivo y **desactivada por defecto** (variable de entorno o interruptor en la app); lee proyectos, trabajos, chats, objetivos y estado de Fiber, y actúa con los mismos comandos que la interfaz (`chat_castor`, `objetivos`, contexto del chat, navegación); (2) binario `castor-mcp` (Rust, stdio) que traduce herramientas MCP a esa API; (3) las acciones que gastan cuota o son irreversibles (continuar, lanzar misión, cancelar) piden confirmación en la propia app; todo queda en el diario de eventos. Reparto: Codex (API y MCP en Rust), Gravity (interruptor y aviso en la interfaz), el asistente revisa y verifica.

### Prueba de Quimera en la PC Windows (Osari), 2026-11-20 — relevo
- `castor-v0.0.2` (706ecf1) subida a GitHub; el instalador de Actions (#5) salió en verde (7 min). El repo es **privado**: la PC no tiene credenciales de GitHub (el usuario iba a hacer `gh auth login`; por SSH `gh` no puede leer el token del Administrador de credenciales).
- Compilado en la PC con el código enviado por SSH (zip desde la Mac, `.env.local` copiado): `bun install --frozen-lockfile` + `bun run tauri build --bundles nsis` (exit 0), instalado en `C:\Users\lolol\AppData\Local\Castor\castor.exe` y abierto en la sesión de escritorio con una tarea programada (`schtasks /IT`). Scripts auxiliares en `C:\Users\lolol\*.ps1`; log: `C:\Users\lolol\castor-build.log`.
- **Trampas aprendidas:** (1) los procesos lanzados con `Start-Process` por SSH mueren al cerrar la sesión: lanzar con `Invoke-CimMethod Win32_Process Create`; (2) en Windows no existe `bunx`: usar `bun run tauri …`; (3) `cmd` interpreta `|` dentro de comandos SSH: usar archivos `.ps1`.
- **Login en la PC: pendiente de diagnóstico.** Supabase está bien (llave válida, URL correcta incrustada, la PC alcanza el servicio, cuentas `jaredpr2004@gmail.com` y `yubranosmar@gmail.com` confirmadas con rol fde; `jaredprendasramirez@gmail.com` es empresario y la app de escritorio la rechaza). Los logs de Auth no mostraron intentos fallidos desde la PC hasta las 18:51: falta reintentar y ver si llega la petición `/token` y con qué error.

### Informe de prueba en la PC Windows (2026-11-20, 19:00–19:10)
Limitación: por SSH no se ve ni se maneja la ventana de la PC; lo que sigue distingue lo **verificado por mí** de lo que **debe confirmar el usuario en pantalla**.

**Verificado (real, en la PC):**
- Compilación y reinstalación de Quimera con los arreglos (exit 0, `castor.exe` abierto en la sesión de escritorio 10).
- Repositorio desechable creado: `C:\Users\lolol\repo-chat-prueba` (`git init`, commit `6a5533f38ed4300557ff0781be40e2df57c8da3a`, rama `main`, carpetas `src/crm`, `tests/crm`, `docs`).
- **Proveedores — falla encontrada y corregida.** Los tres CLI existen en la PC pero **ninguno está en el PATH**: `claude.exe` en `~\.local\bin`, `codex.exe` en `%LOCALAPPDATA%\OpenAI\Codex\bin\<hash>`, `agy.exe` en `~\.gemini\bin`. El diagnóstico de Fiber solo buscaba en el PATH, así que los habría marcado «no instalados» (y `autonomia.rs` usa el mismo resolvedor al lanzar misiones). Segunda causa: `ejecutar_acotado` hacía `env_clear()` y `claude.exe` (Bun) abortaba con «%SystemRoot% environment variable is not set», dando sesión «no comprobable».
- Arreglo (commits `31b8888` y `10a6644` en `fiber-rust`; `6c16b93` y `dda4ab7` por cherry-pick en `castor-v0.0.2`, sin push): rutas de instalación habituales como respaldo del PATH y herencia de `SystemRoot`/`APPDATA`/`LOCALAPPDATA`/`TEMP`… a los CLI. Resultado real en la PC con la función de Fiber: Claude `disponible`, `sesion_activa`; Codex `disponible`, `sesion_activa`; Antigravity `disponible`, sesión `no_comprobable` (por diseño); **tarda 266 ms** en total (antes del arreglo de entorno, 859 ms con sesión errónea). Prueba unitaria nueva; 7 pruebas del módulo en verde en la Mac.

**Pendiente de confirmar en pantalla por el usuario** (no verificado por mí): login con `jaredpr2004@gmail.com` (debería funcionar tras el arreglo de CSP, commit `6409d05`); chat de orquestación (plan de seis fases y «Enviar al orquestador» → objetivo en pausa, sin «Continuar»); panel «Proveedores y host» mostrando los tres proveedores. No se lanzó ninguna misión ni agente.

### Estado de la base `castor-v0.0.2` (2026-11-20, cierre de la prueba en la PC Windows)
- Probado en la PC de Osari: login FDE, detección de Claude/Codex/Antigravity (fuera del PATH), servidor Quimera embebido en Rust, creación de proyecto, chat de orquestación con plan de seis fases y objetivo **en pausa** (tras corregir que «Enviar al orquestador» lo continuaba solo).
- Pendiente: probar «Proveedores y host» y «Continuar» con una misión real (gasta cuota, solo con permiso); validación de sesiones del servidor Rust no es idéntica a la del Go (ver `docs/codex-servidor-rust-informe.md`); `buscar_casos` sin servidor propio; el proyecto se asigna a un dispositivo «Fuera de línea» distinto del propio (revisar).

## Informe: dispositivo del proyecto y pendientes en la PC (2026-11-20)
- **Causa del «Fuera de línea»:** `crear_proyecto` no enviaba el id del equipo y el servidor guardaba `dispositivo_id:""`; la barra lateral (`agrupar.ts`) crea entonces un dispositivo ficticio fuera de línea. Corrección: el cliente manda `dispositivo_id` (misma identidad que el latido, `identidad_dispositivo`) y `servidor-rs` lo guarda. Compila y pasan las pruebas de `servidor-rs`; **no probado aún en la PC** (hay que recompilar allí). Los proyectos ya creados con id vacío siguen fuera de línea.
- **Pendiente:** que el usuario abra «Proveedores y host» y reporte qué muestra; misión real con «Continuar» solo con permiso explícito (cuota semanal ~5 %).
