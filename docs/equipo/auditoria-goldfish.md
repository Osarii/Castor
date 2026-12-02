# Auditoría Goldfish · Persona A

Fecha: 1 de diciembre de 2026. Base inspeccionada: `e33251d0be2415c4ec9f69e498ef6bf4be6aa12e`.
Target: `docs/equipo/diseno-mi-parte.md`, archivo completo, líneas 1–834.
Autoridad: `docs/plan-equipo.md`. Una ronda, sin reparaciones, por instrucción expresa.
No se declara convergencia del bucle EGM ni cumplimiento completo de los «Listo cuando».

Resultado consolidado: **8 Major y 3 Nit**. Tres Major son defectos de código/concurrencia;
los restantes afectan documentación o análisis de recursos. No se confirmó un Blocker
operativo. Todos los hallazgos quedan abiertos: no se corrigió código ni el diseño auditado.

## Método y revisores

Se leyeron `docs/codex.md` del plugin antes de `egm-review-loop/SKILL.md`, las tres
personas y sus estándares. Se usó despacho directo de seis subagentes nativos, cada
uno con **`fork_turns: "none"`**. Por el límite de tres hijos simultáneos se ejecutaron
en dos tandas. Se esperó el informe final real de cada uno; ninguno falló o necesitó
reintento. El aislamiento de historial está configurado; la exclusión de instrucciones
del host no se probó por separado, como advierte el plugin.

El usuario omitió estándares y alcance semántico: se eligió archivo completo y la
asignación siguiente, sin pedir confirmación por la instrucción de correr sin pausas.
Al ser un diseño retrospectivo, no se exigieron fases futuras de implementación.
No se ejecutó la resolución interactiva ni se aplicaron reparaciones.

| Revisor | Estado observado | Estándar / enfoque | Resultado original |
| --- | --- | --- | --- |
| `implementation_readiness` | Terminado, informe recibido | `implementation-readiness-standard.md` | 1 Major, 1 Nit |
| `codebase_details` | Terminado, informe recibido | `re-implementation-standard.md` | 1 Blocker documental, 2 Major |
| `design_critic` | Terminado, informe recibido | `feature-spec-standard.md` | 2 Major, 1 Nit |
| `codigo_seguridad` | Terminado, informe recibido | Código: aprobación, confianza, rutas, red, aislamiento | 1 Major, 1 Nit |
| `codigo_logica_concurrencia` | Terminado, informe recibido | Código: estado, persistencia, reservas, carreras | 2 Major |
| `codigo_conexion_b` | Terminado, informe recibido | Código: contratos, enganches y conexión con Apps | 1 Nit; sin Blocker/Major confirmado |

Los tres primeros leyeron persona, estándar y target completo. Inventariaron todos
los directorios pedidos y contrastaron código relevante de cada capa, siguiendo
llamadores compartidos. La inspección de código fue selectiva. Declararon consultas
parciales del historial extenso de `cerebro.md`, con salidas truncadas: **no se
certifica lectura íntegra de ese historial ni de cada archivo inventariado**.
Los tres auditores de código también declararon revisión focalizada, no exhaustiva.
Ningún archivo requerido se informó inaccesible.

La raíz contrastó las referencias principales de todos los hallazgos. Se deduplicó
la ubicación de Biblioteca, reportada por los tres Goldfish. Su severidad consolidada
es Major por el efecto en diagnóstico y reproducción; `codebase_details` la llamó
Blocker por su regla de clasificar así toda contradicción con el código. Se conserva
esa valoración original en la tabla; no hay evidencia de pérdida de datos por esa ruta.

## Defectos de código

### GF-01 · Major · Activación reforzada ligada a una versión anterior

Origen: `codigo_seguridad`. Certeza alta por lectura; intercalación no ejecutada.

Evidencia: `prototipo/fiber-rs/src/biblioteca/reforzado.rs:97` lee la instalación;
`:106` compara commit/huella y sigue validando contenido antes del bloqueo de `:146`.
Después recarga el manifiesto, busca únicamente por ID y marca `activo` y
`doble_confirmacion` en `:157`. La actualización usa el mismo cerrojo en
`prototipo/fiber-rs/src/biblioteca/reforzado_propuesta.rs:251` y guarda la versión
nueva apagada en `:443`. El despacho nativo admite solicitudes concurrentes con
`spawn_blocking` en `prototipo/src-tauri/src/biblioteca/mod.rs:648`.

Intercalación: activar V1 valida sus bytes; otra solicitud aprueba una actualización
V2 apagada; activar V1 adquiere el bloqueo y activa la entrada V2 sin comparar de
nuevo su commit/huella. La entrega filtra ambos indicadores en
`prototipo/fiber-rs/src/biblioteca/reforzado_entrega.rs:67`; comprobar los hashes
correctos de V2 no recupera la confirmación de ejecución que solo se dio a V1.

Impacto: una versión nueva puede entregar MCP/comandos sin su segunda confirmación.
Alcance: L5, motor → despacho → entrega al implementador. Requiere mantener lectura,
validación e identidad de la versión dentro de la misma exclusión. No se aplicó cambio.

### GF-02 · Major · Filas antiguas operan sobre el proyecto recién seleccionado

Origen: `codigo_logica_concurrencia`. Certeza alta por lectura; sin reproducción UI.

Evidencia: `prototipo/src/lib/modulos/skills/Skills.svelte:77` y `:97` comienzan
la carga sin vaciar la respuesta anterior; el efecto de `:111` inicia las consultas
al cambiar de proyecto. Los manejadores de `:195`, `:201` y `:208` toman el
`proyectoActivo.id` vigente. Las vistas conservan las filas porque solo muestran
esqueleto cuando `cargando && !respuesta`:
`prototipo/src/lib/modulos/skills/InstaladosBiblioteca.svelte:241` y
`prototipo/src/lib/modulos/skills/ReforzadosBiblioteca.svelte:231`.
Los controles de quitar/actualizar/desactivar no quedan bloqueados por esa carga
(`InstaladosBiblioteca.svelte:309`, `:321`, `:339`; `ReforzadosBiblioteca.svelte:288`).

Escenario: los proyectos P y Q tienen el mismo elemento, posiblemente con versiones
distintas. Al cambiar P → Q, una consulta lenta deja visible la fila de P. Quitar
esa fila manda la operación a Q. También ocurre con desactivar/quitar reforzados.
El hijo limpia selección y confirmación al cambiar proyecto, pero permite iniciar
otra confirmación sobre la lista que sigue visible.

Impacto: modificación de una instalación distinta de la representada por la fila.
Alcance: L3/L5 y selector de proyecto. La identidad de la respuesta y de las acciones
debe permanecer ligada al mismo proyecto durante la transición. No se aplicó cambio.

### GF-03 · Major · Recuperación de candado huérfano pierde exclusión entre procesos

Origen: `codigo_logica_concurrencia`. Certeza alta sobre la intercalación estática;
sin reproducción dinámica ni medición de frecuencia. Es código compartido heredado.

Evidencia: `prototipo/fiber-rs/src/objetivos_store.rs:75` lee el PID y `:78`
comprueba que murió; `:80` borra la ruta sin comprobar que siga siendo el mismo
candado. Los consumidores de A incluyen
`prototipo/fiber-rs/src/cerebro/cupos/almacen.rs:30` y
`prototipo/fiber-rs/src/biblioteca/instalacion_disco.rs:31`.

Dos procesos leen el PID muerto. El primero borra y crea su candado; el segundo
continúa con la lectura anterior, borra el candado vivo del primero y crea otro.
Ambos entran. Los Mutex estáticos solo serializan hilos del mismo proceso.

Impacto: tras un cierre abrupto y recuperación simultánea por dos instancias con
los mismos datos, Cupos puede autorizar dos reservas registrando un incremento;
Biblioteca puede perder actualizaciones. Reemplazar JSON atómicamente no evita esa
pérdida. La recuperación debe conservar exclusión entre procesos. No se modificó
el enganche compartido ni se escribió en `cerebro.md` porque no hubo reparación.

### GF-04 · Nit · Destino MCP numérico sin normalizar evade la lista explícita

Origen: `codigo_seguridad`. Bypass del filtro textual confirmado por inspección;
normalización comprobada sin red con Bun. No se afirma SSRF efectivo en Claude.

Evidencia: `prototipo/fiber-rs/src/biblioteca/reforzado_politica.rs:230` permite
hosts alfanuméricos; `:242` bloquea representaciones textuales concretas y `:258`
devuelve la URL original. `prototipo/fiber-rs/src/biblioteca/reforzado_mcp.rs:217`
conserva el host sin normalizar en el análisis.

`https://2852039166/`, `https://0xa9fea9fe/` y `https://0251.0376.0251.0376/`
pasan esas reglas, mientras `new URL(url).hostname` en Bun da `169.254.169.254`.
El destino mostrado y el bloqueo anunciado no consideran esa equivalencia.
Falta comprobar parser, TLS y permisos de red de Claude; por eso no se clasifica
como acceso a metadatos demostrado. Se debe comparar el host normalizado.

## Diseño y documentación

### GF-05 · Major · Raíz predeterminada de Biblioteca incorrecta

Origen: los tres revisores documentales; una sola incidencia consolidada.

Evidencia: `docs/equipo/diseno-mi-parte.md:120` define `<datos>` como
`<app_data_dir>/fiber`; `:132` y `:133` sitúan Biblioteca bajo `<datos>/biblioteca`.
Sin `ORCHESTOR_DATA_DIR` ni `CASTOR_DATA_DIR`,
`prototipo/src-tauri/src/biblioteca/mod.rs:613`–`:621` usa
`<app_data_dir>/biblioteca`. Cerebro sí usa la raíz `fiber` en
`prototipo/src-tauri/src/cerebro/mod.rs:8`.
`prototipo/fiber-rs/src/biblioteca/aportes.rs:330` admite la carpeta hermana;
`docs/equipo/cerebro.md:482` ya explica esa excepción.

Impacto: diagnóstico, respaldo o reimplementación basados en la tabla buscan
manifiestos/cachés en otra ubicación. El resolver evita concluir que L4 esté
desconectado. Falta distinguir las dos raíces y el caso con variables de entorno.

### GF-06 · Major · Selección observable de memoria incompletamente descrita

Origen: `codebase_details`. Incumplimiento del estándar de reimplementación.

Evidencia: `docs/equipo/diseno-mi-parte.md:174`–`:179` describe notas recientes
relacionadas; `:199`–`:204` explica lecciones, sin estas reglas:
`prototipo/fiber-rs/src/cerebro/notas.rs:35` excluye notas manuales de la misma
tarea, pero admite sus lecciones; `:68`–`:75` recorre lecciones antes de manuales
y corta al exceder el presupuesto, sin buscar notas menores posteriores.

Impacto: con memoria abundante, una reconstrucción basada solo en el diseño
seleccionaría otro contexto. Falta especificar exclusión, prioridad y corte;
no se propone cambiar el algoritmo existente.

### GF-07 · Major · Huella y respuestas de L3 insuficientes para reproducir el contrato

Origen: `codebase_details`. Incumplimiento del estándar de reimplementación.

Evidencia: `docs/equipo/diseno-mi-parte.md:478`–`:503` enumera hashes, pero no
su representación. `prototipo/fiber-rs/src/biblioteca/instalacion_tipos.rs:396`
ordena por ruta y hashea UTF-8 de `v1\ncommit:<sha>\n`, seguido por
`<ruta>\t<hash>\t<bytes>\n` para cada archivo. Las propuestas/respuestas de
`:60`–`:112` y `:145`–`:172` serializan campos en camelCase consumidos por
`prototipo/src/lib/modulos/skills/instalacionServicio.ts`.

Impacto: el texto admite implementaciones razonables con huellas y respuestas
incompatibles. Falta precisar el formato público y las estructuras observables.
No se encontró un fallo del cálculo actual por esta omisión documental.

### GF-08 · Major · Falta evaluación de alternativas exigida por el estándar

Origen: `design_critic`. Hallazgo documental, no fallo operativo nuevo.

Evidencia: `docs/equipo/diseno-mi-parte.md:66` describe arquitectura y `:606`
abre el mapa de implementación, sin una evaluación explícita de alternativas.
El estándar asignado, `resources/document_standards/feature-spec-standard.md:14`,
exige comparar alternativas viables y justificar descartes.

Impacto: el lector conoce la solución, pero no puede evaluar sus principales
decisiones y costes. Falta una comparación retrospectiva, por ejemplo del análisis
léxico frente al semántico y de entrega completa frente a selección de instalados.
Es una exigencia del estándar elegido; no implica que haya que rediseñar la app.

### GF-09 · Major · Coste agregado de L4 sin límite operativo ni análisis suficiente

Origen: `design_critic`. Riesgo sustentado en límites/código, sin degradación medida.

Evidencia: `docs/equipo/diseno-mi-parte.md:500` fija límites por elemento/proyecto;
`:519` limita contexto y `:598` reconoce falta de mediciones.
`prototipo/fiber-rs/src/biblioteca/instalacion_tipos.rs:16`–`:19` permite 100
instalados de hasta 1 MiB y 32 archivos cada uno. `aportes.rs:360`, `:380` y
`:447` leen, verifican, sanean y acumulan su contenido completo.
`prototipo/fiber-rs/src/biblioteca/mod.rs:75` y `:85` reconstruyen por separado
la entrega para contexto y archivos; `aportes.rs:555` vuelve a prepararla para
comprobar integridad.

Impacto potencial: hasta aproximadamente 100 MiB de contenido y 3200 archivos
L3 por entrega, además de estructuras y copias temporales, con trabajo repetido
por tarea concurrente. **No es una medición de memoria pico**, ni ocurre sin usar
instalados. El tope de 8 KiB del prompt no limita esos archivos completos.
Falta documentar esta escala y validar su aceptabilidad frente a la prioridad de
optimización. No se implementó caché, preparación única ni selección nueva.

### GF-10 · Nit · Descubrimiento de A3 con memoria apagada no explicitado

Origen: `implementation_readiness`.

Evidencia: `docs/equipo/diseno-mi-parte.md:208`–`:213` presenta preguntas
independientes de memoria. `prototipo/fiber-rs/src/cerebro/notas.rs:62`–`:67`
solo explica el protocolo en contexto con memoria activa; el proveedor recoge
preguntas independientemente en `prototipo/fiber-rs/src/proveedor_real.rs:478`.
`docs/equipo/cerebro.md:649` sí diferencia esos comportamientos.

Impacto: con A1 apagado el canal funciona si el agente ya conoce cómo usarlo;
el diseño no debe implicar que lo descubrirá automáticamente al atascarse.
No es evidencia de que responder/reanudar esté roto.

## Conexión con Persona B

### GF-11 · Nit · Promesa de patrones protegidos distinta del parser del manifiesto

Origen: `codigo_conexion_b`. Desfase previo a B4; no fallo operativo actual de A.

Evidencia: `docs/equipo/apps.md:20` promete patrones existentes de Fiber.
`prototipo/fiber-rs/src/contratos/manifiesto.rs:50` valida con
`ruta_relativa_valida`, que rechaza `pruebas/**`, mientras el registro usa
`patron_valido` en `prototipo/fiber-rs/src/contratos/registro.rs:65`.
El lector del manifiesto solo tiene llamadores de pruebas en la revisión.

Impacto: la futura conexión B4 no puede apoyarse en esa promesa sin alinearla.
No se tocaron `apps.md`, carpetas B ni contratos.

No se encontró Blocker/Major nuevo confirmado en la conexión con B. Registros,
enganches y transmisión/restauración de contexto están presentes en los flujos
examinados. Apps conserva `ACTIVO=false`, acciones/herramientas vacías y panel
explícito; la ausencia de B1–B8 no se presenta como regresión de A.
La diferencia entre la raíz Apps de Tauri (`src-tauri/src/apps/mod.rs:6`) y la
de MCP (`fiber-rs/src/contratos/mcp.rs:23`) queda como decisión pendiente antes
de persistir datos; hoy no demuestra datos divididos porque el área está vacía.

## Verificación, pendientes y límites

Ejecutado por la raíz desde `prototipo/`, con dependencias locales existentes:

| Comprobación | Resultado actual |
| --- | --- |
| `bun test src` | 651 correctas, 0 fallos, 138 archivos |
| `bun run check` | 0 errores, 0 avisos; 795 archivos; máximo 902 líneas, límite 950 |
| `git diff --check` | Correcto |
| Cargo | No ejecutado: no se modificó Rust; no se trasladan resultados históricos a esta ronda |

Los tests verdes no refutan carreras identificadas por lectura ni certifican UI
real. No se agregaron pruebas o reproducciones que mutaran datos. La única
comprobación auxiliar del auditor de seguridad fue normalizar URLs con Bun,
sin conexiones. No hubo instalaciones, descargas, Node, Playwright, Chromium,
Electron, credenciales, servicios reales, migraciones ni Git de escritura.
Se conservó `CARGO_TARGET_DIR`.

Pendientes ya reconocidos por el diseño, separados de los hallazgos nuevos:
QA-04 y recorrido Tauri posterior; catálogo completo real; sesiones L4 con
Claude/Codex/Gravity; MCP L5 real solo en Claude; cuotas y OSV reales; límites
léxicos A4/A5 y detección parcial A6; aceptación humana expresa de `rompe`;
presupuesto estimado de A8 sin tope estricto de factura; crecimiento acumulado
de assets y falta de medidas de binario, arranque, memoria y fluidez.

No se verificaron Windows, Android físico, aislamiento efectivo de CLIs,
renderizado WebKit/Tauri, teclado/lector de pantalla ni rendimiento en hardware.
Falta reproducir dinámicamente GF-01 a GF-03 y resolver los hallazgos; no hay
autorización para repararlos en esta tarea. Solo se agregó este informe.
