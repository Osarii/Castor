---
name: feedback-no-romper
description: todo encargo a Codex/Gravity debe incluir «no romper lo que ya funciona» y la revisión debe comprobar que no bajen las pruebas
metadata:
  type: feedback
---
Jared (2026-12-09): «que no rompan nada de lo que ya funciona por favor».
**Why:** Quimera acumula muchos encargos sin commit (13–30) y cada uno toca el motor; teme regresiones.
**How to apply:** cada brief lleva una sección «No romper nada de lo que ya funciona» (cambios mínimos y aditivos, no tocar contratos ni formatos guardados, no borrar ni debilitar pruebas, el conteo de pruebas no baja). Al revisar: correr toda la verificación fuera del sandbox, comparar conteos con el encargo anterior y revisar el diff de archivos núcleo. Ver [[auditoria-motor-2026-12-08]].
