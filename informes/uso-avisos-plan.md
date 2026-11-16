# Plan: uso y avisos

## Lo que existe
Fiber ya extrae uso de las salidas JSON de Claude, Codex y Antigravity en `providers.rs`; cada `InvocationReceipt` conserva proveedor, rol, fecha, tokens y costo informado, y `LiveRunner` lo persiste en `evidence/<id>.json`. El servidor Node legado tiene pruebas de extracción (`server/provider-usage.test.mjs`) y suma por rol (`server/uso-por-rol.mjs`); `tests/ahorro-max-tokens.test.mjs` comprueba el tope de misión. La app Tauri usa Fiber directamente, y Svelte ya tiene navegación y estilos discretos. El scheduler conoce `AWAITING_APPROVAL` y `BLOCKED`.

## Lo que falta y alcance
Un lector Rust de recibos con sumas por misión, rol, día y semana, sin inferir costo, cuota ni reinicio; CLI `fiber uso` y vista de solo lectura. Se leerá la evidencia existente, sin otra base ni proveedor. Para compuertas, detectar transiciones a espera humana y pasar un aviso por una interfaz comprobable; notificación local de macOS y webhook optativo con datos mínimos. La URL del webhook vendrá del entorno. Los avisos se activarán en la app de escritorio al observar eventos pertinentes; la CLI no necesita notificaciones.

## Archivos previstos
`fiber/src/uso.rs`, `fiber/src/avisos.rs`, `fiber/src/lib.rs`, `fiber/src/bin/fiber.rs`; `desktop/src-tauri/src/lib.rs`, `desktop/ui/src/App.svelte` y un componente pequeño de uso; `docs/uso-y-cuotas.md`, `docs/avisos-compuertas.md`, e informe final. Pruebas unitarias Rust en los módulos nuevos. Revisar el punto de emisión de eventos antes de conectar avisos. No se consultarán paneles ni APIs de pago.
