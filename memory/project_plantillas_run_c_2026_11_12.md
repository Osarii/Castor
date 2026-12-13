---
name: project-plantillas-run-c-2026-11-12
description: "Estado 2026-11-12 noche: 3 plantillas VERIFIED en Runs reales, Run C con Castor hecho (FAILED por presupuesto 6 vs 7), main avanzado sin push"
metadata:
  node_type: memory
  type: project
---

2026-11-12: las 3 plantillas «tal cual» (ai-saas, ecommerce, TailAdmin; modo repo del motor, `{{@sep}}`, auditor ve campos_en) pasaron Runs reales (VERIFIED). Todo en `main` (ORCHESTOR_MVP_INTEGRATION_ANCHOR) por fast-forward, **sin push**. Zips en ~/Documents/ORCHESTOR_PLANTILLAS_ZIP (se regeneran con orchestor/docs/plantillas/tal-cual/construir.py; salida oculta src/.panel para que node --test no recoja sus tests).
Run C hecho (run 49a49759): Castor SÍ se consultó vía Rust (ERR_REQUIRE_ESM, puntaje 10.5, 5.5 s), reparó con guía; FAILED solo por MISSION_BUDGET_EXHAUSTED (manifiesto con 6 invocaciones; hacen falta 7 con 2 reparaciones). Repetir con 7 para VERIFIED. Defecto: detalle/UI muestra castor.consultado=false e invocaciones=0.
Cuelgue de lanzar_mision era SHA-256 de claude/agy sin optimizar en dev (arreglado en Cargo.toml, no el package.json).
**How to apply:** notas completas en side-session-notes/local_7779d636-b270-4acf-971d-1e741f005395/informe-plantillas-tal-cual.md y run-c/. Pendientes: repetir Run C con presupuesto 7, arreglar el mapeo de castor en detalle_from_run_evidence, decidir push, Windows sin probar, pendientes de la PC de ESTADO.md. Ver [[project_plantillas_motor_2026_11_12]].
