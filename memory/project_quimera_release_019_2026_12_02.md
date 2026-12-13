---
name: quimera-release-019-2026-12-02
description: "0.1.9 publicada (flujo arreglado), arreglos auditor/Diseño en integrado, tarea 2 (logos + 0.1.10) pendiente"
metadata:
  node_type: memory
  type: project
  originSessionId: 2eb8e215-5d2b-424f-887e-1a3f41b7bcbb
  modified: 2026-12-02T21:08:23.593Z
---

2026-12-02: Quimera 0.1.9 publicada como Latest en Osarii/releases (latest.json con windows, darwin-aarch64 y darwin-x86_64). Falló la primera vez porque tauri-action tomaba `prototipo/movil-tauri` (agregada el 26-nov) como app; se arregló con un paso en `.github/workflows/lanzamiento.yml` que borra `movil-tauri/tauri.conf.json` solo en el runner (commit 18b8c2cd).

`integrado` está en 3a4e9dea: auditor por lotes (límite 40.000 chars por lote, máx 4 lotes; un archivo > límite sigue bloqueando) y Diseño con servidor estático Rust de solo lectura en 127.0.0.1 (hecho por Codex gpt-6.1-sol medium, verificado: bun 684, fiber 534, tauri 136). NO están en la 0.1.9; irán en la 0.1.10. Sin probar en la app real.

**Pendiente:** tarea 2 = cherry-pick de dbd441e8 y 075a8f73 (logos de osmar672) sobre integrado actualizado y lanzar 0.1.10, solo cuando el usuario diga que ya probó la 0.1.9. El worktree `Quimera_noche/correcciones` quedó atrasado: hacer `git fetch` y reset a origin/integrado antes. Borrador viejo «Castor v0.1.8» sigue en Osarii/releases.

**Why:** el flujo de lanzamiento y la rama integrado son la base de todo lo siguiente.
**How to apply:** el release usa `gh workflow run 428240369 -R Osarii/Castor --ref integrado -f version=X`; el flujo reutiliza borradores solo si los encuentra (hoy crea uno nuevo y deja el viejo vacío). Ver [[project_quimera_cadena_nocturna_2026_11_30]].
