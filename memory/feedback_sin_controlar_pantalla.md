---
name: sin-controlar-pantalla
description: No usar computer-use para ver Quimera; entrar a los menús por el MCP/puente de UI de la app
metadata:
  type: feedback
---

Jared pidió (2026-12-03) que no le controle la pantalla (computer-use) para ver Quimera; hay que entrar al menú que se necesite ver mediante el MCP.

**Why:** le quita el control del Mac mientras trabaja.
**How to apply:** usar el puente de UI de la app (`prototipo/src-tauri/src/ui_bridge`, solo build debug con `CASTOR_UI_BRIDGE=1`; guía en `docs/tester-codex.md`) o el MCP de Castor/Quimera para navegar y capturar. Si el puente no está disponible, preguntar antes de tocar la pantalla. Relacionado: [[project-mcp-real-tercera-corrida-2026-11-25]].
