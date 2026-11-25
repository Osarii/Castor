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

### 4. Presupuesto (después del plan maestro)
Por corrida se muestra el consumo medido cuando el proveedor lo informe y se marca como estimado lo que no. El freno por umbral es configurable. No se construye hasta cerrar los puntos anteriores.

## Orden de construcción

1. Planificador con dependencias no lineales y estado `parcial` (el campo `depende_de` ya existe).
2. Checkpoints y reanudación.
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
