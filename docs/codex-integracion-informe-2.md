# Integración Fiber, informe 2

Rama `fiber-rust`, 2026-11-19. Sin push ni ejecución de agentes reales.

No se pudieron crear commits locales: `git add` falló al crear `.git/index.lock` con `Operation not permitted` por la restricción de escritura del sandbox sobre `.git`.

## Cambios

- El botón **Lanzar** crea la orden con la sesión FDE, invoca Tauri y sigue la corrida de Fiber. Publica `en_curso`, estado final y evidencia en `lanzamientos`; muestra el resultado en la pantalla. Al volver al detalle, retoma la publicación de una corrida activa.
- Tauri verifica el token con Supabase y comprueba rol FDE, asignación del trabajo y orden pendiente antes de tomarla de forma condicional. Genera un manifiesto para el trabajo desde `ORCHESTOR_MISSION_MANIFEST`, reemplaza el proyecto y objetivo, valida el manifiesto y comprueba el commit base. El ejecutor se crea por corrida, sin reiniciar Fiber.
- `fiber-rs` expone el arranque con manifiesto validado y un handle de parada del aceptador HTTP. El servicio Bun queda fuera del flujo del botón; sus archivos permanecen.
- `cambios-07.sql` permite a la sesión del FDE publicar el progreso si `cambios-06.sql` ya se aplicó. Si aún no se aplicó, la política está incorporada en `cambios-06.sql`.

## Verificación

- `cargo clippy --all-targets -- -D warnings`: pasa en `fiber-rs` y `src-tauri`.
- `cargo test` en `src-tauri`: 2 pruebas pasan.
- `cargo test` en `fiber-rs`: 52 pasan, 3 fallan por restricciones de este sandbox: no permite enlazar `127.0.0.1` ni ejecutar `sandbox-exec` (`Operation not permitted`).
- No se ejecutaron herramientas de Node ni una misión real; la configuración de agentes y Supabase no está disponible en este sandbox.
- No se comprobó la compilación de Svelte/TypeScript porque esa verificación usa herramientas de Node, excluidas por la instrucción del trabajo.

## Condiciones y límites

- Configurar `ORCHESTOR_SUPABASE_URL`, `ORCHESTOR_SUPABASE_ANON_KEY` y `ORCHESTOR_MISSION_MANIFEST` en el proceso Tauri, además de las variables de los tres agentes. Aplicar `cambios-07.sql` en la base que ya tenga `cambios-06.sql`.
- El manifiesto toma el repositorio y los archivos autorizados de la plantilla configurada. Cada trabajo recibe identificador y objetivo propios, pero no un repositorio propio; se acepta una sola corrida activa en esta instancia. La plantilla debe apuntar al repositorio correcto y a pruebas que no requieran Node.
- El seguimiento y la publicación ocurren mientras la app está abierta. Si se cierra durante la misión, la corrida local se interrumpe y puede quedar una fila `en_curso` sin evidencia final. La prueba real de los tres agentes en macOS y Windows sigue pendiente.
