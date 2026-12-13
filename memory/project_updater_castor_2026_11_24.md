---
name: updater-castor-2026-11-24
description: "Estado del updater y lanzamientos de Castor (0.1.3, 0.1.4) y del rediseño; falta probar actualización con 0.1.5"
metadata:
  node_type: memory
  type: project
  originSessionId: ae433645-63b7-4b16-a976-7c4a5a91fefa
  modified: 2026-11-24T15:06:37.693Z
---

Castor (Tauri 2 + Svelte 5, rama `claude/ui-logica`, worktree Castor_UI). Lanzamientos en Osarii/releases: 0.1.3 (clave Supabase corregida) y 0.1.4 (Latest, trae el aviso de actualización, montado en `App.svelte`). La 0.1.3 y anteriores NO muestran el aviso.

**Why:** el componente `Actualizacion.svelte` existía pero nadie lo montaba; la prueba del updater necesita una versión instalada con el aviso (0.1.4) y otra publicada más nueva (0.1.5).

**How to apply:** para probar: tener 0.1.4 en la PC (ya instalada, `lolol@100.69.82.115`, clave `~/.ssh/id_ed25519_pc`), publicar 0.1.5 con `gh workflow run lanzamiento.yml --repo Osarii/Castor --ref claude/ui-logica -f version=0.1.5` (solo con OK del usuario para push/lanzar). Antes revisar el rediseño en pantalla. El usuario decidió que el diseño y la UX los hace Claude (sesión Opus 5.5 `diseno-ux-castor`); las sesiones hijas ya acumulan commits sin push en la rama. Pendiente: botón «Entrar como FDE» sin estilo en el login. Ver [[project_rediseno_ui_castor_2026_11_22]].
