---
name: quimera-estado-2026-11-30
description: "Estado de Quimera al 2026-11-30 ~16:30 — p43–p49 unidos en final, sin push; pendientes"
metadata:
  node_type: memory
  type: project
  originSessionId: eef0b9a3-6b52-490d-aec2-a1a652c32ef1
  modified: 2026-11-30T22:41:02.855Z
---

Trabajo en `~/Documents/Quimera_noche` (app desde `final`, rama `noche/final`, sin push). Registro `ESTADO.log`, lanzador `correr.sh <brief> <worktree> "<commit>"`. Ver [[codex-modelo-luna-bajo]].

Unido el 2026-11-30 (con tests, no revisado en pantalla): 3 modos de permisos (p43+p44; Completo por defecto), pestaña recortada, modo claro sin velo, barras inferiores en acordeón (izquierda y derecha), animaciones suaves, panda de bienvenida sin marcos, flecha en los acordeones y «1 ventana» (p50, final en 6cae7f0b + merge).

**Subido 2026-11-30 ~16:45:** `origin/integrado` = `noche/final` = `0fd5e0e3` (incluye p51, plegado suave); `main` sin tocar. Quedó fuera a propósito `284e5a74` de `noche/uso` (permiso de llavero para Antigravity).

App: `cargo tauri dev` desde `final/prototipo` con `CARGO_TARGET_DIR=/Users/osariii/Documents/Castor_PF_mcp/prototipo/src-tauri/target`, log `logs/final-tauri-dev.log` (puerto 5199).

Permisos: en esta Mac la sesión de Claude está solo en el llavero, así que Claude, Codex y Gravity usan sus reglas de siempre, sin el bloqueo de lo privado (solo pruebas y preparación lo tienen). No probado con IAs reales.

Pendiente: revisar en pantalla; lanzar «hackathon nada»; pruebas completas con Codex por el MCP (`docs/tester-codex.md`, sin gastar cuota); porcentaje de cuota de Claude.

**Noche 2026-11-30 (~20:05), fluidez:** p52 y p53 unidos en `final` = `677ca1d5` (sin push; sin Claude como coautor, ver [[commits-a-su-cuenta]]). Acordeones flotantes. Medido: modo desarrollo ~37–42 fps con tirón ~90 ms; compilada (`target-uso/release/quimera`, `VITE_DIAG=1`) 60 fps y 17–18 ms, salvo el primer cierre/apertura de ventanas (149/80 ms). Ojo: la compilada se probó sin fondo y sin tareas (no es igual escenario) y ofrece actualizar a 0.1.7: no pulsarlo. Pendiente: reabrir la de desarrollo, repetir con el mismo fondo, tirón de la primera vez, panda feo (bienvenida o barra, sin definir; opción Rive).

**~21:30:** p54 (fondo más liviano) unido: `final` = `2040cc5b`, sin push. Medido en la compilada con su fondo (PNG fijo 1586×992, pantalla completa, atenuación 30 %): 59–63 fps, peor 17–30 ms. Fluidez resuelta. Falta que confirme que el fondo se ve igual (en la captura el eclipse se ve rojo y más oscuro que antes), reabrir la de desarrollo, decidir push y el panda.

**~22:10:** p55 (animaciones, `04b170df`) y p56 (modularizar, `1158d168`) listos y unidos solo en `union` (frontend 601 y Rust en verde; 1 prueba de fiber-rs falló una vez y pasó al repetir: inestable). Falta que la persona diga si se pasan a `final`, compilar y volver a medir. El fondo ya confirmó que se ve bien.

**~22:20 (leer primero):** `final` = `525f1ea3` con p52–p56, sin push; compilada abierta (`~/Documents/Quimera_noche/target-uso/release/quimera`, `VITE_DIAG=1`). PENDIENTE: que la revise (animaciones y que nada se rompiera con la modularización) y mida con su fondo; volver a la app de desarrollo sin diagnóstico; push a `origin/integrado` solo con permiso; panda («se ve horrible», sin definir cuál; opción Rive); primer test inestable de fiber-rs (`api::tests::flujo_completo_...`). Seguir en sesión nueva.

**~22:20 QA autorizado:** tras unir p57, hacer QA con Codex por MCP: primero sin agentes reales (`briefs/qa1-sin-agentes.md`), luego con agentes reales en un repo desechable (consume cuota; autorizado). No activar sin permiso: Codex sin sandbox ni `ORCHESTOR_AGY_KEYCHAIN_CLI`. Registrar el MCP con `-c` en la línea, no con `codex mcp add`.
