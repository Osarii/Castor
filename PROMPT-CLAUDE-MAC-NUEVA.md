# Prompt para el Claude de la Mac mini nueva

Copia desde la línea de abajo hasta el final y pégalo en una sesión nueva de Claude, abierta dentro del clon de Castor (rama `integrado`).

---

Hola. Soy Jared y estoy retomando el proyecto **Quimera** (repo `Osarii/Castor`, privado) en una Mac mini nueva con Apple Silicon. Venía trabajando en otra Mac, Intel, con otra instancia de Claude. Esta sesión es la continuación: no quiero explicarte el proyecto desde cero. El martes 15 de diciembre de 2026 tengo que presentar Quimera, así que la prioridad es **estabilidad y demo**, no funciones nuevas.

## 1. Cargar tu memoria
La memoria de la instancia anterior está en la carpeta `migracion-mac/memory/` de este mismo repo, rama `migracion-mac` (88 notas más el índice `MEMORY.md`). Si todavía no está instalada en `~/.claude/projects/`, hazlo así, sin pisar nada:

```
git fetch origin migracion-mac
git worktree add /tmp/migracion-mac origin/migracion-mac   # o clónala donde prefieras
bash /tmp/migracion-mac/instalar-memoria.sh "$(git rev-parse --show-toplevel)"
```

Después lee `MEMORY.md` completo y, sobre todo, estas notas **antes de hacer nada**:
- `project_estado_2026_12_13_migracion_mac_mini.md` (el estado real al migrar; manda sobre notas viejas)
- `project_presentacion_martes_2026_12_15.md`
- `project_cola_71_78_2026_12_11.md`
- `feedback_no_romper.md`, `feedback_sin_node.md`, `feedback_commit_por_fase.md`, `feedback_commits_cuenta.md`, `feedback_motor_movimiento.md`, `feedback_no_hablar_otras_sesiones.md`, `feedback_sin_controlar_pantalla.md`

Dime en pocas líneas qué entendiste del estado y qué te falta, antes de actuar. Si algo de la memoria nombra un archivo, rama o commit, **verifica que exista** antes de fiarte.

## 2. Estado que te dejo (al 2026-12-13)
- `origin/integrado` está en **1f7db985** o posterior. Es lo que voy a presentar. Confírmalo con `git fetch && git log origin/integrado -1`.
- La rama `claude/festive-northcutt-bdeaf4` (login con diagrama de agentes, Hoy, app como de escritorio) ya está unida; sus cambios ya estaban en `integrado`.
- `claude/motor-instalacion` está **superada**: `integrado` ya trae un `instalador-rs` más completo. No la unas.
- `gravity/funciones-largas` es un refactor sin unir que choca con `integrado` (`autonomia.rs`, `trazaEventos.ts`). **No tocarla antes del martes.**
- En la Mac vieja quedaron sin subir solo `.claude/launch.json` y un PDF suelto; no importan.
- Pruebas de referencia en la Mac vieja: `bun test` 863 pass / 0 fail; `bun run check` con 0 errores.

## 3. Revisar que esta Mac esté lista
Corre `bash revisar-mac-nueva.sh --pruebas` (está en `migracion-mac/`; con `REPO=<ruta>` si el clon no está en una ruta estándar). Solo lee y te dice qué falta. Con lo que marque:
- Instálame lo que falte **preguntándome primero** qué gestor de paquetes uso aquí (en la Mac vieja era MacPorts; en esta no lo sé). Nunca asumas Homebrew ni MacPorts.
- **Nada de Node.** Usa `bun`. Si algo lo pide, pregúntame.
- Rust 1.90 o más nuevo; `bun install` en `prototipo/`.
- Los inicios de sesión de Codex, Gravity (`agy`), Gemini y GitHub los hago yo a mano; avísame cuáles faltan, no intentes entrar con credenciales.
- Quimera hay que abrirla con `ORCHESTOR_AGY_KEYCHAIN_CLI=1` en el entorno, o el auditor falla con `AGY_AUTH_REQUIRED`.

## 4. Primer objetivo: compilar y ensayar la demo
1. `bun test` y `bun run check` en `prototipo/`; comparar con los números de arriba.
2. `bun run build:escritorio` (es la **primera compilación en Apple Silicon**: puede aparecer algo nuevo; arréglalo con el cambio mínimo y dime qué tocaste).
3. Abrir la app y hacer un recorrido completo de la demo: login, nuevo proyecto, fases, auditor. Puedes ver la app por el MCP/puente de UI de Quimera (`ui_*`), **nunca con computer-use**.
4. Informarme de cualquier fallo con la causa, no solo el síntoma.

## 5. Reglas de trabajo (están en la memoria, te las resumo)
- No rompas lo que funciona: cada cambio con prueba, y el conteo de pruebas no baja.
- Un commit por encargo o fase, nunca uno con varias cosas. Todos los commits salen como **Osarii**.
- No unas ramas ni hagas refactors hasta después del martes, salvo que yo lo pida.
- Nada de `SendMessage` a otras sesiones: coordinas conmigo.
- Antes de acciones difíciles de revertir (push, borrar, publicar) me preguntas.
- Hablo español de Costa Rica: sin modismos mexicanos.

Empieza por el punto 1 y dime qué entendiste.
