# Informe del destrabador de fases

Rama `claude/motor-destrabador`, 21 de diciembre de 2026.

## Implementación

- Fiber consulta los incidentes persistidos desde el despacho. El registro de fallos conserva su función de observación. Las reparaciones guardan el número de ronda, de manera que varias asignaciones de una ronda no se cuentan como varias reparaciones.
- La configuración por objetivo habilita el destrabador por defecto. Los límites iniciales son cuatro rondas repetidas, dos intervenciones por fase y 64 MiB de recursos. El agente y su modelo pueden configurarse y, si falta esa configuración, se heredan del supervisor.
- El diagnóstico recibe el criterio, el plan, los alcances, las pruebas, el incidente, los hallazgos guardados, los documentos de bloqueo y decisión, los archivos de configuración del arranque, las rutas del candidato y el ajuste anterior. Los datos se redactan antes de enviarlos al proveedor de diagnóstico.
- La respuesta se deserializa mediante un contrato JSON estricto. El motor verifica las rutas concretas, las dependencias, los archivos protegidos y de aceptación, los alcances de otras fases activas, el tamaño del recurso, los enlaces y las sobrescrituras. Los diagnósticos de motor y entorno generan avisos sin acciones.
- Si hay un ciclo activo de reparación, el despacho cancela la misión con la misma operación que usa la interfaz y conserva su candidato. Para reintentar, usa el flujo de reejecución con candidato y almacena el ajuste junto con los recursos pendientes. Al lanzar el intento siguiente, primero retoma y valida el checkpoint con los alcances anterior y nuevo, luego copia los recursos. La reserva del intento guarda el alcance actualizado y la lista de archivos tocados.
- La acción de volver a auditar llama al flujo existente de reauditoría. El diagnóstico y el resultado de las acciones quedan en el objetivo y en la actividad, y la tarjeta de fase muestra el diagnóstico de Quimera. En la administración del proyecto se pueden cambiar la activación, el máximo de intervenciones y el agente.
- Los intentos de diagnóstico se registran antes de invocar al proveedor. La configuración y el historial tienen valores por defecto al cargar datos anteriores.

## Pruebas automatizadas

El nuevo módulo de pruebas utiliza un ejecutor falso, una copia de trabajo Git temporal y recursos binarios locales. Comprueba:

1. Copia de audio después de validar el checkpoint, antes del implementador, con verificación del alcance ampliado.
2. Corrección de un ajuste anterior que contradice el criterio.
3. Ampliación del alcance para incluir el `arranque.ts` solicitado por `package.json`.
4. Diagnóstico de motor y conservación del aviso sin aplicar acciones.
5. Rechazo de dependencias, ENCARGO.md, escapes absolutos y relativos, enlaces simbólicos, sobrescrituras y rutas de otra fase activa.
6. Límite de dos intervenciones y deduplicación del incidente.
7. Configuración desactivada, contrato JSON estricto y cancelación de la misión tras cuatro rondas distintas con hallazgos sobre el mismo archivo.

Resultados obtenidos en el entorno de Codex:

| Comprobación | Resultado |
| --- | --- |
| Fiber, pruebas nuevas del destrabador | 10 pasaron, 0 fallaron |
| Tauri, pruebas del despacho de objetivos | 5 pasaron, 0 fallaron |
| Rust, suite completa de Fiber | 798 pasaron, 19 fallaron, 17 ignoradas |
| Rust, suite completa de Tauri | 265 pasaron, 11 fallaron, 2 ignoradas |
| Svelte check con Bun | 0 errores, 0 advertencias |
| Bun, pruebas de roles, trazas y servicio de fases seleccionadas | 25 pasaron, 0 fallaron |
| Bun, conjunto amplio de persistencia | 198 pasaron, 1 error de importación de `isTauri` en la biblioteca disponible |

Las suites completas de Rust se ejecutaron dentro de la caja de Codex. Las fallas de Fiber corresponden a sandbox anidado, listeners locales y canarios de aislamiento. En Tauri se observan fallos por las restricciones de red y sandbox, además de la falla previa indicada de `coordinador_alcance::tests::no_propone_node_ni_comandos_vacios`. No se modificó esa prueba. La ejecución fuera de la caja fue rechazada por el mecanismo de aprobación (`approval request failed`), por lo que los umbrales de aprobación de las suites completas permanecen sin verificar. Después de la última actualización del historial se volvieron a ejecutar las diez pruebas nuevas.

Comandos de comprobación específicos:

```sh
cd prototipo/fiber-rs
cargo test --lib destrabador::tests
cargo test --lib
```

```sh
cd prototipo/src-tauri
cargo test --lib objetivos::despacho::tests
cargo test --lib
```

## Cómo probarlo a mano

1. En un proyecto de prueba, abre la administración del objetivo y verifica que «Destrabar fases solo» esté marcado. Deja el máximo en dos.
2. Incluye un audio rastreado en `app-recursos/01.m4a`. Define una fase que exija `libros/01.m4a`, con un alcance que omita esa ruta. Haz que el implementador guarde un cambio parcial y que la auditoría detenga la fase por el audio faltante.
3. Revisa la etapa Destrabador. Si propone ampliar el alcance y copiar el recurso, el próximo implementador debe recibir la copia de trabajo con el parcial y el audio. El ajuste debe incluir el alcance anterior y la ruta nueva.
4. Repite con una fase cuyo criterio exija que el arranque funcione y cuyo `package.json` llame a un `arranque.ts` ausente. Comprueba que el siguiente intento reciba esa ruta.
5. Para un fallo de Git por licencia o del entorno, verifica que aparezca el diagnóstico en actividad y avisos y que no se aplique un ajuste. Para el límite, deja que la misma fase alcance tres incidentes distintos y comprueba que el tercero informe que se agotaron las intervenciones.
6. Desactiva el destrabador y comprueba los flujos manuales de reintentar, guardar y continuar y volver a auditar.

## Pendiente

- La verificación independiente de contradicciones semánticas arbitrarias entre dos textos naturales no está implementada. El ajuste se subordinó explícitamente al criterio original, que se conserva íntegro y se sigue verificando mediante la auditoría. Se probó la corrección del ejemplo de 0.0.0.0 con el proveedor falso.
- No se probó el proveedor real con modelos. La preparación de diagnóstico reutiliza la copia temporal de lectura del auditor y entrega los datos en el prompt, con las rutas de trabajo denegadas. Claude tiene las herramientas y MCP deshabilitados. Codex usa su caja de solo lectura y búsqueda web deshabilitada. Ambos procesos CLI conservan la conectividad necesaria para el transporte del modelo, por lo que no se ha demostrado una separación de red de transporte a nivel del sistema operativo. Los otros CLI reciben red deshabilitada y podrían necesitar un transporte externo para funcionar. Los proveedores de revisión por API hacen la consulta mediante el adaptador del host.
- Queda pendiente certificar fuera de la caja que las suites completas alcancen 806 o más pruebas Fiber y 275 o más de Tauri.
- No se pudieron crear los commits locales solicitados. `git add` devolvió EPERM al crear el índice en `/Users/osari/Documents/Castor/.git/worktrees/motor-destrabador/index.lock`; el intento de escalación fue rechazado. Los cambios permanecen en el worktree de la rama, preparados para commits pequeños con autor Osarii cuando esté disponible el permiso de escritura del índice. No hubo push.

Se respetó la exclusión de `prototipo/fiber-rs/src/mission_orchestration.rs` y sus pruebas.
