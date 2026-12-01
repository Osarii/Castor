# Apps · punto de conexión

Fase 0 no implementa B1–B8. El panel informa que todavía no tiene funciones; no arranca procesos ni ofrece controles inactivos.

| Extensión | Archivo propio |
| --- | --- |
| Acciones Tauri `apps(accion, datos)` | `prototipo/src-tauri/src/apps/mod.rs` |
| Despacho puro del motor | `prototipo/fiber-rs/src/apps/mod.rs`, función `comando` |
| Enganches `Modulo` | `prototipo/fiber-rs/src/apps/mod.rs`, `impl Modulo for Apps` |
| Panel diferido | `prototipo/src/lib/modulos/apps/Panel.svelte` |
| Lógica pura | `prototipo/src/lib/modulos/apps/modelo.ts` |
| Servicio del panel / IPC | `prototipo/src/lib/modulos/apps/servicio.ts` → `prototipo/src/lib/servicios/apps.ts` |
| Herramientas MCP `apps_*` | `prototipo/fiber-rs/src/apps/mcp.rs` |
| Plantillas futuras | `prototipo/plantillas/apps/` |

Al agregar el primer enganche, poner `ACTIVO = true` en el mismo `mod.rs`, para recomprobar el candidato exacto antes del merge. No modificar archivos compartidos ni importar Cerebro o Biblioteca. Los datos futuros van en `<datos de la app>/apps/`, en JSON con `version`; MCP recibe su subcarpeta `apps/`.

`contratos/manifiesto.rs` ofrece `validar(bytes)` y `leer_base(repo, SHA)`. Solo lee `quimera-app.json` del commit base, hasta 16 KiB, y rechaza enlaces, campos desconocidos, versiones o tipos inválidos, comandos que no sean vectores y URL con host distinto de `127.0.0.1`. `url` puede omitirse para una consola. No lee el archivo editable ni modifica `castor.json`; no ejecuta ni aprueba comandos. B1/B2 deberán conectar la aprobación humana existente antes de cualquier ejecución aislada.

Para contexto, aportes, protección y aislamiento de fallos rigen los mismos límites y decisiones documentados en [Cerebro](cerebro.md). Las rutas de `protegidos` admiten archivos, directorios terminados en `/` y los patrones que ya reconoce Fiber. Una ruta inválida produce `revisar`. `.quimera/` se omite del alcance, de diffs y de commits nuevos; integración y publicación rechazan commits que la cambien.

Pendiente de B4: el módulo Apps todavía no convierte `protegidos` del manifiesto en protecciones efectivas. Fase 0 ofrece el lector y el enganche; no implementa pruebas protegidas ni plantillas.
