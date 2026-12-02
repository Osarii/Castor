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

## Continuación: arranque de libignition

Los informes locales `sh-2026-12-01-223109.ips` y
`sleep-2026-12-01-223100.ips` registran `SIGABRT`, namespace `0x23`, código 2,
antes de producir salida. `0x23` corresponde a `OS_REASON_LIBIGNITION` en
`bsd/sys/reason.h` de XNU. La evidencia apunta al arranque del proceso,
no a once fallos independientes de cancelación, entorno o preparación.

El perfil de Apple instalado en
`/System/Library/Sandbox/Profiles/dyld-support.sb` explica que libignition
necesita abrir `/` para usarlo como raíz de `openat(2)`, además de consultar
los directorios intermedios de Cryptex. La lista positiva los denegaba;
agregar únicamente el destino físico de `OS` no cubría este requisito.

Se permite lectura del directorio raíz **literal** y de los antecesores de
las dos rutas de Cryptex OS. Esto permite consultar esos directorios (incluidos
sus nombres de entradas), sin conceder lectura de sus subárboles ni escritura.
Se conservan las denegaciones de secretos, sesiones ajenas y red. No se copió
código externo, ni se agregaron dependencias o tareas al arranque.

La nueva regresión exige el permiso de arranque en los cuatro modos y rechaza
permisos de lectura/escritura de subárboles completos de raíz, System o Preboot.
Las dos pruebas reales de privacidad también abren `/` explícitamente y
conservan todas sus comprobaciones de bloqueo.

Verificación de esta continuación:

- `bun test src`: 652 correctas, ninguna falla.
- `bun run check`: ningún error ni advertencia; límite de líneas correcto.
- `bun run build`: correcto.
- `cargo test --offline --manifest-path prototipo/fiber-rs/Cargo.toml perfil_`:
  6 correctas, 1 ignorada preexistente.
- `cargo test --offline --no-fail-fast --manifest-path prototipo/fiber-rs/Cargo.toml`:
  biblioteca con 407 correctas, 14 fallidas y 2 ignoradas preexistentes;
  además pasan las 72 pruebas de los otros binarios e integraciones.
  Los once casos Seatbelt fallan con código 71 y `sandbox_apply: Operation
  not permitted`. Los otros tres (API, puente MCP y canario del proveedor)
  fallan al abrir listeners locales. Se repitió el caso API por separado:
  persiste `API_BIND_FAILED` al enlazar `127.0.0.1:0`.

Limitación: esta sesión impide aplicar incluso `(version 1)(allow default)`
con `sandbox-exec` (código 71, `sandbox_apply: Operation not permitted`).
Por eso todavía hay que confirmar el arreglo con las pruebas reales en una
terminal que permita Seatbelt. No se sustituyeron por simulaciones ni se
habilitó ejecución sin aislamiento. No se verificaron Windows, Android ni Tauri.
