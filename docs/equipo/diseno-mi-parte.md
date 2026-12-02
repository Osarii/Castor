# Diseño de lo construido · Persona A · Cerebro y Biblioteca

Estado revisado el **1 de diciembre de 2026**. Este documento describe A1–A8 y
L1–L5 en el código de esta carpeta de trabajo; no propone funciones nuevas ni
autoriza cambios de código. La autoridad de alcance es [plan-equipo.md](../plan-equipo.md).
La arquitectura general está en [ARQUITECTURA.md](../ARQUITECTURA.md).

Actualizado tras resolver Goldfish: precisiones y límites nuevos se detallan en
[auditoria-resuelta.md](auditoria-resuelta.md). Las verificaciones del cierre
original se conservan como historial y no sustituyen las de esa resolución.

Quimera, antes Castor, es una aplicación Svelte 5 y Tauri 2. Su motor Rust,
Fiber, ejecuta misiones con supervisor, implementador y auditor en copias Git
aisladas. Un objetivo persistente contiene tareas y fases; una fase verificada
todavía necesita integración humana. Claude, Codex y Gravity son proveedores
mediante CLI, no modelos locales. La app Android comparte parte del proyecto,
pero eso no demuestra que estos recorridos del escritorio funcionen en Android.

## Alcance y criterio de evidencia

Persona A mantiene Cerebro, Biblioteca y el panel existente Skills y plugins.
Persona B mantiene Apps, su motor, adaptador, interfaz y plantillas. Las áreas
se comunican mediante `contratos/`; A no importa el motor de B. En esta ronda
original se agregó únicamente este documento. La resolución posterior corrige
los defectos de A y un candado compartido mínimo, registrados en `cerebro.md`,
sin modificar contratos, configuración, datos reales ni archivos de B.

Las carpetas propias son `prototipo/fiber-rs/src/cerebro/` y `biblioteca/`,
`prototipo/src-tauri/src/cerebro/` y `biblioteca/`,
`prototipo/src/lib/modulos/cerebro/` y `skills/`; también corresponden a A
`prototipo/src/lib/servicios/cerebro.ts`, `prototipo/src-tauri/src/skills.rs`
y `docs/equipo/cerebro.md`. Los registros, contratos, proveedor, objetivos,
estilos globales y manifiestos de dependencias son compartidos, no propiedad de A.

El problema conjunto es evitar que cada implementador empiece sin antecedentes,
repita fallos, continúe atascado o entregue cambios sin conocer su impacto; y
permitir explorar e incorporar instrucciones y herramientas externas con una
aprobación verificable. Se reutilizan almacenamiento, aislamiento, cuotas,
despacho e integración existentes. No se crea otro orquestador ni otro cliente
de autenticación.

Se distinguen tres evidencias: recorrido conectado en código, pruebas locales
con repositorios temporales y ejecutores inyectados, y uso real con agentes o
interfaz nativa. Las dos primeras no sustituyen la tercera. Las notas antiguas
de [cerebro.md](cerebro.md), [biblioteca.md](biblioteca.md) y
[linea-base.md](linea-base.md) describen etapas anteriores: sus afirmaciones de
Fase 0 o `ACTIVO = false` no son el estado actual. El historial de enganches
permanece en Cerebro; este diseño consolida el resultado, sin agregar enganches.

| Función | Resultado frente a «Listo cuando» |
| --- | --- |
| A1 | Lectura entre tareas conectada y cubierta por pruebas, incluidas entregas concurrentes. |
| A2 | El diagnóstico observado del fallo llega al prompt siguiente; la causa raíz no se da por confirmada. |
| A3 | Pausa, pregunta, respuesta y continuación conectadas, con persistencia y recuperación probadas localmente. |
| A4 | Selección acotada de rutas relacionadas para el implementador; relaciones aproximadas, sin cuerpos de archivos. |
| A5 | Borrados usados producen `rompe`; análisis incompletos o ambiguos requieren revisión. |
| A6 | Secretos, posibles suplantaciones y versiones vulnerables producen `rompe` dentro de la cobertura declarada. OSV real no verificado. |
| A7 | Pantalla y compuerta de integración usan el mismo peor nivel y aprobación ligada al candidato. |
| A8 | Bloqueo de cuenta, reservas y escalera probados localmente. El dinero es estimado para Claude; falta tope estricto de factura. |
| L1 | Ocho categorías, detalle y respaldo conectados; parser corregido tras QA. Falta repetir catálogo completo en Tauri. |
| L2 | Cuatro rankings y empresas conectados con procedencia, fecha y alcance; no se inventan cifras ni componentes. |
| L3 | Preparar, aprobar, actualizar y quitar por proyecto probados con datos temporales; sin instalación real en esta revisión. |
| L4 | Entrega al implementador probada con ejecutor inyectado para los tres proveedores. La pantalla declara pendientes sus sesiones reales. |
| L5 | Análisis, guardado apagado y activación reforzada conectados. MCP solo para Claude; Codex/Gravity incompatibles y Claude real pendiente. |

No se declara terminado todo el plan. [errores-tester.md](errores-tester.md)
conserva QA-04: no se conoce la causa de la indisponibilidad de proyectos de
aquella sesión. Bloqueó la QA interactiva de A1–A7 y L3–L5. Los diagnósticos y
el reintento manual mejorados no prueban resuelto ese bloqueo.

## Arquitectura y contratos compartidos

El recorrido del escritorio es **vista → servicio TypeScript → comando Tauri
→ motor Rust**. La interfaz presenta y confirma; Tauri identifica la carpeta de
datos y realiza HTTP; Fiber analiza y persiste. El motor no hace peticiones de
internet. El trabajo de disco y procesos del comando Cerebro se despacha con
`spawn_blocking`; las consultas HTTP nativas son asíncronas. Biblioteca separa
sus adaptadores de red de las operaciones locales del motor.

Los comandos registrados son `cerebro(accion, datos)`, `biblioteca(accion,
datos)` y el comando de B, `apps(accion, datos)`. El registro nativo compartido
restringe sus llamadas a la ventana `main`. Los errores de área usan
`CEREBRO_...` o `BIBLIOTECA_...`; Cerebro redacta el error al salir del despacho.
No se añaden comandos independientes por función.

Los tipos públicos de `fiber-rs/src/contratos/` mantienen estas responsabilidades:

| Tipo | Campos y significado |
| --- | --- |
| `Nivel` | JSON `bien`, `revisar`, `rompe`, de menor a mayor gravedad. |
| `Hallazgo` | `origen`, `nivel`, `mensaje` en español, `archivo` relativo opcional y `linea` opcional. |
| `BloqueContexto` | `origen`, `titulo`, `texto`; información no confiable, nunca permisos u órdenes de sistema. |
| `ArchivoAportado` | `ruta`, `contenido`; ruta relativa a `.quimera/aportes/`, antepuesta por el motor. |
| `Tarea` | `repo`, `copia`, `base_commit`, `tarea_id`, `objetivo`, `archivos`. Se distingue el alcance autorizado del conjunto de archivos cambiados. |
| `ResultadoTarea` | `tarea_id`, `paso`, `resumen`, `hallazgos`. Permite recoger aportes también al fallar. |
| `Modulo` | Enganches `contexto`, `comprobar`, `al_terminar`, `protegidos`, `archivos`; por defecto no aportan nada. |

El registro de contratos calcula el **peor nivel**, captura fallos de módulos y
los convierte en `revisar`. Un módulo que no pudo comprobar no obtiene `bien`.
Los bloques cuentan bytes UTF-8 de origen, título y texto: máximo 4 KiB por
bloque y 16 KiB combinados entre áreas. Los excesos y rutas inválidas requieren
revisión; los límites propios de cada área no anulan este límite conjunto.
La vía automática exige `bien`; la aceptación humana de A7 es una vía distinta.

`agents.rs` abre el ámbito de datos de Cerebro por hilo. El proveedor transporta
`ContextoModulo { proyecto_id, datos_dir }` con restauración RAII mediante
`con_contexto`. Así Biblioteca conoce el proyecto sin cambiar `Tarea` ni el
trait. El contexto/aportes son para el implementador: supervisor y auditor no
reciben instrucciones instaladas, memoria ni directorio. Si hay datos privados
en `.quimera/`, el auditor utiliza la separación de copia y aislamiento existente.

Las comprobaciones se conectan al candidato del implementador y a la integración.
Antes de integrar se materializa el **commit candidato exacto**, no el árbol
editable. Se evita esa copia extra si Cerebro no tiene Impacto/Seguridad activos,
Apps no tiene comprobaciones y Biblioteca no tiene manifiestos del proyecto.
Un error de estado no se interpreta como desactivación segura. `ACTIVO = true`
en Cerebro y Biblioteca expresa capacidad, no activación humana de cada opción.

`.quimera/` es un canal reservado de trabajo. Se excluye de alcance, diffs y
commits nuevos; integración/publicación rechazan commits que la cambien.
Un aporte no modifica el alcance autorizado ni convierte su texto en permiso.

## Datos, seguridad y recursos comunes

La raíz del motor se obtiene de `ORCHESTOR_DATA_DIR`, después `CASTOR_DATA_DIR`
y, en su ausencia, `<app_data_dir>/fiber`. En lo siguiente `<datos>` significa
esa raíz. Biblioteca tiene otra raíz, `<biblioteca>`: si hay una de esas variables,
usa `<variable>/biblioteca`; sin ellas usa `<app_data_dir>/biblioteca`, hermana de
`fiber/`. `aportes::resolver_carpeta_biblioteca` reconoce esa carpeta hermana;
no se trasladan datos ni se cambia el formato. Los datos son locales por PC, con JSON versionado; no se sincronizan
entre compañeros. No se usa Supabase para memoria o instalaciones.

| Ubicación | Contenido y clave de separación |
| --- | --- |
| `<datos>/cerebro/<hash>.json` | Memoria A1/A2; hash SHA-256 de la ruta canónica del directorio Git común. Worktrees del mismo repo comparten memoria. |
| `<datos>/cerebro/directorio/<hash>.json` | Activación A4, índices por commit y opción `impacto` de A5. |
| `<datos>/cerebro/seguridad/<hash>.json` | Activación y respuestas OSV de A6 por repositorio. |
| `<datos>/cerebro/cupos/estado.json` | Configuración, contadores y cuentas A8 para toda la PC. |
| Almacenes existentes de objetivos/evidencias | Espera A3, identidad de misión, mensajes de pregunta/respuesta y consumo observado. |
| `<biblioteca>/` | Cachés de catálogo, contenido, búsqueda GitHub, tendencias y empresas. |
| `<biblioteca>/proyectos/<hash>/` | Manifiestos `instalados.json` y `reforzados.json`, contenido y `contenido-reforzado/`; hash del ID validado de proyecto. |
| Propuestas de Biblioteca | Documentos temporales previos a aprobar; no equivalen a una instalación activa. |
| `.quimera/notas.json`, `.quimera/pregunta.md`, `.quimera/aportes/biblioteca/` | Intercambio dentro de la copia aislada, nunca datos a entregar al repositorio. |

No se unifican las dos identidades: Cerebro usa el Git común para reunir
worktrees; Biblioteca usa el ID de proyecto que recibe del motor/selector.
No se supone que una ruta o un ID proporcionados por una vista sean seguros.
Se validan versiones, tamaños, rutas y archivos regulares; se rechazan enlaces
en los puntos de lectura/escritura protegidos. Se reutilizan `BloqueoArchivo`,
cerrojos de proceso y reemplazos atómicos. Un JSON persistente dañado no se
sobrescribe fingiendo que es un proyecto vacío.

Se aplica `secretos::redactar` y, donde corresponde, el saneador de diagnósticos
del proveedor antes de persistir o entregar notas, lecciones, preguntas y
contexto. A6 informa ubicación y motivo, sin el secreto ni su línea de código.
Estos detectores son heurísticos: no certifican ausencia de secretos desconocidos.
La revisión Skillspector también es externa y no garantiza seguridad.

Las instalaciones se guardan en datos de Quimera por proyecto, nunca en
`~/.claude`, `~/.codex` ni `~/.gemini`. No se ejecuta el instalador del catálogo,
ni scripts de sus archivos. MCP de Cerebro publica únicamente `cerebro_listar`.
Biblioteca tiene despacho de lectura `biblioteca_*` con lista permitida y rechazo
de modificaciones humanas, pero `herramientas()` devuelve una lista vacía:
no se anuncia un catálogo MCP de Biblioteca que el código no publica.

## A1 · Memoria colaborativa

**Problema.** Las tareas aisladas pierden decisiones y avances de sus compañeras.
La solución es un almacén optativo por repositorio, independiente de los prompts
o resúmenes generales de la misión.

**Recorrido y contrato.** Cerebro → Memoria y lecciones usa `listar {repo}`,
`activar {repo, activo}` y `borrar {repo, id}`. Activar habilita captura y entrega;
desactivar conserva notas y deja de usarlas. Listar un proyecto nuevo no crea
memoria. El implementador puede dejar un documento `version:1` en
`.quimera/notas.json`, con `notas: [{tipo, texto, archivos}]`. Los tipos son
`avance`, `comentario`, `pregunta`, `leccion`, `decision`; una nota `pregunta`
no pausa la misión. El motor asigna tarea e ID, redacta y recoge al terminar,
también tras un fallo. El original se elimina después de guardar, y se conserva
si la entrega es inválida o no puede persistirse.

**Datos y decisiones.** El ID por contenido deduplica entregas repetidas. Una
instantánea atómica permite que la invocación siguiente lea notas ya entregadas
por otra tarea, incluidas paralelas; no modifica invocaciones en vuelo. Selecciona
notas recientes de archivos relacionados con el alcance y notas sin archivo,
que son del proyecto. Se excluyen notas manuales de la misma tarea; sus lecciones
con caducidad sí se admiten. Se recorren primero las notas con caducidad en orden
inverso de inserción y luego las manuales en ese mismo orden. Se reserva 1024 bytes
para el protocolo y se cuenta el JSON UTF-8 más 128 bytes por nota. Al superar
12 KiB se corta el recorrido: no se buscan notas posteriores más pequeñas.
La interfaz filtra tipo, texto, tarea y archivo; borrar
pide confirmación y afecta al siguiente contexto, sin sondeos.

**Límites.** Entrega: 16 notas/32 KiB; nota: 2 KiB de texto y 3000 bytes JSON,
16 rutas relativas de hasta 512 bytes. Proyecto: 200 notas/512 KiB. El contexto
de memoria reserva hasta 12 KiB con margen de metadatos. Al llenarse no borra
notas manuales para hacer espacio: informa el límite y solicita borrarlas.

## A2 · Lecciones de fallos

**Problema.** Un reintento puede repetir exactamente un error que el motor ya
observó. Se transforma evidencia de implementación, pruebas o auditoría fallidas
en una nota `leccion`, usando la activación y almacén de A1.

**Recorrido y contrato.** El proveedor llama a `lecciones::implementacion`,
`pruebas` y `auditoria`. El texto identifica la etapa y dice «causa raíz sin
confirmar»: registra lo observado, sin pedir otro modelo ni inventar explicación.
El siguiente implementador recibe las lecciones pertinentes por `Modulo::contexto`.
No hay comando o pantalla de aprendizaje aparte: se consultan y eliminan en
Memoria y lecciones mediante los comandos de A1.

**Datos y límites.** Caducan a los 30 días. Se conservan como máximo 64 notas
con caducidad, reemplazando las antiguas de ese grupo; las notas manuales no
se eliminan por esa poda. Deduplicación por diagnóstico/rutas, resumen acotado
y hasta 16 rutas. Un fallo de almacenamiento produce `revisar`, sin ocultarlo.
Éxito, preguntas, espera por cupos y cancelación no se convierten en lecciones.
No se entrega memoria al auditor ni se crea almacén si A1 no se activó.

## A3 · Preguntar al atascarse

**Problema.** Seguir reintentando sin información humana consume cuota y puede
producir decisiones incorrectas. Preguntar es un uso explícito independiente
de la activación de memoria.

Con memoria activa, `notas::contexto` explica también el protocolo de pregunta.
Con memoria apagada el proveedor sigue recogiendo preguntas, pero ese bloque no
se entrega: el agente debe conocer el canal por otro medio. A3 no garantiza que
descubra por sí solo cómo preguntar cuando A1 está apagado.

**Recorrido y contrato.** El implementador escribe `.quimera/pregunta.md`,
archivo regular UTF-8 de 1–2048 bytes, sin NUL, y termina con código 0. Antes de
recogerlo el proveedor conserva cancelación, alcance y comprobaciones normales.
La evidencia queda `BLOCKED`, motivo `CEREBRO_PREGUNTA`; la tarea queda
`EsperandoAprobacion`. No ejecuta pruebas ni auditoría durante la espera.
Una entrega vieja se limpia antes del siguiente turno; un archivo inválido no
se acepta como pregunta. Se sanea el texto antes de persistirlo.

La sección Preguntas usa `preguntas {repo}` y `responder {repo, objetivo, tarea,
mision, respuesta}` o `cancelar_pregunta` con la misma identidad sin respuesta.
La respuesta admite 1–900 caracteres Unicode sin NUL. Se comprueban proyecto,
misión y estado actuales, y se rechazan respuestas repetidas, antiguas o a
objetivos vencidos/cancelados. Cancelar descarta la tarea, con confirmación UI.

**Datos y continuación.** Se reutilizan evidencias, objetivos y cola de mensajes;
no hay un segundo almacén de preguntas. Responder prioriza pregunta y respuesta
para el próximo turno, marca la tarea pendiente/aprobada y despierta el trabajador
existente bajo su coordinación. Si no puede despertar, la respuesta queda guardada,
el objetivo pausado y la interfaz informa continuar desde Tareas. Reiniciar o
listar no llama proveedores; recuperar dos veces no devuelve reservas dos veces.
Se liberan solo invocaciones no usadas; las llamadas reales conservan su coste.

**Límite.** No conserva como verificado trabajo parcial sin pruebas. La respuesta
no amplía permisos ni salta horarios, presupuesto, aislamiento o archivos protegidos.
Una interrupción anterior a la evidencia terminal mantiene la recuperación incierta
existente; no se inventa una pregunta ni un reintento automático.

## A4 · Directorio inteligente

**Problema.** Entregar un árbol entero desperdicia contexto y oculta relaciones.
Se calcula un índice léxico del commit base y se aporta solo su vecindario útil.

**Recorrido y contrato.** `directorio_estado {repo}` solo consulta;
`directorio_calcular {repo}` calcula HEAD y activa; `directorio_desactivar {repo}`
deja de usarlo y conserva el índice. Es independiente de A1. En una misión se
indexa `Tarea.base_commit`, nunca cambios locales sin commit. La vista permite
búsqueda, árbol por carpetas y relaciones entrantes/salientes.

**Datos y decisiones.** Se guardan rutas/relaciones y hasta tres índices por
proyecto/commit, sin cuerpos, objetivo ni textos originales de imports. Un
acierto de caché no relee fuentes; una nueva base se indexa en el siguiente turno
solo si A4 está activo. Git lee blobs regulares juntos con `cat-file --batch`,
mediante el capturador con entrada por tubería, evitando un proceso por archivo.
Se inhabilitan protocolos y descarga diferida de objetos: un clon parcial sin
objetos falla localmente en vez de consultar un remoto.

**Cobertura y límites.** `.ts`, `.tsx`, `.svelte`, `.rs`, `.py`; imports locales,
reexportaciones, `mod/use` y paquetes Python aproximados, incluidos `$lib/` y
`@/` convencionales. Hasta 256 archivos, 64 KiB por fuente, 4 MiB acumulados,
2048 relaciones y ocho segundos; árbol Git hasta 2 MiB, índice 512 KiB y
documento 2 MiB. Excluye dependencias, salidas y carpetas reservadas.
Índices parciales se muestran como tales y se reutilizan; errores no son éxito vacío.

El contexto prioriza rutas mencionadas, nombres del objetivo o coincidencias
de alcance, hasta 32 semillas y sus relaciones directas. No rellena con archivos
arbitrarios. Aporta un bloque de texto de hasta 3700 bytes, más metadatos dentro
de 4 KiB; no entrega cuerpos ni amplía alcance. No es un compilador: macros,
aliases personalizados, imports calculados y módulos inline pueden escapar.

## A5 · Impacto de los cambios

**Problema.** Borrar un archivo o símbolo puede romper consumidores que no están
en el alcance editado. Se compara la base con el candidato usando el lector y
las relaciones de A4, sin ejecutar código del proyecto.

**Recorrido y contrato.** `impacto_estado`, `impacto_activar`,
`impacto_desactivar`, `impacto_analizar`, con `{repo}`. El análisis local compara
HEAD y árbol editable, incluidos archivos nuevos; admite `base_commit` completo
opcional en motor. No activa la comprobación. Activarla requiere A4; desactivar
A4 desactiva también Impacto, mientras desactivar Impacto conserva A4. La opción
`impacto`, predeterminada falsa, reside en el documento versionado del directorio.

`Modulo::comprobar` usa siempre base/copia de la tarea y emite `cerebro.impacto`.
Borrado con consumidores sobrevivientes: `rompe`; cambio de firma, visibilidad
o estructura: `revisar`. Borrado sin usos encontrados: `bien` informativo,
explicando que no demuestra ausencia de usos. Las relaciones consideran rutas
antes y después; un renombrado con imports corregidos no se bloquea por el nombre
viejo. Cambios solo en cuerpos no se presentan como cambios de firma.

**Límites y riesgo.** Ocho segundos, límites de fuentes de A4, 1024 símbolos por
archivo/8192 por candidato, 2048 relaciones, 256 cambios y 16 consumidores
mostrados por cambio. Referencias sin resolver, incluso externas, fuentes
omitidas y ambigüedad producen `revisar`. No se guardan cuerpos ni firmas.
Es análisis léxico por nombres y relaciones: homónimos pueden dar falsos positivos;
reexportaciones, usos indirectos, métodos, reflexión y consumidores externos
pueden escapar. No es una prueba de compatibilidad semántica completa.

## A6 · Secretos y dependencias

**Problema.** Un candidato puede agregar credenciales, una versión vulnerable
o un nombre parecido al de un paquete popular. Se revisa el cambio, no todo
el historial, y no se instalan dependencias para analizarlo.

**Recorrido y contrato.** `seguridad_estado`, `seguridad_activar`,
`seguridad_desactivar`, `seguridad_analizar`, con `{repo}`. Analizar sin red
compara HEAD con el árbol local, incluido índice y archivos nuevos. El adaptador
nativo agrega `seguridad_consultar {repo}` para consultar OSV explícitamente;
IPC no puede aportar resultados OSV propios. Abrir la sección solo lee estado;
analizar no activa. Activada, la comprobación usa el candidato exacto de misión
e integración y el origen `cerebro.seguridad`.

**Análisis.** Secretos solo en líneas agregadas; se fuerza diff textual sin
textconv/diff externo para que atributos Git no los oculten. Se combinan los
detectores existentes y patrones de credenciales literales/AWS. Se informa la
primera ubicación por archivo sin mostrar valor, parche ni ruta sospechosa.
Se comparan dependencias nuevas/cambiadas de `package.json`, `Cargo.toml` y
requirements, además de bloqueos interpretables. Incluye transitivas en
`bun.lock` de texto v1/v2, `Cargo.lock` v3/v4 canónico y bloqueos npm JSON
v2/v3; los aliases conservan el nombre real. Otros formatos o versiones no
resolubles, incluido TOML complejo, generan revisión, sin adivinar versiones.

**Red y datos.** OSV recibe únicamente ecosistema, nombre y versión exacta
elegibles, hasta 100 dependencias. Usa `https://api.osv.dev/v1/querybatch`, sin
redirecciones, conexión de cuatro segundos, plazo de doce y respuesta máxima
256 KiB. El motor guarda por proyecto `{paquete, vulnerable, consultado}`, hasta
100 respuestas/128 KiB, con vigencia menor a 24 horas. Si la consulta falla se
invalidan resultados anteriores de esa consulta: falta de red no significa seguro.
La compuerta automática usa caché; no llama OSV por su cuenta.

**Resultado y límites.** Posible secreto, posible suplantación o versión
vulnerable: `rompe`. Falta de versión exacta, caché reciente, formato o análisis
completo: `revisar`. Respuesta OSV sin vulnerabilidades: `bien` con advertencia
de que no garantiza seguridad. No detecta todo paquete malicioso ni todo secreto;
la lista local de nombres populares y el diff tienen cobertura finita. Una
consulta explícita revela metadatos de dependencias a OSV, no el código fuente.
La lectura admite hasta 256 archivos cambiados, 256 KiB por archivo y 4 MiB
acumulados; binarios, enlaces o límites excedidos no se presentan como seguros.

## A7 · Veredicto antes de integrar

**Problema.** Los hallazgos dispersos no permiten una decisión humana sobre un
candidato concreto. Fases → Integrar fase carga la revisión de Cerebro bajo demanda.

**Contrato.** `veredicto_analizar {id, tarea}` devuelve `nivel`, `hallazgos`,
`no_ejecutadas`, `base`, `candidato`, `destino`, `rama_destino`, `huella`.
`veredicto_integrar {id, tarea, huella, confirmado:true, aceptar_rompe}` vuelve
a comprobar bajo la compuerta serial de Objetivos. La UI presenta «Puedes traerlo»,
«Revisa esto antes» o «No lo traigas» según contratos, sin recalcular el nivel.
Agrupa por origen y muestra archivo/línea, fase, omisiones y commits.

**Decisiones y datos.** Solo fases verificadas y pendientes de integrar. La
huella SHA-256 incluye informe, identidad Git, objetivo/tarea, revisión de plan,
base, candidato, HEAD y rama destino. Si cambia el resultado o esas identidades,
hay que revisar otra vez. No persiste informes o aprobaciones. No inicia agentes,
no consume cuota y no vuelve a ejecutar las pruebas ni auditoría previas. Muestra
comprobaciones desactivadas/no realizadas; no activa A5/A6. Un informe vacío no
certifica lo omitido. Biblioteca participa con el ID de proyecto correcto.

**Seguridad y límite.** `revisar` puede integrarse por decisión humana. `rompe`
exige además una casilla inicial desmarcada y `aceptar_rompe:true`; la acción se
presenta como integrar de todos modos con ese riesgo. No es bloqueo humano
absoluto. `.quimera/`, candidato cambiado, falta de verificación o conflictos
no se eluden con esa aceptación. La entrada automática heredada sigue exigiendo
`bien`. El cerrojo de proceso no controla escrituras Git de programas externos.

## A8 · Cupos, presupuesto y escalera

**Problema.** Insistir con una cuenta agotada o lanzar llamadas concurrentes sin
reserva desperdicia recursos. Las reglas son optativas y abarcan las misiones
de todos los proyectos de esta PC, no terminales manuales ni chat del asistente.

**Contrato.** `cupos_estado`, `cupos_guardar {config}`, `cupos_confirmar
{clave, confirmado:true}`; Tauri agrega `cupos_cuenta` y `cupos_consultar` con
`{proveedor, cuenta}`, reutilizando Cuotas. `config` contiene `recordar`,
`diario` opcional, `escalera` por proveedor y `gasto` opcional con
`diario_centavos`, `invocacion_centavos`, `estimacion_aceptada`. Todo comienza
apagado; consultar estado ausente no escribe. Configurar/confirmar no despierta tareas.

**Control.** Se comprueban los roles antes de preparar misión y se reserva antes
de cada CLI. Un bloqueo de implementador evita gastar primero en supervisor.
Cuota agotada se reconoce mediante señales acotadas del CLI, también JSON de
error con salida cero. Se guarda proveedor y hash de identidad de perfil, sin
credenciales, ruta, prompt o respuesta. Fechas Unix/retry-after explícitos pueden
liberar al vencer; sin fecha fiable se requiere lectura compatible fresca o
confirmación humana. Una lectura fallida, anterior o incompleta no libera.
Se reutiliza la caché de cinco minutos de Cuotas; Claude/Gravity requieren la
alternativa humana donde no hay lectura compatible. No se adivinan fechas en prosa.

**Reservas y escalera.** Tope diario de 1–1000000 invocaciones, por día UTC;
se cuentan reservas autorizadas, incluso si falla arrancar, sin reconstruir uso
anterior o de otras apps. El candado/guardado atómico impide excederlo entre
misiones paralelas. Cambiar reglas no devuelve reserva; retroceder el reloj
tampoco. Escaleras de 2–8 modelos distintos por proveedor, orden económico
declarado por la persona, sin precios precargados. Un fallo del CLI mueve el
peldaño del próximo turno; éxito lo devuelve al primero. Conserva esfuerzo y
permisos; no repite dentro de la llamada ni escala por cuota, sesión o cancelación.

**Dinero y límites.** Se reservan centavos enteros: el menor entre máximo por
invocación y saldo diario. Claude recibe `--max-budget-usd` antes del prompt;
no se devuelve la reserva por fallo. Con presupuesto monetario activo se bloquean
Codex/Gravity por no tener control compatible. El resultado de límite monetario
pausa sin escalar. Es una **estimación aceptada**, no gasto observado ni tope
estricto de factura; no incluye servicios MCP ni llamadas ya iniciadas. No se
certificó aquí la compatibilidad del CLI instalado con ese control.

La espera conserva misión/variante y recibos reales, no consume reintentos ni
provoca sustitución automática. Se continúa con la autorización existente de
fase, pasando otra vez por el guardia; no hay reanudador nuevo. Estado v1 hasta
128 KiB/128 perfiles, cuatro roles por perfil. El campo monetario opcional y su
contador predeterminado mantienen lectura de estados anteriores sin migración
al arrancar. Almacén inaccesible/dañado detiene por espera, no autoriza gasto.

## L1 · Catálogo y contenido

**Problema.** La búsqueda GitHub sola no ofrece un catálogo de instrucciones y
herramientas con metadatos comparables. Skills y plugins presenta skills, agentes,
comandos, MCPs, plugins, ajustes, hooks y mods. Los tres últimos solo se ven;
L3 instala texto y L5 trata las categorías ejecutables por separado.

**Contrato y recorrido.** Tauri `biblioteca` atiende `catalogo`/`buscar`,
`detalle {id}`, `archivo` y `github_buscar`; el motor ofrece búsqueda/detalle de
caché, filtros y paginación. Catálogo → detalle → archivos muestra contenido,
autor, licencia o ausencia explícita, y revisión de terceros. No se considera
licencia de cada elemento la licencia general del repositorio. La ausencia de
autor/licencia/revisión no se reemplaza por un dato inventado. `DO_NOT_INSTALL`
bloquea instalar y `CAUTION` exige aceptación; ninguna etiqueta es garantía.

**Fuente y seguridad.** La aplicación consulta `components.json` de aitmpl.com
mediante `reqwest` nativo; no desde la vista. Valida esquema, tipos y rutas, y
mantiene respaldo de caché o explorador GitHub. Admite `source` estructurado de
plugins. Omite plantillas adicionales sin `path`, fuera de las ocho categorías;
no fabrica rutas ni relaja las rutas explícitas. Ver contenido puede leer la
rama remota; **instalar** exige la descarga fijada a commit de L3/L5.

**Recursos y límites.** Solo HTTPS/hosts permitidos: aitmpl.com/www.aitmpl.com,
API GitHub y raw GitHub según operación. Redirecciones se validan y acotan;
raw/API no las siguen. Catálogo: 10 MiB/20 s; archivo de exploración:
512 KiB/12 s; API GitHub: 1 MiB/12 s. Caché catálogo una hora, archivo seis
horas, GitHub una hora; hasta 64 contenidos y 12 búsquedas. Hay caché nativa
reutilizable bajo demanda; no se trae catálogo al iniciar la aplicación.
Una fuente cambiante puede volver a requerir adaptar el parser. La corrección
de `templates` tiene regresión local, pero el detalle real posterior sigue pendiente.

## L2 · Rankings y empresas

**Problema.** Comparar popularidad sin fecha o procedencia convierte métricas
parciales en promesas. Se muestran top del día, semana, en subida y más
instalados, más empresas con origen oficial/comunidad explícito y sin logotipos.

**Contrato.** `ranking {lista, tipo, limite, forzar}`, `rankings_resumen`,
`empresas {origen, texto, orden, limite, forzar}`, `empresa_detalle {slug,
forzar, cargarCatalogo}`. El detalle de empresa puede abrir su URL validada
mediante `abrir_url_empresa`. Las respuestas incluyen `fuente`, `fechaDato`,
`actualizadoEn`, `desdeCache`, `aviso`, `alcanceCifras`; una asociación ambigua
al catálogo deja `catalogoId:null`. Las cifras representan instalaciones
registradas por ese catálogo, no el mercado mundial.

**Datos y decisiones.** `trending-data.json` y `companies.json` usan cachés
versionadas de 30 minutos/una hora, con respaldo ante error. Listas enriquecen
solo con catálogo ya guardado; detalle carga catálogo bajo demanda si la fuente
declara componentes. No atribuye elementos cuando solo hay conteos. Empresas
mixtas conservan la distinción oficial/comunidad por componente. Si falla
tendencias, solo «más instalados» puede usar conteos del catálogo, con fuente
y aviso reales. No se inventan cifras diarias/semanales ni crecimiento.

**Límites.** Respuesta remota hasta 4 MiB/15 s; JSON remoto validado. Fechas
con hora se presentan en UTC; el formateador tolera únicamente la `Z` redundante
tras un desplazamiento. No cambia la fecha cruda ni interpreta texto desconocido
como una fecha inventada. El contrato detallado de interfaz se conserva en
[biblioteca-rankings.md](biblioteca-rankings.md).

## L3 · Instalar, actualizar y quitar texto por proyecto

**Problema.** Copiar contenido remoto mutable sin revisión impide saber qué se
aprobó. La unidad de aprobación es una propuesta con todos sus archivos y huellas.

**Recorrido y contrato.** `preparar_instalacion {proyectoId, id,
proyectoNombre?, forzarCatalogo?}` consulta el commit de la fuente permitida
`davila7/claude-code-templates` y descarga los archivos declarados/resueltos del
elemento en ese SHA. No clona ni usa instaladores. La propuesta presenta
contenido completo, cambios frente a instalación anterior, commit, hashes,
licencia y revisión. `aprobar_instalacion` exige `proyectoId`, `propuestaId`,
`commitSha`, `sha256Total`, `archivosRevisados`, `aprobado:true` y, con CAUTION,
`aceptoPrecaucion:true`. El motor vuelve a validar contenido y conjunto de hashes.
No basta la casilla de un único archivo para aprobar el conjunto.

La huella de conjunto es SHA-256 hexadecimal minúscula de los bytes UTF-8 de
`v1\ncommit:<commitSha>\n`, seguidos por una línea
`<rutaRelativa>\t<sha256>\t<bytes>\n` por archivo, ordenado por ruta con el orden
de `String` de Rust. Los saltos son LF, el tamaño es decimal sin relleno y cuenta
bytes del texto, no caracteres. No se hashea JSON ni el orden original de descarga.

Las respuestas usan camelCase (opcionales serializados como `null`):

| Estructura | Campos observables |
| --- | --- |
| Archivo propuesto | `nombre`, `rutaRelativa`, `rutaRepo`, `sha256`, `bytes`, `contenido`, `estadoCambio` (`nuevo`, `modificado`, `sin_cambios`, `eliminado`). |
| Propuesta | `version`, `propuestaId`, `proyectoId`, `proyectoNombre`, `elementoId`, `tipo`, `name`, `path`, `category`, `description`, `author`, `repo`, `versionElemento`, `license`, `skillspector`, `requiereConfirmarPrecaucion`, `fuenteRepo`, `commitSha`, `commitFecha`, `sha256Total`, `bytesTotales`, `creadaEn`, `esActualizacion`, `hayCambios`, `commitAnterior`, `sha256Anterior`, `archivos`, `archivosEliminados`. |
| Elemento instalado | `id`, `tipo`, `name`, `path`, `category`, `description`, `author`, `repo`, `version`, `license`, `skillspector`, `fuenteRepo`, `commitSha`, `commitFecha`, `sha256Total`, `bytesTotales`, `instaladoEn`, `actualizadoEn`, `archivos` (metadatos sin `contenido` ni `estadoCambio`). |
| Listado | `version`, `proyectoId`, `proyectoNombre`, `ubicacion`, `total`, `conteos`, `elementos`. |
| Detalle | `version`, `proyectoId`, `proyectoNombre`, `ubicacion`, `elemento`, `archivos` (metadatos, `contenido` y `integro`). |

Los tipos exactos están en `biblioteca/instalacion_tipos.rs` y los valida
`skills/instalacionModelo.ts`. Preparar/detalle/listar devuelven esas estructuras;
aprobar devuelve el elemento instalado. Quitar devuelve `{version:1, quitado, id}`
y descartar devuelve `{version:1, descartada}`, con indicadores booleanos.

`listar_instalados`, `detalle_instalado`, `descartar_propuesta` y
`quitar_instalado` completan Mis instalados. Actualizar crea otra propuesta,
descarga fijada y aprobación; nunca sustituye automáticamente lo aprobado.
Solo skills, agentes y comandos son instalables por este camino. Un repositorio
encontrado por GitHub no se convierte en fuente arbitraria instalable.

**Datos y seguridad.** Manifiesto v1 por ID de proyecto, archivos UTF-8, hashes
por archivo y conjunto ligado al commit. Candado de proyecto cubre aprobación,
manifiesto y consumo único de propuesta; escritura atómica y validación de
integridad antes de usar. Corrupción/enlaces no se convierten en lista vacía.
No se ejecuta texto aprobado ni se escribe configuración privada del agente.

**Límites.** 32 archivos por elemento, 256 KiB por archivo/1 MiB conjunto;
100 instalados por proyecto. Propuestas: máximo 16 pendientes, vigencia de
30 minutos; manifiesto 2 MiB/propuesta 3 MiB. Rutas relativas limitadas y sin
destinos reservados; se rechazan binarios. El SHA prueba correspondencia con
lo revisado, no autoría criptográfica ni inocuidad del contenido.

## L4 · Uso de instalados por agentes

**Problema.** Instalar un texto no basta para que llegue a la ejecución correcta.
Se usa el canal común de archivos y contexto, sin configurar hogares de CLIs.

**Recorrido y contrato.** `estado_agentes {proyectoId}` alimenta Uso en agentes
en Mis instalados. `Modulo::archivos/contexto/comprobar` prepara la entrega,
verifica SHA-256 y copia a `.quimera/aportes/biblioteca/`. El implementador
recibe instrucciones/rutas como datos; no se altera modelo, permisos o herramientas.
Se eliminan del frontmatter `tools`, `model`, variantes de allowed/disallowed
tools, permisos, hooks, ajustes, mods, sandbox y configuración MCP. Un agente
del catálogo no se convierte en supervisor o auditor de la misión.

**Datos y límites.** Contenido saneado/redactado, hasta 4 KiB por bloque y
8 KiB de contexto de Biblioteca, además del máximo global de contratos. Los
archivos aportados no equivalen a cargar todos sus cuerpos en el prompt. Se
limpian aportes anteriores para no reutilizar otra entrega; problemas de
integridad producen hallazgos de revisión. Sin instalados no se crea contenido
de Biblioteca en la copia. No se activa nada globalmente en el proveedor.

Antes de la resolución GF-09, 100 elementos de 1 MiB/32 archivos permitían
aproximadamente 100 MiB y 3200 archivos por preparación L3. `Modulo::contexto`,
`archivos` y `comprobar` preparan por separado: repiten lectura, hashes y saneamiento,
también entre tareas concurrentes. Los 8 KiB del contexto no limitaban esos cuerpos.
No era una medida de memoria pico ni de degradación observada.

Ahora `aportes::preparar_entrega_proyecto` limita L3 a **4 MiB y 256 archivos**
por entrega. Suma los metadatos con saturación antes de abrir contenido y vuelve
a comprobar los bytes realmente leídos antes de acumular el contenido saneado.
Al exceder devuelve `BIBLIOTECA_LIMITE`: `estado_agentes` muestra error y el
enganche común produce `revisar`; la persona puede quitar elementos. No borra
instalados ni entrega un subconjunto silencioso. Los límites de instalación L3
siguen vigentes y L5 conserva sus propios límites.

Esto acota el contenido L3 retenido por preparación, no el RSS: hay copias de
texto, manifiestos, una lectura transitoria del elemento y serialización. N tareas
siguen multiplicando el coste; no se añade caché persistente ni estado al arranque.
Queda pendiente medir latencia y memoria con concurrencia real antes de elevar
estos topes o declarar aceptable el rendimiento máximo.

**Compatibilidad.** La prueba usa el ejecutor de producción con aislamiento
inyectado para Claude, Codex y Gravity (`antigravity`), y verifica entrega al
implementador y exclusión del auditor. La UI declara que las sesiones reales
siguen pendientes. Eliminar campos de cabecera no elimina toda instrucción
maliciosa del cuerpo: sigue siendo contenido externo sujeto a revisión y aislamiento.

## L5 · MCPs y plugins con aprobación reforzada

**Problema.** MCP puede ejecutar programas o abrir conexiones; no es equivalente
a instalar instrucciones. Un plugin puede además traer hooks/permisos no admitidos.

**Recorrido y contrato.** `preparar_reforzado` crea propuesta fijada a commit
y hashes; el análisis muestra comandos/argumentos, transportes, URLs/hosts,
registros implícitos de lanzadores y variables declaradas. `aprobar_reforzado`
exige revisar todos los archivos y aceptar riesgo de ejecución/red además de
la precaución aplicable. Se guarda **apagado**, también tras actualizar.
`activar_reforzado` exige `proyectoId`, `id`, `commitSha`, `sha256Total`,
`primeraConfirmacion`, `segundaConfirmacion` y `confirmacionTexto:"ACTIVAR"`.
Se revalidan política, análisis e integridad. Listar/detalle, desactivar, quitar
y descartar propuesta tienen acciones propias del mismo comando Biblioteca.
La lectura de versión, validación y escritura de activación ocurren bajo el mismo
candado que actualizar: una confirmación de V1 no puede activar V2.

**Política.** Se bloquean `DO_NOT_INSTALL`, hooks, ajustes y mods, incluso
anidados por ruta/claves/`contains` de plugin. Se rechazan variables peligrosas,
cabeceras de transporte inválidas, URLs con credenciales y direcciones de
metadatos/comodines. MCP remoto admite HTTPS o HTTP local validado. El análisis
expone lanzadores e intérpretes y posibles descargas; no ejecuta instaladores
para validarlos. Un plugin solo de componentes bloqueados no se activa.

**Entrega y límites.** Manifiesto reforzado v1 separado por proyecto, hasta
40 elementos, 16 servidores por elemento, 64 argumentos por servidor y
64 conexiones de análisis. Se generan configuración MCP y guías de plugin
admitidas bajo `.quimera/aportes/biblioteca/`; el contexto comparte el cupo L4.
Antes de dar la ruta al CLI se comprueban originales instalados **y los bytes
exactos de la configuración preparada**: alterar un host conservando tamaño
no pasa la comprobación. El análisis estático no enumera conexiones que un
programa decida abrir dinámicamente ni garantiza el comportamiento del servicio.

Solo el implementador Claude recibe `--strict-mcp-config --mcp-config <ruta>`
en el aislamiento admitido, conservando las restricciones existentes.
Supervisor/auditor nunca lo reciben. Codex y Gravity no habilitan servidores
MCP: su confinamiento/configuración disponible no ofrece esta misma vía segura
sin modificar hogares privados, y la interfaz declara incompatibilidad. No
se presenta soporte universal de plugins: se entregan guías admitidas y MCP,
sin instalar su runtime global. Falta probar Claude real y los permisos efectivos
en hardware; no se promete que la aprobación otorgue acceso de red al aislador.

## Interfaz, carga diferida y optimización

El registro compartido importa Cerebro y Skills con cargadores dinámicos. Cerebro
abre con seis secciones cerradas; `Seccion.svelte` importa el grupo `vistas`
solo al abrir una. Cargar ese grupo no monta las demás ni consulta sus datos.
Cerrar desmonta la vista: los borradores sin guardar no persisten. Veredicto
se importa desde Fases solo al pedir integrar. No hay análisis, lectura de cuotas,
catálogo remoto, trabajador o temporizador nuevo al arrancar por estas funciones.

Abrir Skills sí es usar Biblioteca: monta el catálogo y puede cargarlo, y lee
las listas de instalados/reforzados del proyecto seleccionado. Las conserva para
no repetirlas al cambiar pestaña; mutar, actualizar o cambiar proyecto vuelve
a consultar lo necesario. No se afirma que esas lecturas esperen a abrir Mis
instalados. Las secciones de Cerebro consultan al abrir y manualmente; calcular,
consultar OSV, responder, instalar o integrar son acciones explícitas. Una
escritura ya autorizada puede terminar tras cerrar; no se simula cancelación IPC.
Las respuestas solo se muestran si su `proyectoId` coincide con el selector;
filas, contadores y acciones dejan de usar la respuesta anterior inmediatamente.
Las mutaciones capturan el proyecto al iniciarse y no recargan otro al terminar.

Controles y mensajes usan español y tokens de [app.css](../../prototipo/src/app.css),
paleta [Grafito y rojo](../noche/paleta-c.md), conservando el diseño de
[APARIENCIA-DESKA](../diseno/APARIENCIA-DESKA.md),
[ESCRITORIO-QUIMERA](../diseno/ESCRITORIO-QUIMERA.md) y
[ACCESIBILIDAD](../diseno/ACCESIBILIDAD.md). Se mantienen foco visible, etiquetas,
controles de 44 px, ajuste de texto/rutas, estados vacío/carga/error y movimiento
reducido mediante utilidades existentes. No se copiaron recursos de deska.dev.
Estas decisiones y pruebas de AST no sustituyen inspección visual/accesible.

Sin activación/instalados se conservan solicitudes y resultados habituales;
los guardias no activan funciones por fallar. Esto no significa coste literal
cero: existen comprobaciones de estado bajo demanda y código añadido al binario.
No se introducen dependencias para estas funciones. El objetivo de no aumentar
ningún tamaño **no está demostrado** y la medición histórica de
[optimizacion.md](optimizacion.md) registra crecimiento acumulado de A/L frente
a `integrado`: 290676 bytes JS/CSS y 73037 bytes gzip. No se midió binario,
memoria, arranque real o fluidez. No se presenta carga diferida como prueba de
que esas cuatro métricas mejoraron.

## Alternativas evaluadas retrospectivamente

| Decisión | Alternativa viable y coste | Motivo de la solución actual |
| --- | --- | --- |
| A4/A5: índice léxico limitado | Compilador o servidor de lenguaje: mejores referencias semánticas, pero dependencias, procesos y configuración por lenguaje. | Se prioriza análisis local acotado y sin ejecución de terceros; se informa ambigüedad como `revisar`. No se promete exactitud semántica. |
| L4: archivos completos aprobados | Solo fragmentos en prompt: menos disco/memoria, pero puede omitir referencias necesarias. Selección manual de activos: más estado, controles y combinaciones que validar. | Se conserva el contenido revisado y se limita la entrega agregada a 4 MiB/256 archivos; exceder pide reducir instalados. No se agrega selección nueva. |
| L4: preparación repetida | Caché o preparación única: reduce lecturas, pero requiere invalidación por manifiesto, bytes, proyecto, proveedor y contexto concurrente. | El límite agregado es una corrección pequeña sin riesgo de reutilizar una aprobación antigua; queda trabajo repetido y medición pendiente. |
| Persistencia local | Base de datos/servicio remoto: transacciones centralizadas, pero migraciones, arranque, dependencia y datos fuera de la PC. | JSON versionado y reemplazo atómico reutilizan el almacén; una guardia OS estable serializa recuperar candados huérfanos sin depender de PID solamente. |
| Cerebro diferido por grupo de vistas | Un fragmento por sección: descarga inicial menor al abrir una, pero más fragmentos y coste total. | La comparación registrada en `optimizacion.md` descartó la fragmentación completa por aumentar ambos totales; no prueba rendimiento en hardware. |

## Detailed Implementation Plan

Esta sección es el mapa de la **implementación existente** para auditarla por
función, no una lista de cambios a ejecutar. Todas las rutas siguientes son
relativas a `prototipo/`. Los tests nombrados pertenecen a los archivos indicados;
pruebas con ejecutor inyectado validan los contratos de producción sin agentes
ni servicios reales. No se crean tests nuevos para este documento.

### A1 · Entrega de memoria entre tareas

- Motor: `fiber-rs/src/cerebro/{mod,almacen,notas,mcp}.rs`; captura en `al_terminar`,
  selección en `contexto`. Llamador compartido: ámbito y fin de tarea de
  `fiber-rs/src/agents.rs`, preparación de `proveedor_real.rs` y contratos.
- Comando/servicio/UI: `src-tauri/src/cerebro/mod.rs` →
  `src/lib/servicios/cerebro.ts` → `src/lib/modulos/cerebro/servicio.ts`,
  `modelo.ts`, `Memoria.svelte`, `Panel.svelte`.
- Pruebas: `fiber-rs/src/cerebro/tests.rs`, especialmente
  `un_agente_lee_lo_que_dejo_otro_y_borrado_llega_al_contexto` y
  `paralelas_no_pierden_notas_y_contexto_respeta_limites`; además corrupción,
  duplicados, separación, enlaces y redacción. UI: `cerebro/modelo.test.ts`.

### A2 · Fallo y siguiente prompt

- Motor: `fiber-rs/src/cerebro/lecciones.rs`; llamadas de implementación,
  pruebas y auditoría en `fiber-rs/src/proveedor_real.rs`. Reutiliza el almacén,
  comando, servicio y `Memoria.svelte` de A1, sin nuevo registro/configuración.
- Pruebas: `fiber-rs/src/cerebro/tests.rs`,
  `proveedor_real_guarda_el_fallo_y_lo_entrega_al_siguiente_prompt`,
  `implementacion_guarda_diagnostico_y_omite_esperas_cancelacion_y_exito`,
  `interrupciones_no_se_convierten_en_lecciones_en_ninguna_etapa`, caducidad,
  concurrencia y conservación de notas manuales; `cerebro/modelo.test.ts`.

### A3 · Espera persistida y respuesta

- Motor: `fiber-rs/src/cerebro/preguntas.rs`; enganches existentes en
  `proveedor_real.rs`, `mission_orchestration.rs`, `autonomia/{intento,mutaciones}.rs`
  y `objetivo_reinicio.rs`. Nativo: `src-tauri/src/cerebro/mod.rs` coordina con
  `src-tauri/src/objetivos/despacho.rs`, sin otro trabajador.
- UI/servicio: `cerebro/Preguntas.svelte`, `preguntas.ts`, `servicio.ts`.
- Pruebas: `fiber-rs/src/cerebro/preguntas/tests.rs`,
  `motor_comando_reinicio_respuesta_y_pregunta_repetida`,
  `despacho_espera_sin_consumir_y_termina_con_la_respuesta_tras_reabrir` y alcance,
  identidad, cancelación, prioridad, Unicode/enlaces; nativo
  `src-tauri/src/cerebro/tests.rs::responder_despierta_el_objetivo_y_conserva_la_respuesta_si_no_arranca`;
  UI `cerebro/preguntas.test.ts`.

### A4 · Índice y contexto relacionado

- Motor: `fiber-rs/src/cerebro/directorio/{mod,lectura,relaciones}.rs`;
  `fiber-rs/src/proceso.rs` aporta entrada por tubería manteniendo el capturador
  anterior. Consume `Modulo::contexto` desde proveedor/contratos existentes.
- Comando compartido de Cerebro, `cerebro/servicio.ts`, `directorio.ts` y
  `Directorio.svelte`; sin exportaciones o paquetes nuevos.
- Pruebas: `fiber-rs/src/cerebro/directorio/tests.rs`,
  `proveedor_real_entrega_solo_el_vecindario_al_implementador`, caché por commit,
  parsers, límites, enlaces y daño; prueba del capturador en `proceso.rs`;
  `cerebro/directorio.test.ts` para árbol y navegación puros.

### A5 · Consumidores y compuerta

- Motor: `fiber-rs/src/cerebro/impacto/{mod,lectura,simbolos}.rs`, reutilizando A4.
  `contratos/motor.rs` decide materializar candidato; `fases_integracion.rs`
  abre ámbito de Cerebro. Se conserva la configuración dentro de A4.
- Comando Cerebro existente → `cerebro/servicio.ts`, `impacto.ts`, `Impacto.svelte`.
- Pruebas: `fiber-rs/src/cerebro/impacto/tests.rs`,
  `borrado_en_uso_comando_motor_y_desactivacion`,
  `integracion_manual_abre_el_ambito_y_no_fusiona_un_borrado_en_uso`, referencias
  sin resolver, candidato exacto, firmas frente a cuerpos y límites;
  `cerebro/impacto.test.ts` para presentación y validación.

### A6 · Análisis y respuesta OSV

- Motor: `fiber-rs/src/cerebro/seguridad/{mod,lectura,paquetes,bloqueos,almacen}.rs`;
  nativo `src-tauri/src/cerebro/seguridad.rs`; no hay segundo canal HTTP en UI.
- Comando/servicio/UI: despacho Cerebro → `cerebro/servicio.ts`, `seguridad.ts`,
  `Seguridad.svelte`; compuerta por `Modulo::comprobar` e integración existentes.
- Pruebas: `fiber-rs/src/cerebro/seguridad/tests.rs`,
  `secretos_solo_agregados_y_sin_valor_en_informe`,
  `cambios_solo_en_bloqueos_llegan_al_panel_y_a_la_compuerta`, manifiestos,
  aliases, bloqueos reales del repo, caducidad y OSV inyectado vulnerable;
  tests del adaptador `src-tauri/src/cerebro/seguridad.rs` y
  `cerebro/seguridad.test.ts`. La suite no certifica OSV en producción.

### A7 · Informe, huella e integración

- Motor: `fiber-rs/src/cerebro/veredicto/mod.rs`, `contratos/motor.rs`,
  `fases_integracion.rs`; nativo Cerebro y cerrojo de Objetivos.
- UI: `cerebro/Veredicto.svelte`, `veredicto.ts`, `servicio.ts`, invocados
  dinámicamente desde `src/lib/modulos/persistente/FasesResumen.svelte`.
- Pruebas: `fiber-rs/src/cerebro/veredicto/tests.rs` cubre niveles, confirmación,
  candidato/destino/configuración/revisión cambiados y `.quimera/`; incluye
  `biblioteca_se_comprueba_en_pantalla_y_al_integrar_con_el_proyecto_correcto`.
  Nativo `src-tauri/src/cerebro/tests.rs`; UI `cerebro/veredicto.test.ts`.

### A8 · Reserva antes de cada CLI

- Motor: `fiber-rs/src/cerebro/cupos/{mod,almacen,motor,senales,gasto}.rs`;
  `agents.rs`, `proveedor_real/invocacion.rs` y `autonomia/intento.rs` conectan
  precomprobación, recibos y conciliación. Nativo `src-tauri/src/cerebro/cupos.rs`
  reutiliza la lectura de Cuotas.
- UI/servicio: `cerebro/{Cupos,Gasto}.svelte`, `cupos.ts`, `gasto.ts`, `servicio.ts`.
- Pruebas: `cupos/{tests,flujo_tests,gasto_tests}.rs` verifica apagado, carreras,
  cuenta/perfil, señales, fecha desconocida, escalera, conciliación y centavos;
  incluye `tope_atomico_no_lanza_de_mas_y_reinicia_solo_al_avanzar_dia` y
  `no_gasta_con_proveedor_incompatible_y_pausa_mision_completa`. Nativo
  `src-tauri/src/cerebro/tests.rs`; UI `cerebro/{cupos,gasto}.test.ts`.

### L1 · Adaptar fuente, buscar y mostrar contenido

- Motor: `fiber-rs/src/biblioteca/{mod,esquema,consulta,cache}.rs`;
  nativo `src-tauri/src/biblioteca/{mod,red}.rs`. El explorador GitHub de Skills
  conserva apertura nativa mediante `src-tauri/src/skills.rs`.
- UI/servicios/modelos: `skills/Skills.svelte`, `CatalogoBiblioteca.svelte`,
  `DetalleElemento.svelte`, `ExploradorGithub.svelte`, `catalogoModelo.ts`,
  `catalogoServicio.ts`, `modelo.ts`, `servicio.ts`.
- Pruebas: `biblioteca/tests.rs` (parser/rutas/búsqueda/caché),
  `formato_tester_tests.rs::plantillas_sin_ruta_no_bloquean_las_ocho_categorias`
  y plugin estructurado; tests nativos de red en `biblioteca/red.rs`;
  `skills/{catalogo,skills}.test.ts`. Datos remotos se aíslan en fixtures/dobles,
  no se convierten en contenido de demostración del producto.

### L2 · Listas con procedencia y fecha

- Motor: `biblioteca/{esquema_rankings,rankings,empresas,cache}.rs`;
  nativo `src-tauri/src/biblioteca/rankings.rs` con política de `red.rs`.
- UI: `skills/{RankingsBiblioteca,EmpresasBiblioteca,DetalleEmpresa,FilaRanking,TarjetaEmpresa,BannerFuenteRankings}.svelte`;
  `rankingsModelo.ts`, `rankingsServicio.ts`, `rankingsUi.ts`.
- Pruebas: `biblioteca/rankings_tests.rs` valida cuatro listas, empresas y
  respaldo sin cifras inventadas; `formato_tester_tests.rs` cubre tendencias
  sin path y origen mixto; `skills/rankings.test.ts` cubre IPC, métricas y
  formato UTC, incluido el sufijo duplicado reportado por QA.

### L3 · Propuesta y escritura aprobada

- Motor: `biblioteca/{instalacion,instalacion_tipos,instalacion_disco}.rs`;
  descarga nativa en `src-tauri/src/biblioteca/instalacion.rs`.
- UI: `skills/{InstaladosBiblioteca,DetalleInstalado,AccionInstalacionDetalle,ModalAprobacionInstalacion}.svelte`,
  `instalacionModelo.ts`, `instalacionServicio.ts` y coordinación en `Skills.svelte`.
- Pruebas: `biblioteca/instalacion_tests.rs` recorre aprobar/actualizar/quitar,
  revisión completa, CAUTION, DO_NOT_INSTALL, rutas y límites;
  `persistencia_tests.rs` cubre consumo único, concurrencia, candado ajeno y
  manifiesto dañado; nativo `biblioteca/instalacion.rs` con servidor local de
  prueba; UI `skills/instalacion.test.ts`.

### L4 · Preparación aislada para los tres proveedores

- Motor: `biblioteca/{mod,aportes}.rs`, `contratos/motor.rs`, `agents.rs` y
  `proveedor_real.rs`; no se modifican hogares de CLIs. El comando
  `estado_agentes` usa el despacho Biblioteca ya registrado.
- UI: `skills/UsoAgentesBiblioteca.svelte`, `usoAgentesModelo.ts`, servicio
  de instalación y su composición en Mis instalados.
- Pruebas: `biblioteca/aportes_tests.rs`, especialmente
  `ejecutor_simulado_claude_codex_y_gravity_usan_instalados_sin_tocar_auditor`,
  saneamiento, UTF-8, integridad y rechazo de aprobaciones por MCP;
  `skills/usoAgentes.test.ts`. Pendiente repetir con CLIs/sesiones reales.

### L5 · Aprobar ejecución y verificar configuración entregada

- Motor: `biblioteca/reforzado.rs`, `reforzado_tipos.rs`, `reforzado_propuesta.rs`,
  `reforzado_analisis.rs`, `reforzado_mcp.rs`, `reforzado_politica.rs`,
  `reforzado_entrega.rs`; nativo `src-tauri/src/biblioteca/reforzado.rs`.
  `proveedor_real.rs` agrega el archivo MCP únicamente al implementador Claude.
- UI: `skills/{ReforzadosBiblioteca,DetalleReforzado,AccionReforzadaDetalle,ResumenAnalisisReforzado,ModalAprobacionReforzada,ModalActivarReforzado}.svelte`,
  `reforzadoModelo.ts`, `reforzadoServicio.ts`, coordinación en `Skills.svelte`.
- Pruebas: `biblioteca/reforzado_tests.rs` cubre análisis, políticas, apagado,
  confirmaciones, actualización e integración por proveedor;
  `reforzado_copia_tests.rs::rechaza_configuracion_mcp_alterada_en_la_copia`
  prueba alteración de host del mismo tamaño; tests nativos del adaptador y
  `skills/reforzado.test.ts`. No demuestra ejecución real del servidor MCP.

### Enganches, registros y comprobaciones transversales

Los enganches compartidos ya existentes y sus razones están registrados en
[cerebro.md](cerebro.md): ámbito por hilo A1/L4, entrada por tubería A4,
espera/recuperación/despacho A3, candidato condicional A5, aprobación A7,
invocación común A8 y argumento MCP L5. No se requiere modificar ninguno para
este documento. No se cambian `Cargo.toml`, locks, capacidades ni ejemplos JSON.

`fiber-rs/src/contratos/tests.rs` y `contratos/ejemplos/` son la evidencia de
formatos, niveles, límites, rutas, fallos y exclusión reservada; los tests del
proveedor conservan el recorrido vacío. `src/lib/modulos/registro.ts` es el
registro diferido existente. `cerebro/carga.test.ts` comprueba el AST y montaje
condicionado de las seis secciones; los tests de módulos no certifican foco ni
lector de pantalla real. `bun run check` incluye `scripts/lineas.ts`: máximo
950 líneas por archivo de código, sin alterar archivos para pasar el control.

## Verificación original de esta documentación y pendientes

Se contrastaron documentos de equipo con motores, despachos, servicios, vistas,
llamadores y pruebas indicados arriba. Árbol limpio al iniciar, sin documento
parcial previo. Se ejecutó desde `prototipo/`, con dependencias locales existentes:

| Comprobación de esta ronda | Resultado |
| --- | --- |
| `bun test src` | 651 correctas, 0 fallos, 138 archivos. |
| `bun run check` | 0 errores/avisos; 795 archivos; máximo 902 líneas, dentro de 950. |
| Documento | Las 13 funciones tienen diseño y mapa de implementación; enlaces locales existentes y sin espacios finales. |
| Rust | No modificado; no se repitió Cargo en esta ronda documental. |

La evidencia Rust **histórica más reciente**, no ejecutada en esta ronda, está
en [errores-tester.md](errores-tester.md): Fiber 393 correctas, 13 fallos por
listeners/`sandbox-exec` denegados y dos ignoradas previas; Tauri 113 correctas
y siete fallos de listeners. Las integraciones Fiber ejecutadas aparte tuvieron
71 correctas. No se convierten esas suites completas en verdes por citar sus
subconjuntos; hay que repetirlas en un entorno con los permisos necesarios.

Decisiones nocturnas y dudas conservadas para auditoría:

- La solicitud final «No cambies código» limita esta entrega a describir lo
  recibido; no se intenta completar A8 ni sustituir servicios para despejar QA-04.
- Falta identificar la causa de QA-04 y repetir el recorrido nativo con proyecto
  disponible, catálogo completo y aprobaciones. Las correcciones locales de QA
  no son un recorrido interactivo posterior exitoso.
- Falta verificar las sesiones reales de Claude/Codex/Gravity para L4, Claude
  MCP para L5, cuotas y OSV reales. L5 no sirve como activación MCP en Codex/Gravity.
- A4/A5 son aproximados; A6 es detección parcial. A7 permite aceptar `rompe`
  expresamente. A8 no garantiza un tope estricto de cobro. Son límites del diseño
  construido, no tareas que este documento afirme resueltas.
- Falta comprobar renderizado, ventana angosta, temas, teclado, lector de pantalla
  y movimiento reducido en Tauri/WebKit, Windows y Android físicos. No se
  certifican arranque, memoria, tamaño nativo o fluidez; el costo acumulado de
  Biblioteca requiere revisión si se exige no aumentar tamaño total.

No se instalaron ni descargaron dependencias, ni se usaron Node, Playwright,
Chromium o Electron. No se accedió a credenciales ni servicios reales, no se
ejecutaron migraciones ni se modificó `CARGO_TARGET_DIR`. No hubo operaciones
Git de escritura. El documento no cambia comportamiento ni recursos de arranque.
