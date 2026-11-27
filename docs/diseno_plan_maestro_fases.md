# Diseño: plan maestro por fases con dependencias y reanudación

* **Fecha:** 2026-11-25
* **Estado:** decisiones aceptadas; sin código todavía.
* **Origen:** `docs/concepts_brief_mejoras_castor.md` (top 5) y `docs/objetivos-contrato.md`.

## Punto de partida

Hoy `crear_objetivo_por_fases` crea un objetivo pausado con una tarea por fase guardada por `planificar_fases`. La cadena es lineal: la fase N+1 queda bloqueada hasta que la fase N esté verificada e integrada (`confirmar_integracion`). No hay grafo de dependencias ni estado de fase parcial. Los objetivos de una sola tarea conservan su flujo.

## Decisiones

### 1. Tamaño de fase
Una fase debe poder verificarse sola: alcance de escritura acotado, pocos archivos y criterios de aceptación propios. Si `planificar_fases` produce una fase mayor que el tope, debe dividirla. El tope inicial de archivos por fase es un parámetro configurable; se ajusta con corridas reales, no se fija por teoría.

### 2. Dependencias
**Ya existe en el motor:** `depende_de: Vec<String>` en cada tarea (`fiber-rs/src/objetivos.rs`), con validación de ciclos y de ids inexistentes, y una tarea solo avanza cuando todas sus dependencias están `Verificada`. Falta que `planificar_fases` y `crear_objetivo_por_fases` lo aprovechen: hoy solo generan la cadena lineal (y el chat de seis fases, `fiber-rs/src/chat.rs`, también).
* Que el planificador pueda emitir `depende_de` no lineal cuando las fases sean independientes (alcances de escritura disjuntos).
* Reutilizar un solo planificador para el chat y para `planificar_fases`, sin duplicarlo.
* Una fase queda bloqueada solo hasta que **sus** dependencias estén verificadas e integradas.
* Fases sin dependencia mutua pueden avanzar; las que comparten archivos de escritura no deben correr a la vez (se valida al planificar).
* Una fase bloqueada por un fallo bloquea a sus descendientes, no a las ramas independientes.

### 3. Fase parcial y reanudación
Nuevo estado `parcial` en la fase, con checkpoint: archivos tocados, diff persistido y evidencia disponible. Al reanudar:
* Las fases `VERIFIED` no se repiten salvo petición explícita.
* Una fase `parcial` se reanuda desde su checkpoint; solo se repite lo pendiente.
* El checkpoint refleja evidencia y estado reales de Fiber, no el texto del agente.
* Si el repositorio cambió entre fases (HEAD distinto), se marca el plan como obsoleto y se pide replanificar, como ya hace `crear_objetivo_por_fases`.

### 3 bis. Ideas adoptadas del ejecutor del navegador
Origen: `navegador/orquestar_fases.py` y `navegador/fases_motor.json` (José Armando López, en el merge bc30614; presentes en los tags `respaldo-20261124/*`). Es un script de Python para el motor Lodge, no se copia; se adaptan siete ideas al motor de Quimera (Fiber), que ya aporta `VERIFIED` y auditoría.

1. **Prueba de aceptación con nombre por fase.** Cada fase declara el nombre de su prueba (`test` en el plan). Fiber comprueba que existe en la lista de pruebas y que se ejecutó y pasó; una prueba ausente o ignorada no cuenta como verificada. Se añade al contrato de la fase como campo opcional (`prueba_aceptacion`), retrocompatible.
2. **Huella de directorios prohibidos.** Antes y después de cada fase, hash de los directorios fuera del alcance de escritura (p. ej. planes, la interfaz de otro equipo). Si cambian, la fase falla y se detiene. Complementa la auditoría de alcance actual; es barato y no depende del agente.
3. **Fase que no cambia nada = fallo.** Si el alcance esperado de la fase queda con la misma huella, no se marca verificada.
4. **HEAD y rama inmutables durante la fase.** Si el agente cambia de rama o hace commit, la fase se detiene. Es la misma condición que marca el plan como obsoleto.
5. **Recuperación sin modelo** (`recuperar_ultima`). Revalida la última entrega de una fase `parcial` ejecutando solo las compuertas, sin llamar al agente. Si pasan, la fase queda verificada y se continúa; si no, sigue `parcial`. Es la primera pieza de reanudación y la más barata.
6. **Plan y rama fijados en el estado.** El estado guarda rama y lista de ids de fase. Si cualquiera cambia, se rechaza continuar y se pide revisar. Se une a la regla de HEAD distinto del punto 3.
7. **Candado de ejecución y límite por corrida.** Un candado por objetivo evita corridas dobles (ya existe el cerrojo del almacén; se revisa que cubra el caso de un candado huérfano tras caída) y un máximo de fases por corrida (`max_fases`) permite avanzar por tandas y revisar entre ellas.

Descartado del script: rutas y comandos fijos de Cargo y Windows (en Quimera los fija el `test_command` y el proyecto), el límite de 950 líneas por archivo (es política de Lodge, aquí sería opcional por proyecto) y el ajuste de entorno de Codex (ya lo cubre el aislamiento de cuentas).

### 3 ter. Foto del resultado de cada fase (ya existe, se reutiliza)
Commit 3dedf7c (2026-11-22). Cada resultado persistente guarda `file_diffs` (ruta, líneas añadidas y quitadas, parche de hasta 32 KiB por archivo) y las referencias opcionales `before_capture_id` y `after_capture_id` a capturas del almacén de Diseño. El comando `fase_evidencia` las lee y valida; la pestaña Fases las muestra «antes / después» junto al parche por archivo y permite adjuntar una captura existente. Sin interfaz visible, la fase conserva solo el diff.

Lo que el plan maestro hereda sin cambios: el checkpoint de una fase `parcial` incluye ese mismo diff y esas referencias, así que `recuperar_ultima` y la reanudación muestran la foto de la fase.

**Falta (ya anotado en `docs/rediseno-ui.md`):** la captura automática. Hoy la foto se adjunta a mano, porque Fiber no tiene una sesión visible de Lodge al inicio y al cierre de cada tarea. Para el plan maestro:
* Capturar «antes» al empezar la fase y «después» al verificarla, solo en proyectos con interfaz visible y con una URL de vista previa configurada. Si no hay sesión, se omite sin fallar la fase.
* La captura es evidencia de apoyo: no sustituye a `VERIFIED` ni a la auditoría.
* La toma pertenece al lado de Diseño (del compañero): Fiber solo pide la captura y guarda su id. Decisión: **automática**. El traspaso está en `docs/traspaso_captura_automatica_fases.md`.

### 4. Presupuesto (después del plan maestro)
Por corrida se muestra el consumo medido cuando el proveedor lo informe y se marca como estimado lo que no. El freno por umbral es configurable. No se construye hasta cerrar los puntos anteriores.

## Orden de construcción

1. Planificador con dependencias no lineales y estado `parcial` (el campo `depende_de` ya existe). Junto con esto, las compuertas baratas del punto 3 bis (prueba de aceptación, huella de directorios, HEAD inmutable).
2. Checkpoints y reanudación (`recuperar_ultima`, `max_fases` por corrida).
3. Contexto compacto por fase (requisitos, decisiones y evidencia previa, con enlace a fuente y versión).
4. Entrevista guiada opcional (solo flujo cliente).
5. Presupuesto medido/estimado.

## Medición

Antes de afirmar ahorros, registrar por corrida y de forma local: tokens (medidos o estimados), proveedor, fases, reintentos, estado final, fallos de pruebas/auditoría y uso de plantilla. Sin telemetría automática ni texto fuente en las métricas.

## Fuera de alcance

Ramas por fase (se evalúan después de medir el costo de los checkpoints simples), biblioteca entre clientes, embeddings, reintento automático con otro proveedor.

## Preguntas que quedan

* Valor inicial del tope de archivos por fase.
* Cómo se representa en la UI un grafo no lineal (coordinar con el compañero; la pestaña Diseño es suya).
* Qué hacer si el proyecto cambia entre fases independientes ejecutadas en paralelo.
