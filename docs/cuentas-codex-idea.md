# Idea: varias cuentas de Codex dentro de Quimera

Estado: **solo idea, nada implementado** (2026-11-24). Pedido del usuario: poder iniciar sesión con distintas cuentas de Codex desde Quimera, igual que hoy lo hace en terminales (una cuenta en una terminal y otra en otra), para repartir la cuota.

## Problema

Codex llega al límite de uso de su cuenta (ya pasó en las rondas 3 y 4 del rediseño). Hoy Quimera usa un único `CODEX_HOME` (`ORCHESTOR_MISSION_CODEX_HOME` o `~/.codex`), así que todas las corridas gastan la cuota de la misma cuenta. Cambiar de cuenta obliga a hacer `codex login` a mano y reiniciar.

## Cómo funciona Codex (lo que hace posible la idea)

Codex guarda la sesión en `$CODEX_HOME/auth.json`. Cada terminal puede usar un `CODEX_HOME` distinto y por eso puede tener otra cuenta a la vez. Quimera ya pasa `CODEX_HOME` al proceso (`construir_solicitud_codex` en `prototipo/fiber-rs/src/agents.rs`, con escritura permitida en esa carpeta y en `auth.json`). Basta con que cada cuenta tenga su propia carpeta y Quimera elija cuál pasar. `codex login status` informa si hay sesión, sin mostrar el token.

## Diseño propuesto

**Almacenamiento.** Cada cuenta es una carpeta `<data_dir>/cuentas-codex/<id>/` que actúa como su `CODEX_HOME`. Metadatos (id, nombre visible, fecha) en `<data_dir>/cuentas_codex.json`. Existe siempre una cuenta «predeterminada» que apunta al `~/.codex` normal; no se puede borrar ni mover.

**Elegir qué cuenta se usa** (de menor a mayor prioridad):
1. Comportamiento actual (`ORCHESTOR_MISSION_CODEX_HOME` o `~/.codex`).
2. Cuenta «elegida» como valor por defecto de Quimera para el rol Codex.
3. Cuenta indicada al crear un objetivo (`cuenta_codex`), por ejemplo para repartir objetivos entre cuentas.

**Iniciar sesión.** Quimera no maneja contraseñas ni tokens. El botón «Iniciar sesión» abre una ventana de Terminal con `codex login` y el `CODEX_HOME` de esa cuenta; el usuario completa el inicio de sesión en el navegador y vuelve a Quimera a pulsar «Comprobar». macOS: `osascript`/`open -a Terminal`; Windows: `cmd /c start`.

**Comandos Tauri** (nombres propuestos):

| Comando | Qué hace |
|---|---|
| `cuentas_codex_listar` | Cuentas con estado (`sesion_iniciada`, `detalle`, `predeterminada`, `elegida`) |
| `cuentas_codex_crear(nombre)` | Crea carpeta y metadato; id = slug `[a-z0-9-]`, máx. 32, único |
| `cuentas_codex_iniciar_sesion(id)` | Abre la Terminal con `codex login` |
| `cuentas_codex_estado(id)` | Ejecuta `codex login status` con ese `CODEX_HOME` |
| `cuentas_codex_elegir(id)` | Fija la cuenta por defecto |
| `cuentas_codex_eliminar(id)` | Borra la carpeta, con ruta canónica verificada |
| crear objetivo con `cuenta_codex` | Usa esa cuenta en las invocaciones de ese objetivo |

**Interfaz.** Panel «Cuentas de Codex» en ajustes/agentes: lista con estado, crear, iniciar sesión, comprobar, elegir por defecto, eliminar con confirmación. En «Crear objetivo» (junto al selector por rol) un selector opcional de cuenta. Estado vacío y errores en español.

## Seguridad

- Quimera nunca lee ni muestra `auth.json`; solo pregunta a `codex login status`.
- El `id` se valida contra *path traversal* y nunca se pasa a una shell sin escapar.
- Eliminar solo actúa dentro de `cuentas-codex/`, con la ruta canónica comprobada, y nunca sobre la predeterminada.
- El sandbox de la corrida solo da escritura al `CODEX_HOME` de la cuenta en uso, no a las demás.
- Los tokens quedan en disco con los permisos del propio Codex; las carpetas deben crearse con modo `0700`.

## Preguntas abiertas

1. **Términos de uso.** Repartir carga entre varias cuentas de una misma persona (la suya y la del compañero) es un uso normal; rotar cuentas automáticamente para esquivar el límite de cuota puede ir contra los términos de OpenAI. Conviene que la elección sea siempre manual o por objetivo, sin «rotación automática al llegar al límite», hasta revisar los términos.
2. **Carpeta de configuración.** Una cuenta nueva parte sin `config.toml`; hay que decidir si se copia el de `~/.codex` (modelos, MCP) o si Quimera pasa todo por `-c`.
3. **Varias corridas a la vez.** Dos objetivos con cuentas distintas son seguros; dos con la misma cuenta ya comparten `auth.json`, igual que hoy.
4. **Windows.** La DACL de `auth.json` no hereda (ya documentado en `construir_solicitud_codex`); hay que probar `codex login` en una carpeta nueva.
5. **Otros agentes.** El mismo patrón sirve para Claude (`CLAUDE_CONFIG_DIR`) y agy; queda fuera de esta idea.

## Orden de trabajo sugerido (cuando se decida implementar)

1. Rust: almacén de cuentas, comandos y paso del `CODEX_HOME` al crear objetivos, con pruebas en directorios temporales (tarea de Codex, luna en bajo).
2. UI: servicio, panel de cuentas y selector en «Crear objetivo» (tarea de Gravity, neon medium).
3. Probar con dos cuentas reales sin lanzar misiones de pago: `codex login status` en cada una y una corrida mínima.
