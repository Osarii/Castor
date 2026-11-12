# Informe — motor de plantillas

Fiber carga ZIPs de plantillas de hasta 800 entradas, 16 MiB comprimidos y 16 MiB descomprimidos. Conserva rutas relativas seguras, rechazo de zip-slip, tamaños declarados inconsistentes y compresión desproporcionada (máximo 1000:1), además de rechazar archivos inseguros.

Los binarios permitidos (`png`, `jpg`, `jpeg`, `ico`, `woff2`) se copian byte a byte, sin escapes ni sustitución de marcadores. Al cargar se omiten sin error `node_modules` y los lockfiles `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock` y `bun.lockb`. Los valores siguen limitados a 80 caracteres y las listas a 20 elementos; declaraciones heredadas mayores se limitan efectivamente a 80 para no invalidar plantillas previas.

El formato histórico de misión `{ "template": { "path", "output" } }` permanece operativo para ZIPs sin `salida`: escribe `index.html` en `output`. Las plantillas con `salida` conservan la escritura multiarchivo. Se corrigió el renderizado para no intentar escapar archivos textuales sin marcadores, como `LICENSE-ATRIBUCION.md`.

Pruebas añadidas:

- ZIP en memoria de 800 entradas.
- Activo binario con bytes no UTF-8 preservado exactamente en la salida.
- Omisión de lockfiles y `node_modules`.

Comprobaciones ejecutadas:

- `cargo fmt --check -p fiber`: correcto.
- `cargo clippy -p fiber --all-targets`: correcto.
- Pruebas unitarias de `templates`: correctas (incluida `tailadmin-panel.zip`).
- La prueba de misión heredada supera la carga y renderizado de plantilla; no concluye verde en este entorno porque `sandbox-exec` falla al aplicar el perfil de pruebas con `Operation not permitted` (canario de sandbox, código 71).
- `cargo test -p fiber` completo no pudo concluir en la sesión: el entorno corta ejecuciones de terminal a los 30 segundos y el proceso en segundo plano no se conserva. No se marca como verde.
- `bun test`: no verde; faltan `svelte/compiler` en dos pruebas. Resultado: 51 pasan y 2 fallan. No se modificaron dependencias.

No se invocaron proveedores ni Node en el motor. Windows no fue probado.
