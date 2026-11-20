# Informe: pruebas aisladas y canario

`correr_pruebas` crea `.fiber-tmp` dentro del candidato y fija `TMPDIR` a esa ruta. La huella solo incluye archivos rastreados y copiados, por lo que excluye `.fiber-tmp`, `target` y `Cargo.lock` generado.

Antes de las pruebas, una sonda `/bin/sh` usa la misma solicitud de aislamiento. Comprueba lectura del worktree, escritura temporal, denegación de escritura fuera del candidato y denegación de red. También verifica que no quedó el archivo exterior. Un fallo devuelve `TEST_SANDBOX_CANARY_FAILED` y la misión termina `FAILED` con `TESTS_EXEC_FAILED`. La salida de `cargo test` ya no necesita el marcador; su éxito depende de `exit_code` y el conteo se sigue extrayendo de su salida.

El perfil macOS actual permite lectura general (`allow default`), así que no exige denegación de lectura de credenciales. La red se comprueba con un oyente local del proceso padre y la marca `NET_TRIED`, sin depender de Internet ni de mensajes de error de `nc`.

Verificación: el test del candidato con doctest real pasó y el caso con test fallido devolvió `ok=false`. El test simulado de perfil laxo comprueba el error. La prueba real de Seatbelt quedó ignorada porque este entorno rechaza `sandbox-exec` con `sandbox_apply: Operation not permitted`; debe ejecutarse fuera de este sandbox para confirmar los perfiles estricto y laxo. `cargo clippy --all-targets -- -D warnings` pasó en `fiber-rs` y `src-tauri`; `cargo test` pasó en `src-tauri`.

Corrección: el falso orquestado responde a la sonda, la prueba Seatbelt usa rutas canonicalizadas y la sonda captura el error de red en memoria para reconocer la denegación sin escribir en el temporal.
