# Estado de Castor

Actualizado: 2026-11-19. Se revisa al abrir cada sesión. Máximo dos frentes en curso.

## Objetivo de "terminado"
Una misión real corre de punta a punta, con agentes reales (Claude Code, Codex, agy) y veredicto del auditor, dentro de la app Castor (Tauri), todo conectado y funcionando, en macOS y Windows.

Se comprueba así: desde la app se lanza una misión, se ven los eventos en vivo, el auditor emite PASS/REPAIR/BLOCK derivado de su salida real, queda evidencia en disco y la misión se puede cancelar. Sin Node en nada de lo empaquetado.

## En curso (máximo 2)
1. **Port de Fiber a Rust** (rama `fiber-rust`, `prototipo/fiber-rs`). Hecho: 4 tandas, 50 pruebas, clippy limpio. Falta la quinta tanda: `ProveedorMision` real, `EjecutorAgentes` con `ejecutar_mision_s0`, `LiveRunner` en hilos con cancelación real, código falso solo en pruebas. Detalle en `docs/fiber-rs-revision.md`.
2. **Integración en Tauri** (`prototipo/src-tauri`). No empezada; depende de cerrar el punto 1. Incluye reemplazar el puente Bun (`prototipo/puente`) y los scripts de servicio de macOS.

## Siguiente (en este orden)
- Recorrido mínimo de punta a punta en macOS con una misión simple.
- Repetir en Windows con `prototipo/puente-windows` (AppContainer para Codex y Claude, token restringido para agy). Instalar git en la PC para las pruebas.
- Medir memoria y CPU reales con una misión de prueba.
- Borrar el código Node/Bun viejo solo tras verificar la integración.

## Aparcado (no empezar hasta cerrar lo de arriba)
- Móvil y Supabase (ver memoria `castor-movil-supabase`).
- Aislamiento de carpetas para agy en modo token (idea: integridad Low + directorio etiquetado).
- SQLite detrás de `StateStore` (hoy JSON atómico).
- Cambios sin commit ajenos al port: `prototipo/.gitignore`, `bun.lock`, `package.json`, `vite.config.ts`, `supabase/cambios-05.sql`, `wrangler.jsonc`.
- Otras sesiones abiertas (cerrar-app-castor, empresario-v2, pulido-trabajos, castor-cierre): revisar qué dejaron y decidir si se cierran.

## Regla de cierre
Un frente se marca cerrado cuando alguien lo verifica ejecutando algo, no cuando un agente informa que terminó.
