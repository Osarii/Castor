# Nuevas funciones para Quimera

* **Author:** ORCHESTOR Integration
* **Date:** 2026-11-24

## Overview

Quimera debe atender dos públicos: consultores FDE que convierten conversaciones con clientes en cambios verificados, y programadores que trabajan en sus propios proyectos. Ambos necesitan planificar y ejecutar cambios con evidencia; las entrevistas, los NDA y los informes al cliente pertenecen al trabajo FDE, no son requisitos para todo proyecto.

Con las fases de supervisor, implementer y auditor y sus compuertas ya implementadas, Quimera puede abordar proyectos mayores mediante fases encadenadas. La exploración debe priorizar un plan maestro descompuesto en fases con dependencias, estado y reanudación, junto con contexto compacto por fase para limitar tokens. El producto debe compartir el núcleo de planificación y ejecución y ofrecer los pasos FDE cuando el tipo de trabajo los necesite.

## Analysis

### Hallazgos de las lentes Goldfish

Las siete lentes coinciden en que la lista mezcla capacidades de distinto riesgo y tamaño. Hay funciones que completan el flujo FDE (entrevista, alcance, decisiones, informe y entrega), controles de ejecución (ensayo, presupuesto, reintentos) y productos de datos (búsqueda vectorial y biblioteca entre clientes). Lanzarlas todas juntas haría difícil saber qué reduce errores o tokens y aumentaría el costo de mantenimiento.

El sistema ya incluye fases encadenadas que no avanzan sin verificación de Fiber, objetivos persistentes pausables, diagnósticos de proveedores que no exponen datos de cuenta, plantillas locales con selección en el flujo de lanzamiento, auditoría de alcance de archivos y evidencia/diffs persistidos. Conviene extender esos puntos existentes. El diff de actividad ya sirve para inspección, pero no equivale a un ensayo seguro: el brief no debe suponer que existe una vista previa transaccional completa con aprobación previa a cualquier escritura.

### Orden por impacto frente a esfuerzo

Escala cualitativa: impacto Bajo / Medio / Alto; esfuerzo Bajo / Medio / Alto. Los impactos en tokens y errores son hipótesis a medir, no resultados probados. Con público doble, el orden favorece capacidades compartidas y el trabajo con proyectos grandes; las funciones de entrega FDE quedan disponibles como opciones del modo cliente.

| Orden | Propuesta | Tokens | Errores | Valor compartido/FDE | Esfuerzo | Evaluación |
|---:|---|---|---|---|---|---|
| 1 | Plan maestro que divide un proyecto grande en fases verificables | Medio/Alto | Alto | Alto/Alto | Alto | Permite ordenar trabajo amplio y revisar el alcance antes de ejecutarlo; iniciar con dependencias explícitas y descomposición revisable. |
| 2 | Estado por fase, checkpoints y reanudación tras pausa o fallo | Bajo | Alto | Alto/Alto | Hace recuperables las corridas largas y evita repetir trabajo; cada checkpoint debe reflejar evidencia y estado real, no solo texto del agente. |
| 3 | Contexto compacto por fase ligado a requisitos y decisiones | Alto | Medio/Alto | Alto/Alto | Evita reenviar todo el historial y conserva las restricciones necesarias; medir tokens y requisitos perdidos antes de asegurar ahorro. |
| 4 | Dependencias entre fases y compuertas con evidencia | Bajo/Medio | Alto | Alto/Alto | Bloquea fases que aún dependen de resultados no verificados y permite avanzar fases independientes cuando sea seguro. |
| 5 | Entrevista guiada y criterios de aceptación para proyectos de cliente | Medio | Alto | Medio/Alto | Ayuda a descubrir requisitos implícitos; debe ser opcional y permitir respuestas desconocidas o correcciones. |
| 6 | Presupuesto de tokens/costo con advertencia y freno configurable por corrida | Alto | Medio | Alto/Alto | Hace visible y limita gasto; distinguir uso medido de estimaciones del proveedor. |
| 7 | Registro de decisiones ligado a requisitos, fases y evidencia VERIFIED | Bajo | Medio/Alto | Alto/Alto | Da trazabilidad y mantiene decisiones disponibles entre fases; guardar solo el dato necesario. |
| 8 | Modo ensayo: plan y diff revisables antes de continuar con la ejecución | Bajo/Medio | Alto | Alto/Alto | Da control antes de cambios de riesgo; requiere definir aislamiento y aprobación real antes de integrar. |
| 9 | Informe no técnico y paquete de entrega desde evidencia verificada | Bajo | Medio | Bajo/Alto | Cierra el trabajo FDE, pero no debe ser una obligación del programador individual ni afirmar más de lo verificado. |
| 10 | Política de retención configurable para objetivos, actividad y resultados | Bajo | Medio | Medio/Alto | Reduce exposición; definir defaults, exclusiones de evidencia y borrado comprobable. |
| 11 | Estimador de alcance/costo y mapa de riesgos del cliente | Bajo | Medio | Bajo/Alto | Útil para propuestas FDE; mostrar rango y supuestos, no cotización garantizada. |
| 12 | Reintento con otro proveedor tras fallo | Medio | Medio | Medio/Medio | Solo para fallos transitorios clasificados, con límites y evidencia separada; proveedores no son intercambiables. |
| 13 | Panel de salud de proveedores | Bajo | Bajo/Medio | Medio/Medio | Reutilizar diagnósticos existentes sin confundir disponibilidad con calidad o cuota. |
| 14 | Medición de ahorro de tokens atribuible a plantillas | Medio/Alto | Bajo/Medio | Medio/Medio | Medir en proyectos comparables; no atribuir causalidad a una sola corrida. |
| 15 | Catálogo remoto de plantillas con búsqueda por vectores | Medio | Medio | Medio/Medio | La selección local ya existe; empezar con ordenamiento por metadatos si el catálogo crece. |
| 16 | Plantillas que aprenden de proyectos | Incierto | Incierto | Medio/Medio | Proponer cambios revisables con ejemplos autorizados; no aprender automáticamente de repositorios privados. |
| 17 | Biblioteca de casos entre clientes con embeddings locales y anonimización | Incierto | Incierto | Bajo/Medio | La anonimización puede fallar y embeddings conservan información derivada; fuera del primer alcance. |

### Contradicciones, objeciones y riesgos

* **Más contexto frente a menos tokens:** la entrevista exhaustiva puede aumentar el prompt; la entrevista breve puede omitir requisitos y provocar reparaciones caras. Mantener un registro compacto de requisitos y criterios de aceptación, pedir seguimiento solo ante ambigüedad, y reutilizar el resumen aprobado entre fases. Medir tokens y cambios reabiertos.
* **Más autonomía frente a más control del consultor:** reintentos, aprendizaje y ejecución directa reducen intervención solo cuando aciertan; cuando fallan pueden gastar más cuota o escribir cambios no deseados. El modo ensayo y los límites de presupuesto hacen explícita la aprobación y el costo. La revisión previa requiere aislamiento y un punto de aprobación real antes de integrar cambios.
* **Reutilización entre clientes frente a confidencialidad:** una base común puede ahorrar trabajo, pero anonimizar no garantiza que el contenido deje de ser identificable. Mantener datos por cliente separados por defecto. No subir prompts, código, diffs, transcripciones, decisiones ni embeddings a Supabase u otra cuenta compartida sin consentimiento específico y una política de minimización, retención y borrado.
* **Informe convincente frente a afirmaciones verificables:** un informe construido a partir del texto del agente puede exagerar el resultado. Generarlo desde las decisiones y evidencia de Fiber; diferenciar lo verificado, lo pendiente y lo que requiere aceptación del cliente.
* **Cómputo local frente a costo y rendimiento:** no hay APIs de pago y solo se cuenta con la Mac, sin la estación GPU. No basar el éxito en un modelo local nuevo ni en embeddings locales antes de medir RAM, latencia y calidad en esa máquina. Favorecer clasificación, deduplicación y plantillas deterministas cuando basten.

El primer instrumento de medición debe ser local y por corrida: tokens o estimación disponible, proveedor, fases, reintentos, cambios, estado final, fallos de pruebas/auditoría y uso de plantilla. No enviar telemetría automáticamente. La salida cruda de agentes y los diffs pueden contener datos sensibles; hoy existe actividad persistida, y la política de retención de esa actividad está identificada como pendiente. Una métrica agregada no debe guardar el texto fuente.

### Resolución inventiva e ideal final

La tensión nueva es ofrecer una ruta sencilla para una tarea individual y suficiente estructura para un proyecto grande sin crear dos productos. Compartir el núcleo de objetivos, fases, dependencias, evidencia, checkpoints y reanudación. Sobre ese núcleo, activar los pasos de cliente —entrevista, alcance, NDA y entrega— solo cuando aplique; el NDA y su gestión son decisiones del equipo/cliente, no una automatización implícita de Quimera. Los modos deben cambiar la guía y los pasos visibles, no duplicar el motor ni los datos.

Para controlar contexto, preparar un resumen compacto por fase con requisitos pertinentes, decisiones, dependencias y evidencia previa. Conservar un enlace a la fuente y versión para permitir auditoría y actualización. Los checkpoints deben permitir reanudar sin repetir fases verificadas, y señalar con claridad los cambios incompletos. Las ramas por fase son una posible forma de aislamiento, no requisito asumido: validar su costo y el manejo de dependencias antes de priorizarlas sobre checkpoints más simples.

**Resultado ideal:** un programador inicia un proyecto propio sin entrevista comercial ni informe para cliente; un consultor puede activar captura de requisitos y entrega documentada. Ambos pueden descomponer trabajo amplio en fases dependientes, ver su estado, ahorrar contexto y reanudar tras fallos, con cada compuerta respaldada por evidencia. Medir tokens, fallos y trabajo repetido antes de prometer mejoras.

## Goals vs. Non-Goals

* **In-Scope Goals:** atender tanto a consultores FDE como a programadores con proyectos propios; priorizar descomposición de proyectos grandes en fases encadenadas; definir dependencias, estado por fase, checkpoints y reanudación; mantener contexto compacto ligado a requisitos, decisiones y evidencia; reutilizar compuertas y mecanismos de verificación existentes; permitir que entrevista, NDA e informe al cliente sean pasos opcionales según el trabajo; medir tokens, errores y trabajo repetido; conservar datos de cliente localmente y con límites explícitos.
* **Out-of-Scope Non-Goals:** implementar todas las propuestas a la vez; crear productos o motores separados por público; exigir entrevista, NDA o entregables FDE para proyectos personales; garantizar ahorro de tokens o estimaciones exactas de costo/alcance; asumir ramas por fase como solución antes de medir su costo; cambiar de proveedor automáticamente ante cualquier error; aprender sin revisión desde repositorios privados; compartir datos entre clientes por defecto; exigir embeddings, GPU o APIs pagadas; formato `.sp` (descartado por el usuario).

## Alternatives Weighed

* **Diseñar Quimera solo para consultores FDE:** descartado porque excluye a programadores que usan Quimera en proyectos propios y no aprovecha las fases ya implementadas para trabajo más amplio.
* **Crear una aplicación o motor separado para cada público:** descartado porque duplicaría planificación, ejecución, estado y mantenimiento. Mantener un núcleo común y hacer opcionales los pasos específicos del trabajo con clientes.
* **Obligar a todos a usar entrevista, NDA e informe al cliente:** descartado porque esos pasos responden a una relación consultor-cliente y añaden fricción a un proyecto personal. Hacerlos visibles cuando el usuario elija el flujo de cliente.
* **Tratar un proyecto grande como una única corrida con más contexto:** descartado porque el contexto crece y la recuperación tras fallo puede obligar a repetir mucho trabajo. Explorar fases encadenadas con dependencias, estado y resúmenes compactos.
* **Crear primero una biblioteca de casos anonimizada entre clientes:** descartado porque anonimizar puede fallar en código, nombres, rutas y detalles del negocio; los embeddings también conservan información derivada. Reconsiderar solo con consentimiento, controles de aislamiento y borrado, revisión de reidentificación y beneficio medido.
* **Reintentar siempre con otro proveedor:** descartado porque errores de autenticación, alcance o salida inválida no se resuelven cambiando de proveedor y pueden duplicar costo o trabajo. Limitarlo a fallos transitorios clasificados.
* **Generar informes directamente desde la narración del agente:** descartado porque puede declarar terminado un cambio sin pruebas o auditoría aprobadas. La evidencia VERIFIED debe determinar el estado.
* **Activar aprendizaje automático local como base del ahorro:** aplazado porque la Mac es el único equipo disponible y aún no hay medición frente a reglas, resúmenes y plantillas locales.

## Key Decisions & Staging for Next Steps

1. **Públicos y estructura:** tratar consultores FDE y programadores individuales como públicos del mismo producto. Compartir el núcleo de proyectos, fases, dependencias, estado y evidencia; mantener opcionales los pasos específicos de cliente.
2. **Planificación de proyectos grandes:** explorar un plan maestro revisable que divida objetivos en fases encadenadas, registre dependencias y permita fases independientes cuando no haya dependencia. Definir cómo una fase bloqueada afecta a las siguientes.
3. **Estado y recuperación:** usar estado y evidencia por fase para checkpoints y reanudación tras pausa o fallo. Evitar volver a ejecutar fases verificadas sin una razón explícita; definir cómo se representa una fase parcialmente aplicada.
4. **Contexto y tokens:** preparar contexto compacto por fase a partir de requisitos y decisiones pertinentes, con enlaces/versiones a su fuente. Medir tokens, repeticiones y requisitos omitidos. Evaluar ramas por fase como opción de aislamiento después de estimar costo y complejidad.
5. **Rutas según el trabajo:** permitir la ruta de proyecto personal sin entrevista comercial ni informe al cliente. Ofrecer captura guiada de requisitos y paquete de entrega para FDE; tratar el NDA como requisito del contexto cliente que se acuerda fuera de Quimera, salvo que se defina una función concreta de gestión.
6. **Control de gasto y seguridad:** determinar si el presupuesto usa tokens medidos, estimación del proveedor o proxy local; fijar umbral, freno y excepción. Decidir retención por tipo de dato, ubicación y borrado antes de ampliar almacenamiento o compartir datos.
7. **Validación:** comparar proyectos equivalentes con/sin plan por fases y resúmenes compactos. Medir tokens, fallos, reparaciones, tiempo, trabajo repetido y requisitos omitidos; no reutilizar datos reales de clientes entre corridas sin autorización.
8. **Límites abiertos:** definir tamaño máximo práctico de fase, formato de dependencias, estados de reanudación, política ante cambios del proyecto entre fases, y si checkpoints requieren ramas o pueden usar el mecanismo actual. Confirmar qué proveedores ofrecen mediciones de uso comparables.
