# p38 · Contexto automático del plan

El coordinador toma el proyecto activo, lee su carpeta y HEAD, y detecta el
comando de pruebas sin ejecutarlo. Usa Bun incluso sin lockfile y Cargo con
`--offline`. El inventario sirve de contexto al planificador: no se guarda como
una autorización general de escritura.

El planificador devuelve fases, archivos exactos de código y pruebas, y un
comando propuesto cuando no hay uno detectable. Puede devolver una sola
pregunta si falta una decisión imprescindible. Se compila con Fiber, se
previsualiza automáticamente y se presenta el resumen con un botón para
aprobar y guardar en pausa. Contexto, roles y edición del plan están plegados
en Avanzado. Editar el pedido o el contexto descarta el borrador; editar el
plan invalida su revisión. La ejecución conserva la aprobación por fase.

## Preparación segura

- Sin carpeta o sin Git propio: crea una carpeta exclusiva por ID del proyecto
  en el directorio de datos de Fiber, bajo `proyectos/`, e inicializa Git con
  un commit vacío. No agrega archivos, ejecuta hooks ni firma commits.
- Una carpeta proporcionada sin Git queda intacta: no se importa ni copia su
  contenido a la carpeta nueva. El resumen muestra la ubicación que se usará.
- Un repositorio existente se lee, incluso si tiene cambios sin confirmar;
  nunca recibe init, add ni commits. Fiber conserva sus comprobaciones al
  ejecutar. Una carpeta reservada ocupada sin Git, un repositorio sin HEAD o
  una subcarpeta perteneciente a otro repositorio requieren elegir una carpeta
  válida en Avanzado; no se adivina ni confirma trabajo ajeno.
- Las rutas se comprueban antes de normalizarlas: sin comodines, directorios,
  enlaces simbólicos, escapes ni rutas protegidas. Se vuelve a comprobar el
  plan editado al revisar y al guardar. Las raíces permitidas por el motor
  siguen siendo `src/`, `tests/`, `workflows/` y `docs/`.

## Decisiones y dudas

Se conserva la confirmación del consumo de cuota al planificar y la aprobación
manual de las fases. Aprobar el resumen no inicia agentes. No se amplió el
motor para escribir manifiestos en la raíz; para proyectos vacíos se recomienda
Bun sin dependencias ni `package.json`. Repositorios con otra estructura siguen
sujetos a las restricciones existentes de Fiber.

La exploración solo ocurre al abrir este flujo, cambiar de proyecto o pedir un
plan, fuera del hilo de interfaz. Omite dependencias, compilados y enlaces;
acota el inventario a 500 archivos, 5000 entradas, 12 niveles y archivos de
hasta 1 MiB. El mensaje al modelo contiene un inventario parcial dentro del
límite existente de 4000 bytes. No se agregaron dependencias ni sondeos.

## Verificación

- `bun test src`: 536 pruebas correctas.
- `bun run check`: 0 errores, 0 avisos; ningún archivo supera 950 líneas.
- `cargo test --offline` en ambos crates: compilación correcta. Las suites de
  biblioteca reportan 266 pruebas correctas y 11 fallidas en Fiber, y 97
  correctas y 2 fallidas en Tauri. Los fallos requieren puertos locales o
  `sandbox-exec`, bloqueados aquí con `Operation not permitted`; al fallar la
  biblioteca, Cargo no termina las suites de integración posteriores.
- Pruebas específicas de detección/preparación y del coordinador: comprueban
  proyectos vacíos, carpetas ajenas, repositorios modificados/sin HEAD,
  propuestas de archivos nuevos, comandos sin Node, rutas inseguras, enlaces,
  cambios de HEAD y conservación de las aprobaciones.
- Detector estático de interfaz: sin hallazgos. `git diff --check`: correcto.

Pendiente: comprobación visual y de extremo a extremo con el planificador real
en Tauri y Android, y mediciones de arranque, memoria y fluidez en hardware.
No se ejecutaron Playwright, Chromium, instalaciones ni servicios reales.
