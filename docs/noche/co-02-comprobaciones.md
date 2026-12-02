# Comprobaciones tras co-02 · 2026-12-01

Se continuó el arreglo parcial de `fiber-rs/src/isolation/privado.rs`.
La lista positiva de lectura incluía `/System/Cryptexes`, pero no resolvía
su hijo `OS`, un enlace a `/System/Volumes/Preboot/Cryptexes/OS`. Permitir
el padre lógico no autoriza la lectura de ese destino físico, que contiene
la caché compartida de dyld. Esto explica una causa posible de los procesos
que abortaban con código `-1` antes de producir salida.

El perfil ahora incluye explícitamente `OS` y reutiliza la canonicalización
existente. Solo concede lectura de ese directorio; no permite escribir allí
ni leer todo Preboot. No agrega dependencias, recorridos ni tareas al arranque.
La regresión comprueba ese permiso y la ausencia de permisos amplios o de
escritura en los cuatro modos. Las pruebas de ejecución real se conservan.

Verificación:

- `bun test src`: 652 pasan, ninguna falla.
- `bun run check`: sin errores ni advertencias; ningún archivo supera 950 líneas.
- `bun run build`: correcto.
- `cargo test --offline --manifest-path prototipo/fiber-rs/Cargo.toml perfil_`:
  5 pruebas correctas, incluida la regresión final; 1 ignorada preexistente.
- `cargo test --offline --manifest-path prototipo/fiber-rs/Cargo.toml`:
  biblioteca con 406 pruebas correctas, 14 fallidas y 2 ignoradas preexistentes.
  Once fallos corresponden a los casos Seatbelt del encargo: aquí
  `sandbox-exec` devuelve código 71 y `sandbox_apply: Operation not permitted`.
  Los otros tres son API, puente MCP y canario del proveedor: esta sesión
  también impide abrir el listener local (`Operation not permitted`).

Pendiente: confirmar la ejecución real en una terminal de macOS que permita
aplicar Seatbelt y abrir listeners locales. Esta sesión restringida no permite
confirmar que el permiso de Cryptex resuelva por completo los once fallos
originales. No se desactivaron pruebas ni se agregó ejecución sin aislamiento.
No se verificaron Windows, Android ni el crate de Tauri.
