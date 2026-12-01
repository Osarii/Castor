# Biblioteca · punto de conexión

Fase 0 no implementa L1–L5 ni modifica la galería existente.

| Extensión | Archivo propio |
| --- | --- |
| Acciones Tauri `biblioteca(accion, datos)` | `prototipo/src-tauri/src/biblioteca/mod.rs` |
| Despacho del motor y enganches `Modulo` | `prototipo/fiber-rs/src/biblioteca/mod.rs` |
| Herramientas MCP `biblioteca_*` | `prototipo/fiber-rs/src/biblioteca/mcp.rs` |
| Panel existente | `prototipo/src/lib/modulos/skills/Skills.svelte` |
| Lógica y servicio existentes | `prototipo/src/lib/modulos/skills/modelo.ts` y `servicio.ts` |
| Apertura de repositorios existente | `prototipo/src-tauri/src/skills.rs` |

El comando nuevo todavía devuelve `BIBLIOTECA_NO_IMPLEMENTADO`. No se consulta aitmpl, no se descarga ni instala contenido. El panel de Skills conserva la búsqueda que ya tenía.

Al agregar enganches, poner `ACTIVO = true` en el `mod.rs` del motor. Los datos futuros van en `<datos de la app>/biblioteca/`, con JSON versionado; MCP recibe su subcarpeta `biblioteca/`. Los archivos aportados van bajo `.quimera/aportes/biblioteca/`, solo al implementador. Rigen los límites, la redacción de secretos y el aislamiento de fallos descritos en [Cerebro](cerebro.md).

El registro compartido ya enlaza el módulo, el comando y MCP. Cada área agrega sus acciones y herramientas en su propia carpeta, sin modificar `lib.rs` ni `mcp/` compartidos.

## Estado L4 · Uso de instalados por agentes

- `ACTIVO = true` en `prototipo/fiber-rs/src/biblioteca/mod.rs` y enganches `Modulo::archivos`, `Modulo::contexto` y `Modulo::comprobar` implementados en `prototipo/fiber-rs/src/biblioteca/aportes.rs`.
- Al iniciar una tarea del implementador con elementos instalados en el proyecto, se copian a `.quimera/aportes/biblioteca/` (verificando SHA-256 y redactando secretos) y se informa al implementador mediante bloques de contexto acotados (<= 4 KiB por bloque, <= 8 KiB total).
- Un agente del catálogo solo aporta instrucciones al implementador (nunca al auditor ni al supervisor), y sus campos `tools`, `model`, `allowed-tools`, `disallowed-tools`, `permissionMode` y `permissions` del frontmatter se eliminan y se ignoran.
- Acción de comando `biblioteca("estado_agentes", { proyectoId })` y tarjeta diferida `UsoAgentesBiblioteca.svelte` en «Mis instalados».
- Probado con el ejecutor simulado para **Claude**, **Codex** y **Gravity** (`antigravity`). **Pendiente:** prueba con los tres agentes reales.
