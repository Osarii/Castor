---
name: project-release-016-2026-11-24
description: "Estado 2026-11-24 del lanzamiento 0.1.6 de Castor, mejoras fusionadas, pendientes"
metadata:
  node_type: memory
  type: project
  originSessionId: 9f929a9f-189a-4310-93f0-ccaa7f2e8d46
  modified: 2026-11-24T17:10:24.422Z
---

2026-11-24: rama claude/ui-logica con push en 90e2b21 (fusiona claude/mejoras-fases: git_head, actividad_corrida, planificar_fases, FasesPrevistas, Chat rellena commit base, componentes de Gravity). Fix del .DS_Store en el motor (76863da). Empanadas NO llegó a VERIFIED (el usuario decidió lanzar sin eso).

Lanzamiento 0.1.6: workflow lanzamiento.yml (run 45442028855 en Osarii/Castor, workflow_dispatch, la versión la escribe el workflow). Windows compiló; macOS Apple Silicon falló por falta de runner de GitHub, reintentado con `gh run rerun --failed`. Borrador v0.1.6 en Osarii/releases; publica solo si macOS compila. Última publicada: 0.1.5.

Pendientes: confirmar publicación de 0.1.6 y probar actualización desde 0.1.5; actividad en vivo (el aislamiento entrega stdout solo al final: hace falta streaming en Rust); planificar_fases no probado con agentes reales; selección de agente/modelo/esfuerzo por rol; quién pulsó «Continuar fase» a las 08:49; plantilla Grilli con carrito/WhatsApp para el motor de zips (el usuario la dejó en pausa); servidor python en puerto 5173 sirve ~/Desktop/controllers/src (apagar); worktree ~/Documents/Castor_UI_mejoras (rama ya fusionada).

**Why:** el usuario pidió sesiones nuevas tras ~25 mensajes para ahorrar cuota.
**How to apply:** al retomar, mirar `gh run view 45442028855 -R Osarii/Castor` y `gh release list -R Osarii/releases`. Relacionado: [[project-empanadas-estado-2026-11-24]].

**Actualización:** workflow ahora compila macOS Intel (e8aaf37). La 0.1.7 se publicó OK (run 45446313858) con Windows, darwin-aarch64 y darwin-x86_64; 0.1.6 quedó intermedia solo Windows. Servidor 5173 apagado. Esta Mac es Intel y no tiene Castor instalado (solo tauri dev).

**Estado 2026-11-24 tarde:** arreglos de la auditoría fusionados en claude/ui-logica (2d96b13, sin push); informe en docs/AUDITORIA_2026-11-24.md. Minutos de GitHub Actions agotados (2000/mes, reinician el 1 dic): no lanzar 0.1.8 hasta entonces o poner presupuesto. Repo Osarii/Castor: rama por defecto castor-v0.0.2 (Yubran); castor-v0.0.2 y fix/proyectos-inspector-capturas (José Armando, con tag v0.1.8) tienen 6 commits que ui-logica no tiene y conflictúan (8 y 13 archivos: App.svelte, navegacion, DesignMode, lib.rs, lanzamiento.yml). Plan pedido por el usuario: rama nueva `main` integrada, por defecto, borrar las demás; propuesto por etapas con tags de respaldo; borrar solo las 5 ya contenidas (servo-lodge, conectar-flujo-castor, design-mode-lodge, seguridad-iso, seguridad/mini-proyecto) y avisar a Yubran antes de tocar las suyas. Trello: solo listas «jared». Worktrees sobrantes: Castor_UI_mejoras y Castor_UI_arreglos (ramas ya fusionadas).

**Integración de ramas 2026-11-24 noche:** PR 11 (claude/ui-logica -> castor-v0.0.2) sin conflictos y MERGEABLE (claude/ui-logica en 1724d62, subida). Rama nueva `integrado` (0d870db, subida, worktree ~/Documents/Castor_UI_integrado) contiene ui-logica + castor-v0.0.2 + fix/proyectos-inspector-capturas; se quedó con NUESTRA versión de Escucha (José tenía una refactorización paralela distinta, con Escucha.css/escucha.css chocando por mayúsculas en macOS; su svelte.config.js y secciones de estilos NO se adoptaron). Los checks de CI del PR fallan por límite de gasto de Actions, no por el código. NO se cambió la rama por defecto (castor-v0.0.2) ni se borró ninguna rama remota: pendiente avisar a Yubran (probablemente es también «José Armando López», el autor de esos commits en git; sin confirmar). OJO: en este repo existe una rama local `main` distinta (motor ORCHESTOR antiguo, en uso en ~/Documents/ORCHESTOR_MVP_INTEGRATION_ANCHOR); no usarla para el repo integrado. Perdido por rediseño: botón de Yubran para minimizar la barra de proyectos (Barras.svelte eliminada).

**Hecho 2026-11-24 noche (con OK del usuario «Sí, con respaldo»):** rama por defecto de Osarii/Castor = `integrado`. Borradas del remoto las 5 ramas ya contenidas (experimentos/servo-lodge, feat/conectar-flujo-castor, feat/design-mode-lodge, feat/seguridad-iso, seguridad/mini-proyecto) con tags de respaldo `respaldo-20261124/<rama>` subidos (se recuperan con `git branch <rama> respaldo-20261124/<rama>`). Quedan en el remoto: integrado (defecto), castor-v0.0.2 (base del PR 11), claude/ui-logica (cabeza del PR 11) y fix/proyectos-inspector-capturas (osmar672); NO se borraron: pendiente decidir tras fusionar o cerrar el PR 11 y avisar al compañero (GitHub osmar672, git «José Armando López», Trello «Yubran», identidad sin confirmar).

**Estado final 2026-11-24 noche:** en el remoto Osarii/Castor queda SOLO la rama `integrado` (903a7bf, por defecto), que contiene todo (incluidos los 6 commits que el compañero subió a claude/ui-logica a las 17:16-19:24). PR 11 cerrado; castor-v0.0.2, claude/ui-logica y fix/proyectos-inspector-capturas borradas. 8 tags de respaldo `respaldo-20261124/<rama>` en el remoto (recuperar: `git branch <rama> respaldo-20261124/<rama>`). El compañero debe trabajar desde `origin/integrado`. Worktrees locales sobrantes: Castor_UI_mejoras, Castor_UI_arreglos, Castor_UI_integrado (gestionado por la sesión castor-integrado).
