---
name: funciones-t3code-2026-11-26
description: "6 funciones estilo t3code unidas en integrado (PR 20 y 21, b449884); falta probar parte en la app"
metadata:
  node_type: memory
  type: project
  originSessionId: 4609c5d2-b644-490b-be4a-e18bc181beb7
  modified: 2026-11-26T16:28:31.960Z
---

2026-11-26: las 6 funciones inspiradas en t3code (preparación del worktree, avisos, consumo, subir rama/PR, notas en cola, secretos) están en `origin/integrado` (b449884): PR 20 la nuestra, PR 21 la rama Zephium de José Armando López. Docs en `docs/`.

Probado: suites de Rust, bun check/test, y por MCP en la app (notas, claves, Ajustes, vista de PR).
Sin probar: aprobación de preparación, avisos reales, consumo con datos, PR real, agentes reales, Windows.
Pendiente: borrar worktrees ~/Documents/Castor_t3_{prep,avisos,entrega}; panel de consumo vacío no dice «sin dato».
Secretos no herméticos (`docs/secretos.md`).

Más tarde el mismo día: PR 22 unió el diseño claro/oscuro global de José Armando (49ec5c3) en integrado (e479015); sin revisión visual ni Playwright. DesignMode.svelte quedó en 950 líneas exactas (sin margen). Resumen en PDF: ~/Documents/Castor_PF_mcp/castor-6-funciones.pdf (sin commit).
