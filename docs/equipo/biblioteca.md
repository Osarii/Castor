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
- Probado con el ejecutor simulado para **Claude**, **Codex** y **Gravity** (`antigravity`).
- Herramientas MCP de solo lectura anunciadas en `tools/list` (`prototipo/fiber-rs/src/biblioteca/mcp.rs`); las acciones de aprobación, instalación, activación, borrado y limpieza siguen bloqueadas y no se anuncian.
- **Prueba real con los tres agentes** (`prototipo/fiber-rs/examples/biblioteca_agentes_reales.rs`, no se ejecuta en `cargo test`): crea un repositorio git desechable y una carpeta temporal de datos en `std::env::temp_dir()`, instala sin red una skill sintética con una palabra clave (`QUIMERA-VERDE-4821`), prepara aportes y bloques de contexto por el camino del motor e invoca una vez cada CLI (`claude`, `codex`, `agy`, tope de 180 s). Para ejecutarla desde `prototipo/fiber-rs/`:

```bash
QUIMERA_PRUEBA_REAL=1 cargo run --offline --example biblioteca_agentes_reales
```

Sin `QUIMERA_PRUEBA_REAL=1` sale enseguida sin hacer nada. Devuelve código `0` si los tres pasan (`PASS`) y `1` si alguno falla (`FAIL`), imprimiendo tabla y JSON final. **Pendiente:** ejecución manual por la persona con las sesiones reales de los tres agentes.

## Estado L5 · MCPs y plugins con aprobación reforzada

- Motor puro en `prototipo/fiber-rs/src/biblioteca/reforzado_tipos.rs`, `reforzado_analisis.rs`, `reforzado.rs` y pruebas en `reforzado_tests.rs`; descarga fijada a commit en `prototipo/src-tauri/src/biblioteca/reforzado.rs`.
- Antes de guardar y antes de activar, analiza y muestra qué ejecuta (`command`, `args`, avisos de lanzadores/intérpretes) y a qué se conecta (URLs, hosts, registros de paquetes, variables de entorno declaradas).
- Se guarda por proyecto en `<datos>/biblioteca/proyectos/<hash>/reforzados.json` y `contenido-reforzado/` (nunca en `~/.claude`, `~/.codex` ni `~/.gemini`), **siempre apagado por defecto** (incluso tras actualizar).
- Activar exige **segunda confirmación** (dos casillas de revisión + confirmación explícita + palabra `ACTIVAR` + verificación de commit y SHA-256 en disco).
- **Hooks, ajustes y mods nunca se activan**, tampoco los que vengan dentro de un plugin (`contains`, claves JSON o rutas de archivo); un plugin que solo contenga hooks/ajustes/mods queda bloqueado para activación.
- Servidores MCP activos solo se entregan al implementador de **Claude** dentro del aislamiento (`--strict-mcp-config --mcp-config .quimera/aportes/biblioteca/mcp-config.json`), nunca al supervisor ni al auditor. En **Codex** y **Gravity** los servidores MCP no se activan por seguridad y la interfaz lo explica.
- **Qué parte de L5 es solo con Claude:** únicamente la ejecución de servidores MCP (locales stdio o remotos) aplica a **Claude** implementador dentro del aislamiento (`ContenedorEstricto` + `--strict-mcp-config` + `--mcp-config`). **Codex** y **Gravity** nunca reciben servidores MCP por seguridad (y tanto el motor como el informe/interfaz lo declaran como `no_seguro_mcp`), aunque sí pueden recibir las guías de texto saneadas de un plugin mediante `.quimera/aportes/biblioteca/`. **Hooks, ajustes y mods nunca se activan** en ningún agente.
- **Prueba real de MCP reforzado** (`prototipo/fiber-rs/examples/biblioteca_mcp_real.rs`, no se ejecuta en `cargo test`): crea en `std::env::temp_dir()` un servidor MCP local mínimo por stdio en `python3` (herramienta `eco_quimera` que devuelve `QUIMERA-AZUL-7310`, sin red ni terceros) y un repositorio git desechable, lo pasa por el flujo reforzado del motor (análisis de ejecución/conexiones, guardado apagado por defecto, verificación de apagado y activación con segunda confirmación), invoca una vez al implementador real de **Claude** con `--strict-mcp-config` y `--mcp-config` (tope de 180 s) y comprueba sin invocar modelos que **Codex** y **Gravity** no reciben ese MCP y que el informe/interfaz lo declaran. Para ejecutarla desde `prototipo/fiber-rs/`:

```bash
QUIMERA_PRUEBA_REAL=1 cargo run --offline --example biblioteca_mcp_real
```

Sin `QUIMERA_PRUEBA_REAL=1` sale enseguida sin hacer nada. Imprime tabla y JSON final con `PASS`/`FAIL` y motivo, devolviendo `0` si todo pasa y `1` si algo falla. **Pendiente:** ejecución manual por la persona con la sesión real de Claude.
