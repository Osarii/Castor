# UI3: funciones de escritorio

Referencia funcional: [deska.dev](https://deska.dev/). La implementación usa los estados, servicios y componentes propios de Quimera.

## Implementado

- **Actividad:** panel accesible desde «Añadir panel», la paleta (`⌘K`) y `⌘⇧A`. Agrupa las tareas que esperan decisión y las que trabajan, a partir de `tareasVisibles()` y el estado real de objetivos. Cada fila abre la fase pendiente o el chat de la tarea. «Actualizar» consulta el servicio de objetivos existente; los errores se muestran.
- **Consumo:** acceso directo desde el lanzador y la paleta al `PanelConsumo` existente. Lee las evidencias locales mediante `listar_consumo`; la consulta experimental de límites de Codex sigue siendo explícita. No se inventan cuotas de otros proveedores.
- **Paleta ampliada:** comandos para Actividad, Consumo, Notas y organizar ventanas. Conserva la búsqueda y navegación anteriores.
- **Distribución de ventanas:** guarda posición y tamaño al terminar un arrastre o cambio de tamaño, y al mover con teclado. Al abrir, limita el rectángulo al área disponible. «Organizar ventanas» borra la distribución guardada y recupera la inicial. No restaura paneles cerrados ni minimizados.
- **Notas rápidas:** un borrador de texto en `localStorage`, accesible desde el lanzador, la paleta y `⌘⇧N`. Se guarda al escribir, indica fallo de almacenamiento y aclara que solo está en este dispositivo. No hay red ni sincronización.

Los paneles adicionales se importan al abrirlos, para no sumar trabajo de carga al inicio. Las etiquetas de estado cuentan **tareas**, no agentes individuales.

## Requieren backend nuevo

- Bandeja unificada de solicitudes de permisos o preguntas de cada CLI, con respuesta directa y estado de lectura. Quimera conoce fases de objetivos que requieren decisión, pero no dispone de un contrato uniforme para todas las preguntas de agentes externos.
- Resumen en vivo de cada agente y cuenta, con porcentaje de cuota restante. Las tareas tienen estado y agentes asignados; las métricas locales de consumo son evidencia histórica. Codex expone una consulta experimental; Claude y Antigravity no ofrecen hoy un dato equivalente en el backend.
- Notas sincronizadas entre dispositivos, historial de versiones y enlaces para compartir. Las notas de UI3 son locales.
- Galería de artefactos versionados y automatizaciones programadas. Requieren almacenamiento, permisos y ejecución persistente fuera de la UI.

## Dudas para una etapa posterior

- Si se necesita sincronizar notas, definir primero alcance por usuario o por proyecto y política de conflictos.
- Si la bandeja debe incluir avisos FDE de Supabase además de fases locales, definir cómo se deduplican y qué acciones corresponden a cada origen.
