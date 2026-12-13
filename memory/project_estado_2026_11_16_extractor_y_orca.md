---
name: estado-2026-11-16-extractor-y-orca
description: Cierre 2026-11-16: extractor v4 (3/3 contradicciones), Gravity limpiando carpetas, Codex haciendo uso/cuotas y avisos en compuertas inspirado en Orca
metadata:
  type: project
---

- Extractor de requisitos con contradicciones: prompt v4 listo (`~/Documents/weir-reuniones/extractor/prompt_requisitos.md`); ferretería 3/3, panadería 3/3 sin falsos positivos, texto real El Obrero sin invenciones. Falta una reunión real de requisitos (el usuario no tiene). Traspaso en la carpeta de notas de la sesión side-session-notes/local_8bebd567…
- .sp (Style Packs) DESCARTADO; ESTADO.md llega solo a 2026-11-11 y está desactualizado ([[sp-prueba-y-fable-motor]]).
- Lanzados en segundo plano (2026-11-16 ~13:50): Gravity (`agy --dangerously-skip-permissions`, el usuario eligió esa opción) hace inventario/plan de limpieza de las ~100 carpetas ORCHESTOR_* y añade sección a ESTADO.md (informes en ORCHESTOR_F8/informes/limpieza-*; solo análisis, borrados los decide el usuario); Codex (`-s workspace-write`, worktree `orchestor/.claude/worktrees/weir-uso-avisos`, rama `claude/weir-uso-avisos` desde main f1281fb) implementa «uso y cuotas» y «aviso en compuertas» inspirados en Orca (stablyai/orca, MIT). Prompt: ORCHESTOR_F8/prompts-orca/. Al terminar: revisar informes, auditar con pruebas; sin merge ni push.
- El clasificador de Claude Code bloqueó `codex exec -s danger-full-access`; `workspace-write` pasó.
- Pendientes del curso (entrega 2026-12-16): propuesta de 11 puntos sin escribir, pregunta al docente sobre «aplicación en línea», merges/push pendientes. El usuario estaba desanimado hoy: no empujar trabajo de lógica pesado sin que lo pida.
