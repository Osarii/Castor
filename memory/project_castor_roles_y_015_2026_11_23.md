---
name: castor-roles-y-015-2026-11-23
description: "Estado al 2026-11-23 noche: roles de agentes, 0.1.5 publicada, eliminar con clic derecho, prueba de empanadas en curso"
metadata:
  node_type: memory
  type: project
  originSessionId: 96f40589-c5fe-470e-bd28-a496d3767a82
  modified: 2026-11-24T05:52:35.847Z
---

Repo /Users/osariii/Documents/Castor_UI, rama claude/ui-logica.

- Hecho y publicado (0.1.5, push hasta a7c7be8): cualquier agente (claude, codex, antigravity) en cualquier rol; elección en Nueva tarea › Opciones avanzadas; explorador de carpetas; «Preparar carpeta» (git init + README si está vacía); comprobación básica si no hay pruebas.
- Commits locales SIN push después de 0.1.5: 15f084c eliminar proyectos/tareas con clic derecho (servidor DELETE /proyectos/{id}, Fiber acción eliminar); 8c9587a el actualizador ya no muestra error en dev ni en Mac Intel; 59f1823 el motor encuentra solo los binarios de los agentes y ~/.codex (antes fallaba con CONFIG_AGENTE_FALTANTE desde la app).
- Pendiente: llevar la tarea de empanadas a VERIFIED desde la app (ver [[tarea-prueba-empanadas]]). Flujo actual: botón de la tarjeta Fase 1 autoriza; luego el «Continuar fase 1» de arriba despacha. Unificar esos dos botones en uno.
- 0.1.5 no tiene build para Mac Intel; la prueba de actualización 0.1.4→0.1.5 va en la PC (SSH por Tailscale 100.69.82.115, ver [[user_pc_gpu]]); no se confirmó aún que salga el aviso.
- App de desarrollo: `PATH="$HOME/.bun/bin:$PATH" ORCHESTOR_AGY_KEYCHAIN_CLI=1 ./node_modules/.bin/tauri dev` en prototipo/. agy necesita ORCHESTOR_AGY_KEYCHAIN_CLI=1.
