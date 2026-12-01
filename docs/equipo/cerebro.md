# Cerebro · punto de conexión

Fase 0 no implementa A1–A8. No hay procesos, almacenes ni consultas nuevos al arrancar.

| Extensión | Archivo propio |
| --- | --- |
| Acciones Tauri `cerebro(accion, datos)` | `prototipo/src-tauri/src/cerebro/mod.rs` |
| Despacho puro del motor | `prototipo/fiber-rs/src/cerebro/mod.rs`, función `comando` |
| Enganches `Modulo` | `prototipo/fiber-rs/src/cerebro/mod.rs`, `impl Modulo for Cerebro` |
| Panel diferido | `prototipo/src/lib/modulos/cerebro/Panel.svelte` |
| Lógica pura | `prototipo/src/lib/modulos/cerebro/modelo.ts` |
| Servicio del panel / IPC | `prototipo/src/lib/modulos/cerebro/servicio.ts` → `prototipo/src/lib/servicios/cerebro.ts` |
| Herramientas MCP `cerebro_*` | `prototipo/fiber-rs/src/cerebro/mcp.rs` |

Al agregar el primer enganche, poner `ACTIVO = true` en el mismo `mod.rs`: habilita materializar el candidato exacto para recomprobar antes de integrar. Las cinco operaciones del trait ya se llaman desde el motor. No cambiar el registro compartido ni importar Apps o Biblioteca.

Los datos futuros van en `<datos de la app>/cerebro/`, en JSON con `version`. No guardar secretos: usar `secretos::redactar`. El IPC resuelve esta carpeta sin crearla hasta que exista una acción real. El MCP recibe la subcarpeta `cerebro/` de su raíz configurada.

`contexto` recibe las rutas autorizadas de la asignación; `comprobar` recibe los archivos cambiados. Los aportes declaran `<área>/<archivo>` relativo a `.quimera/aportes/`, como indica el contrato. Se validan rutas y enlaces antes de escribir. Los límites cuentan bytes UTF-8 de origen, título y texto: 4 KiB por bloque y 16 KiB acumulados. Un exceso se omite con hallazgo `revisar`, que detiene el avance para revisión. La información se añade como datos JSON únicamente al implementador.

Los hallazgos de los módulos no se envían al auditor. Se consultan antes de probar, al finalizar y antes de integrar; cualquier nivel distinto de `bien` impide continuar automáticamente. Fase 0 no agrega la pantalla A7 ni una aprobación nueva. `al_terminar` recibe también los resultados fallidos y sus propios fallos quedan como `revisar`.

Los ejemplos y pruebas del contrato están en `prototipo/fiber-rs/src/contratos/`. Cambiar ese contrato requiere acuerdo de ambos.
