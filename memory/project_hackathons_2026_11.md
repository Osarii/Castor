---
name: project-hackathons-2026-11
description: Hackathons de noviembre 2026 (Space Apps San José 14–15, Dojo AI Hack 20–22) y estado de la conversación sobre vender Weir/Castor
metadata:
  type: project
---

2026-11-13: el usuario (Jared, AI Engineer/estudiante, Barranca; LinkedIn jared-prendas) quiere unirse a un equipo del **NASA Space Apps San José** (14–15 nov, Fidélitas, equipos 1–6, criterios Impacto 30/Creatividad 20/Viabilidad 20/MVP 20/Presentación 10) y también va al **Dojo AI Hackathon** (20–22 nov, virtual/WeWork Cariari, equipos 1–4, 2 tracks USD 500, se evalúa solo el progreso del 20–22, lo entregado se publica en Dojo Marketplace; registro hasta el 20 a las 23:59).
**Why:** pidió textos para solicitudes de equipo y nota de LinkedIn (≤200 caracteres) SIN nombrar el proyecto (Weir/Castor), solo habilidades: MCP, RAG, Rust, Go, embeddings, vectores, agentes, React/TS/Node. Debo escribirle los textos, nunca enviarlos.
**How to apply:** Castor no está medido (Codex reparó sin guía en el Run C #1; con 15 s de timeout sí aportó); propuse prueba con/sin guía en errores raros y vender Fiber/servicio verificado antes que Castor. Resumen para agentes en orchestor/docs/castor-para-agentes.md; multiusuario en docs/multiusuario.md (rama claude/castor-estilos, sin push). Ver [[project_multiusuario_nodos]].

2026-11-13 (estado al cierre de sesión larga): cuota Claude Pro semanal 82% usada (reinicia lun 16 nov 1 p.m.), Codex Plus 85% libre; sin PC con GPU ese día → medición Castor con/sin guía pospuesta al lunes (plan: 10 runs de señal, antes `mutaciones-check` gratis). Ideas pendientes: Codex como supervisor/auditor elegible por proyecto (pedir a Codex que lo implemente en el Mac); OpenRouter con modelos gratis (un compañero en Windows ya lo conectó; pedir su documentación SIN claves).

2026-11-13 (traspaso a sesión nueva): rama claude/castor-estilos en 1954e03+ (sin push). Lanzado Codex (workspace-write, worktree castor-estilos) con `orchestor/docs/roadmap/prompts-gravity-rust/prompt-codex-opencode.md` (OpenCode como implementador; informe esperado en .../informes/opencode.md; log en scratchpad de la sesión anterior). OpenCode real = app /Applications/OpenCode.app, CLI `.../Contents/Resources/opencode-cli` v2.2.5, 12 modelos `opencode/*-free` sin clave (sin probar un mensaje real: pedir permiso para UNA prueba). Subagente Haiku buscando equipos Space Apps con 'seeking members' + contacto (resultado pendiente). Textos de solicitud ya escritos (sin nombrar el proyecto, 'tengo conocimientos en…'). Pendiente: revisar el trabajo de Codex (fmt/clippy/test), Codex como supervisor/auditor elegible, prueba Castor con/sin guía el lunes 16 (cuota Claude reinicia 1 p.m.), BASELINE.md del Dojo.

2026-11-13 (tarde): elegido para Space Apps el equipo **Tropical Data** (dueña Fátima, Ingeniería Mecatrónica; reto Earth Information Jukebox; ella aporta hardware/interfaz física multisensorial con ESP32/Arduino; busca desarrollador de software, audio/sonificación, UX/UI, experto en datos NASA). Alternativas del ranking: Ship It, Ratchet systems, Earth Intelligence. OpenCode integrado por Codex y revisado: commit 8d77bb7; prueba Castor con/sin guía preparada (b8f357d, 46bfbe8), sin correr; falta permiso para UNA prueba real de OpenCode. Solo se puede postular a un equipo a la vez.

2026-11-13 (corrección): el usuario NO va a usar Weir/Castor en los hackathons. El `BASELINE.md` que se escribió (orchestor/docs/BASELINE.md, commit f871006) quedó sin uso; no proponer Weir para el Dojo ni Space Apps.
