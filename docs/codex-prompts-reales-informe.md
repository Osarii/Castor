# Prompts de la misión real

## Cambios

- El supervisor recibe objetivo, id, agente y `write_scope` de cada asignación. La clave de `instrucciones_por_agente` es el valor de `agent`, como lo consulta `mission_orchestration.rs`.
- El auditor recibe el esquema JSON exacto. Ambos prompts piden solo JSON.
- Supervisor y auditor extraen JSON directo, en cercas o tras prosa. La salida del sobre de Claude se obtiene con `claude_final_text`. Una respuesta inválida sigue causando error.
- El implementador recibe objetivo, asignación y alcance exacto, con órdenes de no editar fuera de alcance, no hacer commit y detenerse al terminar.

## Verificación

- `fiber-rs`: la prueba nueva de extracción pasa; `cargo clippy --all-targets -- -D warnings` pasa.
- `src-tauri`: `cargo test` y `cargo clippy --all-targets -- -D warnings` pasan.
- `fiber-rs`: `cargo test` ejecutó 57 pruebas: 52 pasan y 5 fallan por restricciones del entorno. La prueba del proveedor falla antes de invocar el doble por `CLAUDE_CACHE_UNAVAILABLE` (`getconf DARWIN_USER_CACHE_DIR` devuelve error de entrada/salida). Otras pruebas no pueden enlazar `127.0.0.1` o usar `sandbox-exec` (`Operation not permitted`). No se ejecutaron agentes reales.
