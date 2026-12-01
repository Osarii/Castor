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

## Notas de enganches compartidos (L4)

- Cambio mínimo y sin romper contratos en `contratos/motor.rs`, `proveedor_real.rs` y `agents.rs`: se añadió `ContextoModulo` por hilo (`contexto_actual` / `con_contexto` con restauración RAII) y `ProveedorMisionReal::con_contexto_modulos(proyecto_id, datos_dir)` para que los módulos (`Modulo::archivos`, `Modulo::contexto`, `Modulo::comprobar`) conozcan el `proyecto_id` y la carpeta de datos activa sin alterar `Tarea`, `Modulo` ni los JSON de `contratos/ejemplos/`.
- `EjecutorAgentes::ejecutar` pasa ese contexto en las llamadas de preparación y comprobación, nunca al supervisor ni al auditor. Si no hay elementos instalados, no cambia ningún comportamiento ni crea `.quimera/`.
- L4 quedó probado con el ejecutor simulado (`Aislamiento` falso) para **Claude**, **Codex** y **Gravity** (`antigravity`), verificando `.quimera/aportes/biblioteca/`, saneamiento de `tools` y `model` en agentes del catálogo y aislamiento total del auditor. **Pendiente:** prueba de extremo a extremo con los tres agentes reales (CLI instalados y con sesión activa).

## Notas de enganches compartidos (L5)

- Cambio mínimo (7 líneas) y sin romper contratos en `prototipo/fiber-rs/src/proveedor_real.rs` dentro de `ProveedorMisionReal::implementar`: consulta `crate::biblioteca::ruta_mcp_config_activo(&tarea.copia, &asignacion.agent)?` bajo el `ContextoModulo` existente y, solo si devuelve `Some(ruta)`, inserta `--mcp-config <ruta>` antes de `-p` conservando `--strict-mcp-config`, `--disallowedTools Bash` y el aislamiento.
- Nunca se llama en `supervisar`, `auditar` ni `redactar`. Si el proyecto no tiene MCPs/plugins activados (apagados por defecto), devuelve `Ok(None)` y no modifica ningún argumento ni crea `.quimera/`.
- `ruta_mcp_config_activo` solo habilita servidores MCP en el implementador de **Claude** dentro de `ContenedorEstricto`/`ProyectoPrivado`. En **Codex** (`ModoAislamiento::NativoDelAgente` en macOS sin `sandbox-exec` envolvente ni flag estricto por archivo sin tocar `~/.codex`) y **Gravity** (`~/.gemini` y `TokenRestringidoAgy` en Windows sin AppContainer) devuelve siempre `Ok(None)` por seguridad. **Pendiente:** prueba con el CLI real de Claude.
