---
name: estado-2026-12-13-migracion-mac-mini
description: Estado 2026-12-13 al migrar a la Mac mini nueva — todo subido a origin; ramas clave y qué NO viaja (leer primero en la Mac nueva)
metadata:
  node_type: memory
  type: project
  originSessionId: 4c6d09f3-a248-4424-af08-1556706abaa0
  modified: 2026-12-13T21:02:46.490Z
---

Jared compró una Mac mini (Apple Silicon) y sigue trabajando en Quimera allí. El 2026-12-13 se subió todo lo que existía solo en la Mac vieja (Intel). Repo: `github.com/Osarii/Castor`.

**Ramas clave en origin (valores reales al 2026-12-13):**
- `integrado` = **1f7db985** (antes 4edb0e38). Trae 71–81, los arreglos de `vite: command not found` en la revisión visual y «Volver a auditar» reutilizando el arranque fallido. Sustituye a los hashes de notas viejas (f3724bf3, 9fe0f64c, 851962b2).
- `claude/festive-northcutt-bdeaf4` = **3099ab81**, unida a `integrado` en 1f7db985 (unión sin cambios netos: integrado ya tenía esos cambios, más recientes, desde el rediseño de escritorio 5ee912c2). Sus tres commits: login con diagrama de agentes propio (sin Unicorn Studio), Hoy sin el límite de 8 filas ni «Ver todas», y la app «como de escritorio» (cursor default, selección de texto solo en lectura, sin rebote ni zoom por teclado). Pruebas ese día: bun 863 pass, svelte-check 0 errores.
- `claude/motor-instalacion`: subida pero SUPERADA, no unir. `integrado` ya trae `instalador-rs` más completo (encargo 70, con `proyecto.rs`); revisado el 2026-12-13, solo difieren 7 líneas menores.
- `gravity/funciones-largas`: subida, sin unir; hay que rehacerla sobre integrado.
- `claude/apps-e2e` (79 y 80) ya está contenida en `integrado`.

**Qué NO viaja con la memoria:** conversaciones, login y llavero (Codex, Gravity, cuentas; `ORCHESTOR_AGY_KEYCHAIN_CLI=1`), worktrees (se recrean desde las ramas), `node_modules`, la app debug abierta. Quedaron fuera a propósito `.claude/launch.json` y `informes/informe-quimera-2026-12-09.pdf`.

**Pendientes al retomar:** `gravity/funciones-largas` sigue sin unir y choca con integrado (el refactor de autonomia.rs y trazaEventos.ts hay que rehacerlo sobre integrado); reanudar Mini Tickets 3 desde `fase2-intento3.patch` (revisar si quedó en la Mac vieja en `~/Documents/Quimera_noche/respaldos/`, no está en git); presentación del martes 15 de diciembre (priorizar estabilidad y demo).

**Why:** que la instancia de la Mac nueva sepa en qué commit está cada cosa y qué debe reconstruir.
**How to apply:** al abrir, correr `git fetch` y `git log origin/integrado -1`; confirmar que sea 1f7db985 o posterior. Fiarse de este estado sobre los hashes de notas anteriores. Ver [[cola-71-78-2026-12-11]], [[presentacion-martes-2026-12-15]] y [[user-mac-apple-silicon]].
