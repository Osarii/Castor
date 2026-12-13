---
name: feedback-sin-node
description: Regla principal del usuario: nada de Node en nada (producto, herramientas de prueba, puentes); decir 2026-11-25
metadata:
  type: feedback
---

El usuario repitió (2026-11-25) que la regla principal es **nada de Node**. Vale para el producto y también para herramientas de prueba y puentes de UI.

**Why:** quiere Rust + Svelte livianos, sin runtime de JavaScript en el flujo ([[project-weir-rust-svelte]]).
**How to apply:** no usar npm/npx/node ni Playwright (corre sobre Node) para probar; el puente de UI es Rust dentro de Tauri (ui_bridge) y las herramientas van por castor-mcp (Rust). Antes de `bun install` o cualquier cosa del front, preguntar si bun cuenta como Node (el front actual usa `bun --bun vite`; bun no es Node pero es otro runtime JS). No añadir dependencias JS a prompts de agentes.

Aclaración 2026-11-25: bun SÍ está permitido; Node/npm/Playwright no.
