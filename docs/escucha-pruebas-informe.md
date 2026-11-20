# Pruebas de Escucha (Rust)

Fecha: 2026-11-20.

Se auditó `escucha.rs`. La clave conserva 64 caracteres hexadecimales generados mediante dos UUID v4 y el hash SHA-256; el recorte al verificarla ahora coincide con `btrim` de PostgreSQL (solo espacios ASCII). Se añadieron vectores conocidos y una comprobación de claves distintas.

Se reforzó el análisis de adjuntos: PNG exige chunks completos, IDAT e IEND; JPEG exige un marcador SOF acotado y cierre; WebP comprueba los tamaños RIFF y del primer chunk. Se conserva el máximo de tres archivos, 3 MiB sumados, 4096 × 4096 y 64 MiB estimados, así como UTF-8 sin NUL y validación de MIME. Se agregaron pruebas de truncamiento y MIME incorrecto, y PNG, JPEG y WebP reales de 1×1. La propuesta de misión ya validaba UUID, longitud y campos obligatorios; se mantuvo.

**Límite:** este módulo inspecciona estructuras y dimensiones, pero no decodifica imágenes ni verifica CRC, datos comprimidos o todos los chunks. Una imagen con cabecera plausible y datos corruptos aún puede pasar; por ello no se puede afirmar protección completa contra bombas de descompresión. Resolverlo requiere un decodificador con límites, fuera del alcance de archivos autorizado.

No se probó la ventana gráfica, Supabase ni misiones Fiber. `bun test` quedó bloqueado por dependencias ausentes (`@supabase/supabase-js`, `@tauri-apps/api/core`); `bunx --bun svelte-check --tsconfig ./tsconfig.json` falló con EPERM al leer la caché global de Bun.

`cargo test --lib --offline`: 17 pruebas aprobadas, incluidas las 13 previas.
`cargo clippy --offline --all-targets -- -D warnings`: sin advertencias.
