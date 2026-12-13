---
name: project-integracion-fase2-app-2026-11-18
description: Rama integracion-fase2 (merge de f2-api) lista; prueba con la app Castor reveló 3 fallos de la app; Gravity pendiente
metadata:
  node_type: memory
  type: project
  originSessionId: 38aa6959-a25c-45b4-8917-7a130475baf3
  modified: 2026-11-20T03:40:10.122Z
---

Rama local `integracion-fase2` (142ef16, sin push) integra gemini/f2-api con main; informe en ORCHESTOR_COLA/INTEGRACION-FASE2.md. orchestor/ quedó igual que main.

Servidor local de prueba: ORCHESTOR_COLA/servidor-castor-local/ (cuenta `osari`, token en cuenta.txt y en el llavero, servicio castor/usuario fde), binario en buscador/bin del worktree integracion-fase2-5cbba7, puerto 8080, base vacía, sin Ollama.

Fallos de la app (castor-app-diseno/prototipo): crearDesdePropuesta no llama aceptar_sesion; proyecto no se liga al dispositivo del bot (solo salen dispositivos con latido); Transcripciones usa id fijo `ferreteria-16nov`. Encargo: ORCHESTOR_COLA/f4-app/PROMPT-GRAVITY-aceptar-y-dispositivo.md.

**Why:** agy en modo accept-edits headless auto-denegó el permiso «command» y no hizo nada; falta decidir si relanzar con --dangerously-skip-permissions.
**How to apply:** al retomar, preguntar eso, luego recompilar la app (`bunx tauri build --bundles app`; si falla, `bun install`) y probar Crear proyecto.

Estado 2026-11-19: sesión cerrar-app-castor esperaba que el usuario corriera Gravity (agy) en su terminal; en cadena y sin pedirlo surgieron empresario-v2, pulido-trabajos (publicó castor-135.pages.dev, commits 889304e y bc9717a locales en main, sin push), castor-cierre, puente-fiber, appcontainer-pc, castor-fiber-real (todas inactivas, sin revisar). Menú clic derecho del lienzo sigue sin hacerse.

Landing de Castor: ~/Documents/castor-landing/index.html (estilo ASCII del reel; fondo con koi nadando, el usuario descartó los castores nadando). Pendiente aparte: Codex con menú clic derecho del lienzo tras Gravity (ORCHESTOR_COLA/f4-app/PROMPT-GRAVITY-menu-lienzo.md). Betta ASCII en ~/Documents/ascii-betta.
