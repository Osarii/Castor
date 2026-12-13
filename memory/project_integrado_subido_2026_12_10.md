---
name: integrado-subido-2026-12-10
description: "2026-12-10 — encargos 35–45 subidos a origin/integrado 39b0d5d7, verificados; registro en prototipo/docs/registro-2026-12-10.md; pendientes de prueba en la app"
metadata:
  type: project
---
**10:50, 2026-12-10:** `origin/integrado` = 39b0d5d7. Lleva el merge ed190872 (rama `claude/rediseno-escritorio-63e16e` @ 33e730f0 con los encargos 35–45) y el registro del día en `prototipo/docs/registro-2026-12-10.md`. La unión se hizo en el worktree `~/Documents/Quimera_noche/union-2026-12-10` (rama `quimera/union-2026-12-10`). Los conflictos salieron porque integrado ya tenía 13–34 en otros commits; se resolvieron con base = respaldo `35-00-antes`.
- Verificación de la unión, fuera del sandbox: bun 1024/0, check 0/0, líneas OK, fiber 611/0, src-tauri 201 + el fallo preexistente. La prueba `ejecutor_simulado_claude_codex_y_gravity_usan_instalados_sin_tocar_auditor` falla a veces con la suite completa (inestable; sola pasa).
- Pendientes: probar en la app Nuevo proyecto (pide el nombre, recomienda React si hay animaciones, selector de stack), compilar una release nueva y vigilar los fallos de pintado (el 45 no los reprodujo), probar «Comprobar» de Antigravity con la sesión real, decidir el brief 38.
- Disco: se limpiaron cachés y quedaron ~144 GB libres; se conservan `target-verif`, `target-dev-embebido` y `target-rediseno`.
Ver [[agy-llavero-sandbox-2026-12-10]] y [[feedback-no-romper]].
- **10:46:** release nueva compilada desde integrado 39b0d5d7 en `~/Documents/Quimera_noche/target-integrado/release/bundle/macos/Quimera.app` (sin artefactos del updater; el binario no trae el modo de prueba). La release vieja (`target-rediseno`) seguía abierta; Jared tiene que cerrarla él para abrir la nueva (single-instance). Con el 42 el llavero de agy ya no depende de la variable de entorno.
- **10:50:** la release nueva (target-integrado) quedó abierta con `ORCHESTOR_AGY_KEYCHAIN_CLI=1` (pid 15773); la vieja ya estaba cerrada.
- **11:10:** encargo 46 (barra animada con el motor de movimiento + gráfica de consumo nueva) verificado (bun 1029/0) y en integrado 8b35c1af. Lanzamiento 0.1.12: `gh workflow run` daba HTTP 500 seis veces; se disparó subiendo el tag `v0.1.12` (el flujo también corre con `push: tags v0.1.*`). Run 48601086999 en Osarii/Castor (~25 min). Falta confirmar que quede Latest en Osarii/releases con Windows y las dos Mac.

## Traspaso del lanzamiento 0.1.12 (11:25) — a la sesión «Lanzamiento Quimera 0.1.12»
Reparto decidido por Jared: Windows por GitHub (run 48601086999, borrador «Quimera v0.1.12» en Osarii/releases ya creado), Mac en su Mac Intel.
- Mac Intel listo y firmado: `~/Documents/Quimera_noche/target-integrado/x86_64-apple-darwin/release/bundle/macos/Quimera.app.tar.gz` + `.sig`.
- Apple Silicon: compilándose en la sesión anterior; queda en `…/aarch64-apple-darwin/release/bundle/macos/Quimera.app.tar.gz`. La firma automática falla (la llave tiene contraseña); Jared firma en su terminal: `~/.bun/bin/bun --bun tauri signer sign -f ~/.tauri/castor.key <tar.gz>`. Claude nunca escribe la contraseña.
- Pasos: (1) informar cómo va «Compilar (Windows x64)»; (2) cuando Windows termine bien, `gh run cancel 48601086999 -R Osarii/Castor` para no correr las Mac de GitHub; (3) subir los dos paquetes de Mac con nombres distintos (`Quimera_x64.app.tar.gz`, `Quimera_aarch64.app.tar.gz`) y sus `.sig` al borrador; (4) bajar el `latest.json` del borrador, agregar `darwin-x86_64` y `darwin-aarch64` (signature = contenido del .sig, url = descarga del asset), resubir con `--clobber`; (5) con OK de Jared, `gh release edit v0.1.12 -R Osarii/releases --draft=false --latest` y confirmar. Apple Silicon no se pudo probar en un chip M.
- **12:35 — 0.1.12 publicada como Latest en Osarii/releases** (18:29 UTC). Las Mac de GitHub SÍ compilaron esta vez (Intel 28 min, Apple Silicon 14 min) y el flujo publicó solo; latest.json con Windows + darwin-x86_64 + darwin-aarch64, firmas = .sig. Borrador duplicado borrado. Sin probar: actualizar desde una 0.1.11 real y abrir en chip M. Texto pendiente en la app: «No se completó porque misión cancelada por el operador» está mal redactado.
