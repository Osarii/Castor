# Correcciones de la auditoría general

30 de noviembre de 2026. Trabajo sobre `docs/noche/auditoria-general.md`, con la carpeta inicialmente limpia. Se corrigieron los hallazgos 1 a 6 y los casos confirmados de 7, 9 y 10. El contrato local del CLI del punto 8 se comprobó sin consultar una sesión ni un modelo. Las terminales no se modificaron.

## Resultado por hallazgo

| Hallazgo | Qué quedó y evidencia |
| --- | --- |
| **1. Identidad Claude** | El constructor real ya no fija `CLAUDE_CONFIG_DIR` para Predeterminada después de `env_clear`. Las cuentas personalizadas conservan su ruta validada. El helper utilizado por producción tiene una prueba de ambos entornos y de su copia para diagnóstico, sin credenciales. No se alteró el acceso por terminal. |
| **2. Errores del chat de tarea** | Validación, fallo de envío y resultado de cancelación llevan el objetivo capturado al iniciar la acción. Una prueba ejecuta los manejadores reales con rechazo diferido, cambia de A a B y comprueba los mensajes que recibe el filtro de A. Los errores ya no desaparecen al filtrar por tarea. |
| **3. Seguimiento de recurrencias** | Antes de crear se resuelve el proyecto mediante los vínculos existentes; si falta, se informa y no se crea ni despacha. Después de crear se añade un mensaje con el objetivo nuevo y se refrescan tareas **antes** de aprobar/continuar. El vínculo sobrevive a un despacho fallido. Hay prueba del recorrido real con estados en memoria: tanto `idsObjetivosProyecto` como `tareasVisibles` encuentran la ejecución nueva. |
| **4. Versiones de notas** | Guardar y eliminar releen y validan el historial y rechazan una copia obsoleta sin escribir. La interfaz protege la operación con Web Locks del origen y ofrece **Recargar versiones**, conservando el apunte. Dos escritores y una eliminación obsoleta ya no pierden ni resucitan revisiones; otro test serializa escritores mediante un doble del bloqueo. Sin Web Locks se rechaza la modificación con un mensaje. Se mantienen formato, límites y confirmación de eliminación. |
| **5. Caché de cuotas** | El bloqueo global solo obtiene/publica la entrada por perfil. Cada perfil tiene su exclusión, mientras otras cuentas pueden leer su caché o consultar. El vencimiento se cuenta desde la recepción de la lectura. Una prueba mantiene A detenida con canales y recibe B desde caché antes de liberar A; se mantienen pruebas de aislamiento y caché de fallos. |
| **6. Repositorio del inspector** | Cambiar `repo` limpia selección, texto, diff, lista y estados de lectura en el componente compartido. Cada respuesta comprueba versión y carpeta; no hace falta modificar consumidores. Una prueba ejecuta la lógica del componente con efectos controlados y una respuesta tardía de A después de pasar a B: no publica texto ni selección de A. |
| **7. Oclusión y WebKit** | **Confirmado con doble**: el selector no soportado producía `SyntaxError`. Se detecta soporte antes de usar `:popover-open`. Se incluye el árbol exterior visible y no inerte entre las oclusiones, observando también cambios de `inert`. El test falló antes y pasa después; comprueba que se entrega `null` al abrir el árbol. La composición real de webviews sigue pendiente de prueba en Tauri/WebKit. No se añadió ningún sondeo. |
| **8. Compatibilidad Claude CLI** | **No se confirmó una incompatibilidad local.** El ejecutable instalado informa **2.1.312 (Claude Code)**. Con HOME/TMPDIR temporales, entorno reducido y barreras activas se verificaron versión, ayuda, `--max-turns 1 auth help` y `auth status --help`; este último anuncia `--json`. El parser rechaza `--quimera-opcion-inexistente`. La ayuda incluye las barreras exigidas por el adaptador. Se conserva el rechazo explícito de versiones incompatibles. No se ejecutó `auth status` real, ningún login ni `--print`; autenticación y `structured_output` de un turno real siguen sin comprobar. |
| **9. Descendientes de la cuota** | **Confirmado con fixture local antes de arreglar**: un descendiente con stdout heredado escribió su marca después del vencimiento. Ahora la cuota reutiliza la propiedad, registro de procesos y terminación de grupos del ejecutor del asistente; al salir de la app participa en su cancelación existente. Tras cerrar el grupo se cierra el receptor y se espera al lector. El mismo test pasa; los tests de protocolo, salida y cancelación del asistente también pasan. Se preservó la comprobación de cancelación dentro del bloqueo, antes de iniciar un proceso. No se tocó el ejecutor de terminales. |
| **10. Respuestas de otra sesión** | **Confirmado con doble antes de arreglar**: una restauración pendiente volvía a publicar A y su rol después de salir. Auth ahora invalida por generación, incluido `SIGNED_OUT`; las cargas de datos usan identidad de sesión para rechazar resultados y errores viejos, incluso A → salida → B → A. App invalida su cadena inicial y limpia vistas remotas en cambios de sesión; no elimina proyectos, archivos ni cuentas CLI locales. Los tests comprueban restauración, listas, errores, avisos y que una cadena vieja no cargue tareas ni navegue. También se protegen las respuestas pendientes de QR, dispositivos y último lanzamiento. |

## Uso de IA visible

Se comparó `git show 4610885d:prototipo/src/lib/shell/UsoIa.svelte`. Se recuperaron la píldora **IA**, los iconos existentes de los proveedores, porcentaje y anillo. Se conservan el diálogo con foco controlado y el panel por cuenta al pulsar. El resumen usa los tres proveedores integrados hoy: Codex, Claude y Gravity; no inventa dos cuotas independientes para Gravity.

La píldora reutiliza la última lectura explícita por proveedor, identificando cuenta y recepción en su descripción. Muestra `—` y anillo neutro cuando no hay lectura; no convierte ausencia de dato en 0 %. No se agregaron consultas de arranque, intervalos, persistencia ni lectura de credenciales. El estado conserva como máximo una lectura por proveedor. Codex se consulta desde la cuenta a pedido; Claude y Gravity conservan sus motivos de ausencia de cuota verificable.

Se mantiene la distribución del dock en flujo: «Todo al día», la píldora y los agentes trabajando ocupan filas independientes. La píldora y cada grupo permiten reflujo y no tienen altura fija ni posición absoluta. Se conservan las columnas adaptables y el desplazamiento del dock, sin ocultar porcentajes en anchos menores. Su componente se importa después de montar el escritorio; mientras carga hay un estado de carga, y si falla se ofrece abrir el panel de cuotas mediante una acción real.

Los tests comprueban lectura compartida, indicadores, reflujo y carga diferida. El detector de diseño no encontró incidencias en los componentes revisados. **No hay certificación visual de todos los anchos:** falta medir el resultado renderizado con WebKit y texto al 150 %; las pruebas de CSS y lógica no sustituyen esa verificación.

## Verificaciones finales

Desde `prototipo/`, sin instalaciones ni descargas:

| Comando | Resultado |
| --- | --- |
| `bun test src` | **526 pasan, 0 fallan**, 101 archivos. |
| `bun run check` | **0 errores, 0 advertencias**. Control de 398 archivos de código; el mayor sigue siendo `DesignMode.svelte`, 941 líneas. |
| `bun run build` | **En verde**, entradas escritorio, móvil y correo; 4226 módulos transformados. |
| `cargo test --offline` en `src-tauri/` | **91 pasan y 2 fallan por permisos del entorno**, salida 101. Ambos intentan abrir un listener local y reciben `Operation not permitted (os error 1)`: `auth_github::tests::cancelacion_y_plazo_liberan_listener` y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`. No se ocultaron ni desactivaron. |
| `cargo test --offline -- asistente` en `src-tauri/` | **14 pasan**, 79 filtradas. La ejecución completa posterior también incluye y pasa estas pruebas. |
| `cargo test --offline -- cuotas` en `src-tauri/` | **5 pasan**, 88 filtradas. La ejecución completa posterior también incluye y pasa estas pruebas. |
| `git diff --check` | Sin errores de espacios. |

El único crate modificado es `src-tauri`; no se cambió `CARGO_TARGET_DIR`. No se ejecutó Node, Playwright, Chromium, Electron, migraciones, servicios reales, consultas a modelos/cuotas, instalaciones ni operaciones Git de escritura.

## Optimización y límites

Sin dependencias, recursos gráficos ni temporizadores nuevos. Se reutilizaron iconos, registro, bloqueo de origen, vínculos de tareas y limpieza de procesos. La caché global ya no queda bloqueada durante un proceso de hasta 20 segundos. El resumen de IA se carga de forma diferida, conservando la consulta por cuenta a pedido.

El chunk principal de esta compilación mide **105,86 kB** sin comprimir (**33,90 kB gzip**), frente a los **106,55 kB** registrados en la auditoría. Es una comparación de artefactos, no una medición de arranque, memoria, fluidez ni tamaño del instalador. Se añadieron los pequeños cambios de corrección y un chunk diferido de la píldora; no se afirma que el total de recursos ni el binario nativo tengan exactamente el mismo tamaño. No se midió rendimiento en hardware real.

Pendiente: las dos pruebas Rust de sockets requieren un entorno que permita listeners locales; interacción y superposiciones en Tauri/WebKit, renderizado al 150 %, Android/Windows, cierre de procesos en Windows y consumo/autenticación reales del CLI. Se decidió no modificar contratos ni barreras de seguridad del CLI sin evidencia de incompatibilidad, ni borrar datos locales como sustituto de invalidar respuestas. Las terminales quedan para el agente encargado.
