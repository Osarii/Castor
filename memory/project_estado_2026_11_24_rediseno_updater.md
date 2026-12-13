---
name: estado-2026-11-24-rediseno-updater
description: "Estado del rediseño de Castor_UI, seguridad integrada y updater al 2026-11-24; qué falta y qué no se verificó"
metadata:
  node_type: memory
  type: project
  originSessionId: 3195dfb2-9f02-413d-96c7-3ee76ce20501
  modified: 2026-11-24T14:23:33.720Z
---

Rama `claude/ui-logica` (worktree /Users/osariii/Documents/Castor_UI), sin push. Tiene la paleta Medianoche, el shell nuevo, las ramas de seguridad (ISO y mini-proyecto) y el updater con la llave pública puesta. Los 5 secretos del updater ya están en GitHub (Osarii/Castor); `Osarii/releases` es público.

**Why:** el dueño no entendía la interfaz y pidió que parezca una APP; Claude solo orquesta, Codex y Gravity escriben la UI.

**How to apply:** pendientes: limpiar el Chat (formulario de contexto, «Avance del objetivo» y aviso duplicados), pestañas en la barra de título, estilos lima en `src/movil/**`, renombrar `cambios-10-iso.sql`, unificar los dos documentos de seguridad, push y primera versión firmada del updater. Sin verificar: `fiber-rs`, `src-tauri` y el SQL contra Supabase. Sesión de continuación: [[estado-2026-11-16-extractor-y-orca]] no aplica; ver la sesión castor-rediseno-3. Página de pruebas con datos «Maqueta» en `prototipo/maqueta/`, sin commitear.
