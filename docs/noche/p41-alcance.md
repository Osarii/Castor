# p41: alcance del proyecto

## Origen y cambios

- `NuevaTarea.svelte` imponía `src/**`, `tests/**`, `docs/**` y confundía el inventario del contexto con permisos de escritura. Ahora el campo avanzado vacío significa `**`.
- Los dos prompts del coordinador exigían esas raíces y evitaban `package.json`. Ahora permiten proponer archivos raíz; el compilador fija `**`, visible antes de confirmar.
- `mission.rs` restringía las raíces. Ahora admite rutas relativas y patrones estrictos (`**`, `dir/**`, `dir/*`), manteniendo igualdad de permisos y asignaciones. `**` no puede repartirse entre implementadores simultáneos del mismo manifiesto; las fases que comparten proyecto tampoco concurren con alcance total.
- `coordinador_alcance.rs` mantiene rutas de entregables exactas y rechaza enlaces, pero admite alcance total y restricciones explícitas en el borrador avanzado.
- `CrearObjetivo.svelte` también nace con todo el proyecto; `crear_por_fases` conserva ese permiso cuando viene autorizado en la plantilla.
- Se conserva la aprobación previa. En el resumen de fases, «Permitir todo el proyecto» guarda el permiso sin ejecutar y revoca cualquier aprobación previa de ese intento.
- La resolución de archivos del candidato se reutiliza desde `scope_audit.rs`, sin dependencias nuevas, sondeos ni recorridos completos adicionales.

## Protección y decisiones

Pruebas para archivos raíz, Git incluso anidado, `.env*`, llaves, escapes POSIX/Windows, patrones ambiguos, enlaces finales/intermedios/colgantes, concurrencia, herencia de fases y ampliación sin aprobación automática. Se rechazan también alias de dispositivo y segmentos con punto/espacio final de Windows.

El inventario de pruebas del proyecto ya no se convierte automáticamente en archivos de aceptación inmutables. El comando de pruebas detectado se conserva. La persona puede definir aceptación protegida en Avanzado usando un alcance restringido compatible.

Duda resuelta con criterio conservador: una fase con entrega, checkpoint o archivos de aceptación protegidos conserva su alcance. No se descarta evidencia ni se desprotegen pruebas para ampliarlo. El chat heredado mantiene sus contratos de aceptación por fase; no se migran silenciosamente tareas guardadas.

## Verificación

Se ejecutan `bun test src`, `bun run check` y `cargo test --offline` en ambos crates tocados. Los resultados finales y las limitaciones del entorno se indican en el informe de entrega. No se usan servicios reales, descargas, Playwright ni commits de este repositorio. Android y el aislamiento real necesitan verificación en sus entornos nativos.

Resultados completos:

- `bun test src`: 560 pasan, 0 fallan.
- `bun run check`: 0 errores, 0 advertencias; límite de líneas correcto. Rust modificado también bajo 950 líneas (`autonomia.rs`: 948; `proveedor_real.rs`: 928).
- Fiber, `cargo test --offline`: 272 pasan, 11 fallan, 2 ignoradas. Todos los fallos exigen abrir un listener local o ejecutar `sandbox-exec`; el entorno devuelve `Operation not permitted`. Incluyen API/SSE, puente MCP, preparación, aislamiento y canario de pruebas del proveedor. Las pruebas nuevas pasan.
- Tauri, `cargo test --offline`: 102 pasan, 2 fallan. Fallan `auth_github::tests::cancelacion_y_plazo_liberan_listener` y `quimera::transporte::pruebas::devuelve_una_redireccion_sin_seguirla`, ambas al abrir listeners locales prohibidos por el entorno.
- `git diff --check`: sin errores.

Pendiente de entorno: volver a ejecutar las suites completas con puertos locales y sandbox nativo habilitados; no se debilitaron ni saltaron esas pruebas. No se verificó Android, interfaz visual nativa ni rendimiento en hardware real.

Comprobaciones dirigidas adicionales: alcance físico/lógico (6 pruebas), ampliación pausada (2) y coordinador Tauri (7), todas en verde. Las restricciones de entorno anteriores corresponden a las suites completas.
