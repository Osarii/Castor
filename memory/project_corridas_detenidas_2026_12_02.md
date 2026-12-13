---
name: project-corridas-detenidas-2026-12-02
description: "Rama motor/reanudar-corridas (abf5fade, con push) con silencio, despertar, Reanudar/Cancelar y título+detalle al agente; sin probar en la app ni unir a integrado"
metadata:
  node_type: memory
  type: project
  originSessionId: 70cd0e0b-5ef2-499e-b5aa-78c9fc9aa87c
  modified: 2026-12-03T02:49:56.668Z
---

Rama `motor/reanudar-corridas` (commit `abf5fade`, subida a Osarii/Castor el 2026-12-02, desde `origin/integrado` 3a4e9dea). Hecha por Codex en 2 rondas (briefs en ~/Documents/Quimera_noche/briefs/reanudar*.md), verificada por mí fuera del sandbox: bun 693, check 0 errores, fiber-rs y src-tauri en verde.

Qué trae: (1) detector de silencio, 20 min sin salida, configurable, descuenta la suspensión, tarea queda Parcial sin reintento; (2) aviso al despertar de la Mac que solo avisa, no mata; (3) aviso «parece detenida» con Reanudar/Cancelar en Chat y Fases; (4) el agente recibe nombre + detalles del objetivo (antes solo el detalle: por eso DropZone/airpods salió como panadería «Miga»).

**Why:** al cerrar la tapa el agente codex NO muere, se congela y al despertar se recupera solo; el riesgo real era matar corridas sanas. La corrida de DropZone terminó bloqueada por AUDIT_DIFF_TRUNCADO (arreglado en integrado, no está en la 0.1.9).

**How to apply:** NO probado visualmente (el usuario lo dejó así por pereza el 2026-12-02) ni unido a integrado. Para verlo en la app: una tarea solo aparece en Trabajo si algún chat de proyecto (localStorage del webview) la enlaza, así que inyectar un objetivo en objetivos.json no basta; hay que crear la tarea desde la UI y luego cambiarla a estado con motivo `SILENCIO: … [desde_ms=…]`. Dev: `ORCHESTOR_DATA_DIR=<carpeta> bun x tauri dev` en prototipo/ (puerto 5199, no usar pkill vite amplio). Pendiente aparte: probar la 0.1.9, integrar logos de osmar672 (dbd441e8, 075a8f73) y lanzar 0.1.10 (ver [[project-quimera-release-019-2026-12-02]]).
