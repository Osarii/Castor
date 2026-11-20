# CLI de misión Fiber

Se agregó `fiber-rs mision <ruta-manifiesto>` para ejecutar una misión local sin UI ni Supabase. Valida el manifiesto, compara `base_commit` con HEAD y construye el ejecutor con el mismo preflight y aislamiento nativo que usa Tauri. Emite eventos JSON en stdout y guarda la evidencia en `ORCHESTOR_DATA_DIR/evidence` (por defecto `.data/evidence`). Solo devuelve 0 cuando el veredicto es PASS y el estado VERIFIED.

Verificación: la prueba focalizada pasó y `cargo clippy --all-targets -- -D warnings` pasó. `cargo test` compiló y pasó 52 pruebas; fallaron tres pruebas existentes que requieren enlace loopback o `sandbox-exec`, ambos denegados por este sandbox. No se ejecutaron agentes reales.
