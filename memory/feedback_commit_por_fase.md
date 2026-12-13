---
name: feedback-commit-por-fase
description: "Jared quiere un commit por cada encargo/fase, no un commit único con varios"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 2eddd752-f8b6-4c8b-b5db-41c9750782f6
  modified: 2026-12-10T23:13:16.405Z
---

Cada fase (cada encargo de Gravity/Codex) va en su propio commit, aunque se pidan juntos.

**Why:** Jared lo pidió el 2026-12-10 al ver que los encargos 51 y 52 de Conversar iban a salir en un solo commit ("cada fase un commit").

**How to apply:** al orquestar varios encargos seguidos, guardar el `git diff` (y la lista de archivos nuevos) al terminar cada uno para poder separar; commit con el número de encargo en el título. Ver [[feedback-commits-cuenta]].
