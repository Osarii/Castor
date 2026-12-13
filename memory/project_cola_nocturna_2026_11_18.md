---
name: cola-nocturna-2026-11-18
description: Cola nocturna Codex/Gravity y fases 3-5 de Castor↔app; argon sin cuota, se usa flash-high; traspaso en notas
metadata:
  type: project
---

Objetivo de fondo del usuario: conectar el ecosistema Castor con la app (fases 3 bot, 4 Tauri, 5 e2e), sin la PC. Cola y scripts en `orchestor/docs/roadmap/cola-nocturna/` (rama claude/cola-nocturna-e8b220). Detalle: traspaso-cola-nocturna-2026-11-18.md en side-session-notes/local_5535f308-….

**Why:** el usuario solo vio mejoras sueltas y aclaró tarde que el fin era conectar todo a la app.
**How to apply:** `gemini-4-argon-high` sin cuota hasta ~2026-11-24; usar `gemini-3.8-flash-high` en agy. Gravity no tiene shell (sin --dangerously-skip-permissions): el script corre las pruebas y le devuelve errores. Revisar ramas gravity/* y gemini/f3-f5 antes de fusionar. Ver [[project_estado_2026_11_16_extractor_y_orca]].
