# Integración del flujo de objetivos

Rama: `feat/conectar-flujo-castor`
Base: `castor-v0.0.2` (`d22897f` al abrir la rama)

## Qué se conectó

- El chat distingue entre solicitar continuar y autorizarlo. La acción requiere confirmación explícita en la interfaz y Tauri rechaza `continuar` si no recibe `confirmado: true`.
- Tauri valida que Fiber tenga una configuración real para el manifiesto de la siguiente tarea antes de quitar la pausa. La confirmación puede iniciar agentes y consumir cuota.
- El despacho de Fiber recibe el manifiesto exacto de la tarea. El almacén persistente se abre por operación y libera el bloqueo durante la misión, de modo que pausa y cancelación puedan actuar mientras corre.
- El trabajador autorizado se inicia solo después de confirmar. No se arranca automáticamente al abrir Castor. Una ejecución ambigua después de un reinicio queda bloqueada para revisión, sin repetición automática.
- Se añadieron pruebas de confirmación, recuperación, bloqueo, pausa y cancelación con ejecutores de prueba; no se ejecutaron agentes reales.
- El panel del chat muestra solo el objetivo vinculado explícitamente y explica cuándo todavía no hay uno asociado.
- Se modularizaron componentes grandes de Escucha, plantillas, proveedor real y autonomía. Los archivos Rust, Svelte, TypeScript, CSS y JavaScript revisados quedan bajo el límite de 950 líneas. También se quitaron contadores estáticos del menú.

## Qué no cubre

- `/search` todavía no tiene contrato/embeddings reales.
- El bot de reuniones y sus servicios externos quedan fuera de esta integración.
- No se aplicaron migraciones ni se desplegaron funciones en Supabase.
- No se validó una misión real con proveedores/agentes; se verificó el flujo con pruebas automatizadas.
- En Windows, un lock de misión huérfano falla cerrado y puede requerir recuperación manual.

## Verificación realizada

- `prototipo/fiber-rs`: `cargo test --locked` — 135 pruebas entre unitarias y de integración.
- `prototipo/src-tauri`: `cargo test --locked --lib` — 20 pruebas.
- `prototipo`: `bun test` — 168 pruebas; `bun --bun svelte-check --tsconfig ./tsconfig.json` — sin errores ni advertencias; `bun run lineas` — máximo 897 líneas; `bun run build` — correcto.
- Clippy con `-D clippy::correctness` termina correctamente. Siguen avisos no fatales de estilo en código existente.
- El build web avisa que el bundle principal supera 500 kB.

## Desarrollo y empaquetado

Desde `prototipo/`:

1. Copia `.env.example` a `.env.local` y configura `VITE_SUPABASE_URL` y `VITE_SUPABASE_ANON_KEY` para el proyecto correcto. No subas `.env.local` al repositorio.
2. Instala dependencias con `bun install`.
3. Ejecuta la app de desarrollo con `bun x tauri dev`.
4. Para generar el instalador Windows NSIS, ejecuta `bun x tauri build --bundles nsis`.

El instalador generado durante esta sesión quedó en `src-tauri/target/release/bundle/nsis/Castor_0.1.0_x64-setup.exe`. Es un artefacto local ignorado por Git; se debe regenerar en la Mac para un build de macOS.

## Diagnóstico de login pendiente

Durante la prueba posterior al instalador, el host del proyecto configurado en `.env.local` coincidió con el que sirve Vite y el endpoint de Auth respondió HTTP 200. Eso confirma conectividad básica, no que la contraseña sea válida ni que el usuario tenga autorización de Castor.

El login de escritorio exige que `perfiles.rol` sea exactamente `fde`. El código diferencia un error de Auth de un error de perfil, pero un `signInWithPassword` rechazado se presenta como “Correo o contraseña incorrectos”. En la siguiente prueba se debe revisar el evento de Auth correspondiente en Supabase y comprobar únicamente que existe el usuario y su rol en `perfiles`; nunca consultar ni compartir `encrypted_password`.

La contraseña se cambió manualmente por SQL en `auth.users`. Si Auth sigue rechazando el acceso, confirmar que la actualización afectó una fila del mismo proyecto y que el hash se generó con `crypt(..., gen_salt('bf'))`; la ruta recomendada para cambios futuros es el flujo/API de recuperación de Supabase.
