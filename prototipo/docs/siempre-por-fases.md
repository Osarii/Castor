# Creación de proyectos y objetivos por fases

## Diagnóstico

| Entrada | Flujo anterior | Flujo actual |
| --- | --- | --- |
| Nuevo proyecto, Proyectos, Hoy, Lienzo y paleta | «Nuevo proyecto» registraba nombre y carpeta. Las acciones «Nueva tarea» y «Nueva app» guardaban un manifiesto con una sola tarea `principal`. | El formulario compartido prepara el pedido y abre la revisión de fases. Al confirmar registra el proyecto, si corresponde, y crea su objetivo. |
| Objetivo persistente | El formulario guiado enviaba una tarea directamente a `objetivos/crear`. «Detallar en fases» estaba disponible desde un objetivo de una sola fase que ya existía. | El formulario prepara un manifiesto base. Antes de guardar, la revisión convierte la propuesta en las tareas ejecutables. El acceso de objetivos heredados sigue disponible. |
| Chat del proyecto | `chat_quimera_enviar` devolvía seis pasos fijos de análisis, plan, implementación, pruebas, auditoría y entrega. El chat enviaba el borrador directo al motor. | Los pedidos de construcción y los borradores de conversaciones guardadas abren el formulario de revisión. Las consultas de estado, informe y control conservan su ruta. |
| Bot Quimera y Coordinar | El Bot abría «Nueva tarea» desde un borrador. Coordinar producía su propio JSON con Claude y permitía desde una fase; el motor ya admitía dependencias y cuentas. | El Bot hereda el formulario compartido. Coordinar usa el planificador compartido y conserva la selección de proyecto, roles y cuentas, así como el seguimiento sobre Fiber. |
| MCP `objetivo_crear` | Aceptaba `NuevoObjetivo`, incluso con una sola tarea. El modo del servidor decidía si podía ejecutar después. | El cliente entrega el pedido aceptado, el plan detallado, una tarea base y la confirmación de revisión. Fiber aplica las mismas validaciones y compila las fases. El cliente MCP todavía obtiene el borrador del planificador por su propia cuenta. |
| Plantillas | «Crear desde plantilla» copiaba archivos. Guardar como plantilla persistente almacenaba una copia de un objetivo. Los manifiestos de misión con plantilla se ejecutaban como una unidad. | La herramienta copia los archivos y abre «Nuevo proyecto» con esa carpeta. La plantilla web con servidor expone una ruta local de salud comprobable. La copia de objetivos y las misiones individuales con plantilla conservan su propósito. |

Las operaciones remotas de registro, como aceptar un proyecto asociado a una reunión o un trabajo, crean registros del servicio. Esos registros pueden carecer de repositorio. El primer trabajo de construcción local entra por el formulario de fases al elegir su repositorio.

### Capturas ausentes

Las corridas persistentes inicializaban `before_capture_id` y `after_capture_id` como nulos. La vista de Fases usaba `incluir_capturas` para leer capturas ya guardadas y dejaba adjuntarlas en forma manual. La asignación automática de Diseño pertenece a sus propias operaciones. Una URL o un script de desarrollo por sí solos no conectaban esa evidencia con la corrida.

Esto explica que fases de proyectos reales pudieran mostrar «Esta fase no tiene capturas» aunque el proyecto tuviera interfaz. El flujo anterior carecía de una operación de captura en el corredor persistente y no guardaba un diagnóstico por fase. El inicio de scripts desde la sesión normal de Diseño también está bloqueado en su lanzador hasta contar con aislamiento y aprobación.

## Flujo de escritorio

1. La persona selecciona Codex, Claude Code o Gravity y la cuenta de planificación. El proveedor propone una especificación con objetivo, público, funciones, estilo, aceptación y alcance excluido cuando hace falta. Los datos del negocio ausentes se marcan «por confirmar». La persona ve el pedido original y puede usarlo, editar la propuesta o aceptarla.
2. `planificar_fases` prepara de dos a seis fases con la especificación elegida y el inventario disponible del repositorio. Una fase mínima requiere un motivo del proveedor. El formato anterior de la caché sigue deserializándose. Si carece del detalle necesario para una creación, se genera un plan nuevo.
3. `FasesPrevistas` permite editar objetivo, pasos, archivos, criterios, pruebas, evidencia y dependencias por fase. La persona puede cambiar la prioridad visible, dividir una fase o unir fases contiguas de la misma área. El motor ordena las dependencias antes de ejecutar. El frontend y el backend tienen archivos separados y la fase de integración declara ambas dependencias. El validador reconoce cruces por alcance, directorios convencionales y extensiones de interfaz.
4. «Empezar» entrega a Fiber los primeros intentos del plan revisado. Las fases usan los roles de supervisión y auditoría del objetivo, con agente implementador y cuenta seleccionables por fase. Fiber conserva sus topes, cupos y aprobaciones para intentos posteriores. Los modos que limitan la concurrencia pueden ejecutar solo una fase a la vez. Un problema al iniciar deja el objetivo guardado en pausa.
5. La supervisión registra las instrucciones reales de arranque en la actividad. La fase guarda el resumen, las pruebas y los resultados de evidencia. El auditor recibe el plan, el resumen, las respuestas observadas y los identificadores de las capturas, y explica qué se cumplió y qué quedó sin demostrar. La puerta de auditoría completa, con cobertura de archivos y veredicto aprobado, sigue decidiendo el estado verificado.

## Evidencia de interfaz y API

La captura anterior se toma sobre el worktree de la fase antes de que escriba el implementador. La posterior usa el candidato aislado que recibe las pruebas. Quimera abre la ruta indicada con el navegador de Diseño y guarda el par en su almacén de capturas. Un fallo queda como aviso en el lado afectado y explica cómo corregir la ruta o el servidor.

La vista estática se sirve en loopback cuando existe `index.html`. Si el repositorio declara `scripts.dev`, el motor intenta ejecutarlo con Bun en el sandbox de macOS, con un puerto asignado y sin salida de red. Para Vite pasa el host y el puerto al comando. Otros scripts deben respetar `HOST` y `PORT`. Si el proyecto necesita dependencias, la preparación existente de `castor.json` requiere aprobación del commit base. El motor puede detectar el comando sobre el candidato cuando el proyecto inicial todavía no lo tenía.

La evidencia de API usa peticiones GET a las rutas locales del plan. Registra método, ruta, código y cuerpo acotado. Fases y portada muestran ambas observaciones, o el aviso del servidor cuando faltan. Las pruebas de autenticación, migraciones, trabajos programados y operaciones que escriben datos se ejecutan mediante el comando de pruebas del proyecto. La vista previa automática de servidores no cubre procesos que requieren red externa u otros puertos. Las imágenes están disponibles para revisión humana. La auditoría por CLI recibe sus referencias y los diagnósticos, y queda pendiente adjuntar los píxeles al proveedor.
