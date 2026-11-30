# Revisión final de modularidad

Fecha: 29 de noviembre de 2026. Base de alcance: `git diff noche/panda` en la rama de trabajo `noche/terminal`. La carpeta estaba limpia al comenzar; no había cambios parciales sin guardar que recuperar. No se cambiaron ramas ni se hicieron operaciones de publicación o commits.

## Cambios

- Notas y el acceso del asistente salieron de `lib/shell/` y ahora pertenecen a `lib/modulos/notas/` y `lib/modulos/asistente/`. Se actualizaron todos sus consumidores y pruebas. El shell conserva la composición y navegación.
- Notas separa interfaz, modelo puro y servicios de almacenamiento/portapapeles/exportación. El historial mantiene sus validaciones, límites, confirmación de borrado y errores de persistencia.
- `registro.ts` centraliza los cargadores diferidos de Automatizaciones, Terminal, Inspector, Notas, Skills y Cuotas, junto con sus mensajes de carga/error. El shell usa una sola rama para esos paneles, conservando sus textos y su visibilidad. Las pruebas comprueban correspondencia entre paneles y cargadores.
- Terminal separa la vista Svelte del adaptador xterm (`sesion.ts`) y del servicio IPC. Reutiliza `sinSolapar` y `sondear`: una lectura pendiente como máximo, ninguna lectura periódica en pestañas o paneles minimizados ni con el documento oculto. Al volver se recupera la salida disponible; cerrar conserva la terminación nativa de procesos.
- Automatizaciones suspende el temporizador cuando el documento se oculta y revisa los vencimientos al volver. Se conserva el bloqueo del almacenamiento y la aprobación explícita antes de consumir cuota.
- Rust: `asistente/cli.rs` concentra entorno aislado, verificación de compatibilidad y sesión; `asistente.rs` conserva comandos, turnos y cancelación. Se trasladaron las pruebas junto con las funciones.
- Rust: se eliminó el ciclo `cuotas → limites_codex → cuotas`. `cuotas/codex.rs` contiene protocolo y tipos del proveedor; `limites_codex.rs` conserva el comando de compatibilidad y delega en Cuotas. Los nombres de comandos y la serialización permanecen iguales.
- Rust: `terminal/sesion.rs` contiene PTY, búfer y cierre; `terminal/mod.rs` conserva comandos y almacén. Entorno y terminación de procesos continúan en sus módulos existentes.
- Se retiró `consultarLimitesConfirmados`, sin consumidores de producción, junto con sus cuatro pruebas. El formateo activo y sus pruebas pasaron de Ajustes a Cuotas: ya no hay dependencia de Cuotas hacia Ajustes.
- Se actualizó `docs/ARQUITECTURA.md`, incluida la nota obsoleta que afirmaba que `check` fallaba por longitud.

No se modificaron claves de almacenamiento, identificadores persistentes, esquemas de datos, permisos del asistente, tokens de color, textos de producto, marcado de Notas/asistente ni declaraciones de sus estilos. No se agregaron dependencias.

## Alcance revisado y límites

Se revisaron las áreas añadidas o modificadas desde `noche/panda`: asistente/coordinador, automatizaciones, cuotas/consumo, terminal, inspector, skills, notas, principal/tablero, presentación de horarios y fases, composición de ventanas, registro y comandos nativos asociados. Se conservaron los cambios de diseño existentes.

La inspección de imports estáticos de 280 archivos de producción TS/Svelte no encontró ciclos entre módulos. La autorreferencia de `inspector/Carpeta.svelte` es la recursión intencional del árbol. Las importaciones dinámicas del registro son límites de composición, no inicialización de servicios. La revisión no pretende demostrar ausencia de ciclos mediante un análisis completo del compilador Rust.

Los 116 archivos de código existentes en la tanda ampliada, incluidos Rust y archivos nuevos sin seguimiento, están por debajo de 950 líneas. El mayor de la tanda es `CrearObjetivo.svelte` (810 contando la última línea vacía). `check` revisa 384 archivos frontend; el mayor global es el heredado `DesignMode.svelte` (941).

Se dejaron intactas las responsabilidades heredadas de los archivos grandes `CrearObjetivo.svelte`, `DetalleObjetivo.svelte`, `servicios/objetivos.ts` y `cuentas_codex.rs`: esta tanda solo añadió allí presentación/contratos o pequeños enlaces. Reescribirlos completos excedería el alcance autorizado. La lógica nueva de horarios y resumen de fases ya estaba extraída y probada.

## Carga y trabajo en segundo plano

El build conserva archivos separados para Terminal/xterm, Inspector, Skills, Notas, Automatizaciones, Cuotas, Asistente y Coordinador. Importar el registro no consulta proveedores ni monta paneles. Inspector y cuotas no tienen sondeo; Skills cancela al desmontar y mantiene su caché acotada. El coordinador reutiliza el sondeo visible existente.

Se comparó el build final con una exportación local de `HEAD` anterior a esta revisión, reutilizando las dependencias instaladas, sin descargar nada:

| Artefactos sin comprimir | Base | Final |
|---|---:|---:|
| JavaScript total | 1 434 663 bytes | 1 434 368 bytes |
| CSS total | 328 396 bytes | 328 465 bytes |
| Total JS + CSS | 1 763 059 bytes | 1 762 833 bytes |
| Archivo principal JS | 111 965 bytes | 109 471 bytes |

El total baja 226 bytes y el archivo principal aproximadamente 2,5 KB. La variación de CSS procede de la generación de estilos con los componentes trasladados; no se editaron sus declaraciones. Estas medidas verifican los artefactos, no tiempos de arranque, memoria o fluidez en hardware.

Decisión ante la ambigüedad de «nada en segundo plano»: suspender sondeos y temporizadores ocultos, sin matar shells ni cancelar consultas/agentes iniciados expresamente por la persona al cambiar de foco. El lector PTY nativo sigue bloqueado esperando salida y conserva contrapresión con búfer de 64 KiB; no es un bucle de sondeo. Una operación ya pendiente puede terminar después de ocultar la ventana. Los recordatorios vencidos se revisan al regresar a la app.

## Verificaciones

| Comando, desde `prototipo/` salvo indicación | Resultado |
|---|---|
| `bun test src` | **505 pasan, 0 fallan**, 94 archivos. |
| `bun run check` | **0 errores y 0 advertencias**; límite de líneas correcto. |
| `bun run build` | **Correcto**, escritorio y entradas web/móvil del build habitual. |
| `cargo test --offline`, en `src-tauri/` | Compila; **85 pasan y 2 fallan** por sockets locales denegados por el entorno. |
| Mismo cargo, excluyendo únicamente esas dos pruebas | **85 pasan**, 2 filtradas; suites restantes y documentación correctas. |
| `git diff --check` | Correcto. |

Las dos pruebas nativas bloqueadas son `auth_github::tests::cancelacion_y_plazo_liberan_listener` (`src/auth_github.rs:224`) y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla` (`src/quimera/transporte.rs:122`). Ambas fallan al abrir listeners locales con `PermissionDenied: Operation not permitted`. No se alteraron ni se marcaron como ignoradas. El comando completo **no está verde** en esta sesión; debe repetirse en un entorno que permita sockets de loopback.

Las pruebas nuevas ejecutan el ciclo de vida real de sesión/sondeo con adaptador gráfico y servicios aislados, y la suspensión/reanudación de automatizaciones. Las pruebas existentes conservan validación de entrada humana/IME, límites del historial, respuestas del asistente, cuotas y cierre nativo de terminales. La cantidad baja desde 507 porque se eliminaron cuatro pruebas del helper muerto y se añadieron dos de ciclo de vida.

Pendiente de verificación externa: inspección visual y medición de rendimiento en WebKit/Tauri real, instalación Android y la suite Rust completa con loopback permitido. No se ejecutaron Playwright, servicios reales, migraciones ni consultas a modelos/proveedores. No se modificó `CARGO_TARGET_DIR`.
