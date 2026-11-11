# Pulido de unión

- Decisión autónoma: se aceptó `Cf-Connecting-Ip` solo si la escucha configurada es loopback; en su ausencia se usa el primer IP válido de `X-Forwarded-For`. En escucha pública se usa la dirección remota.
- Se convirtió el voseo visible de `desktop/ui/src` a español neutro. No se encontró voseo ni modismo regional en `infra/oracle/LEEME.md`.
- En Vite `/?ejemplo`, ventana 1280×800, se abrió Weir → misión → «Abrir detalle de codex» y apareció «Detalle del agente». No hizo falta corregir el botón ni agregar prueba para él.
- Los cuadros blancos eran el fondo de `EdgeLabel` de Svelte Flow, no marcadores. Se corrigió el estilo y se comprobó fondo transparente en el navegador.
- `bun test`: 26 pruebas aprobadas. `bun run build`: entrada JS 49,66 KB gzip; `UniverseCanvas` 61,70 KB y `ReadOnlyTerminal` 83,99 KB en chunks diferidos. `cargo clippy`: sin advertencias.
- Se cerró el servidor de desarrollo y el navegador al terminar. No se hizo push ni merge.

- `cargo fmt --check`: correcto. `cargo test --workspace`: 175 pruebas aprobadas en 9 suites.

PULIDO: TERMINADO
