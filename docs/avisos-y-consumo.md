# Avisos y consumo

## Avisos del sistema

En la app de escritorio, con sesión iniciada, cada listado correcto de objetivos (el sondeo de cinco segundos que la app ya hacía) se compara con la foto anterior. No hay una consulta aparte. Se usa el plugin oficial `tauri-plugin-notification`.

| Hecho | Aviso |
| --- | --- |
| Fase verificada | terminó verificada |
| Fase verificada en una rama sin integrar | espera integración (integrarla después no vuelve a avisar) |
| Fase fallida, parcial o bloqueada | falló o quedó bloqueada |
| Fase esperando aprobación, o revisión manual con sus dependencias verificadas | necesita aprobación o atención |
| Objetivo verificado | un solo aviso del objetivo, en lugar del de su última fase |
| Objetivo bloqueado o esperando operador sin cambio de fase | aviso del objetivo |

La primera foto se guarda en silencio. Lo ocurrido con la app cerrada puede avisarse una vez al abrir. Un intento nuevo de una fase (otra misión) puede volver a avisar. Los objetivos cancelados no avisan. Más de tres novedades en una pasada se agrupan en un aviso. Los objetivos vencidos o pausados no avisan por sí mismos.

Los avisos solo contienen frases genéricas: ni títulos, criterios, motivos, proyectos, rutas ni identificadores. La foto se guarda en `localStorage` (sin textos; solo estados e identificadores) y se limita a 300 objetivos y 100 fases por objetivo. En Ajustes se pueden desactivar (activados por defecto); mientras están apagados la foto sigue actualizándose. El permiso se administra en el sistema operativo.

Limitaciones: solo avisa con la app abierta; con la ventana minimizada u oculta, el sistema puede ralentizar los temporizadores y retrasar el aviso. Pulsar el aviso no abre la fase. Estos avisos son independientes de los de Supabase y del permiso de la bandeja de trabajo.

## Consumo medido

El panel de Ajustes lee los recibos de las evidencias existentes en `objetivos-resultados/` y `evidence/`. Relaciona corridas con objetivos mediante `historial_misiones` y `uso_intentos`. Las corridas directas aparecen aparte. Un intento sin evidencia figura como “sin dato”, salvo si sigue en curso. Los archivos corruptos se cuentan como ilegibles y no detienen el listado. Se muestran las 50 corridas más recientes, aunque los totales consideran todas las filas.

Solo se cuenta el evento estructurado del proveedor: `turn.completed.usage` de Codex, el objeto `result` de Claude (`usage`) y `result.usage` de Antigravity. El uso se guarda en cada recibo de la evidencia (`receipts[].uso`); la evidencia anterior a este cambio carga igual y figura como "sin dato". En Codex se suman los turnos iniciados de una invocación y se ignoran resultados repetidos sin un nuevo `turn.started`; su entrada sin caché es `input_tokens - cached_input_tokens - cache_write_input_tokens`, con saturación en cero. Claude y Antigravity informan entrada sin caché. En Antigravity, `output_tokens` ya incluye pensamiento. La ausencia de una cifra queda sin dato. Un resultado de error con todo a cero también; si el error trae consumo distinto de cero, se cuenta. `agy` no informa escritura de caché, así que esa columna queda sin dato y su costo estimado se marca parcial.

No se mide el chat, el agente de diseño ni la planificación de fases que no genera estos recibos. Las invocaciones canceladas o con timeout no producen recibo; tampoco queda ninguno si falla la lectura final del diff de una misión. No se inventan tokens para ellas. Los totales indican cuántas invocaciones carecen de cada campo.

El costo se estima solo con precios por millón de tokens que el usuario guarde en este dispositivo y en la moneda que elija. Si falta un precio o una medición, el costo mostrado es parcial. Las suscripciones no se cobran con esta fórmula.

## Límites de suscripción

El botón de límites de Codex usa el método `account/rateLimits/read` de `codex app-server` (documentado en el repositorio openai/codex; el CLI lo marca como experimental). Solo se ejecuta al pulsar el botón, con la cuenta de Codex elegida, y el CLI consulta a OpenAI con su propia sesión. Solo devuelve tipo de plan, porcentaje usado, duración y reinicio de las dos ventanas. No almacena identificadores de cuenta ni lee `auth.json`. Claude y Antigravity no exponen un límite local documentado mediante su CLI.

Las ideas de avisos y panel de consumo se inspiran en t3code (MIT); no se copió código.
