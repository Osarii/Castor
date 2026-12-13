---
name: automatizaciones-n8n-2026-12-10
description: "2026-12-10 — Automatizaciones estilo n8n: diseño acordado con Jared, encargos 47 (motor) y 48 (pantalla) a Codex en el worktree automatizaciones-9b8c32"
metadata:
  node_type: memory
  type: project
  originSessionId: 12272130-cd2a-456c-afcb-60bf28eaff72
  modified: 2026-12-10T20:13:52.090Z
---

Decisiones de Jared (2026-12-10):
- De n8n solo las funciones; el lienzo visual no. El editor es una lista de pasos: Disparador → Agente(s) → Salida.
- Motor aparte de Fiber, en el crate `prototipo/automatas-rs`; `src-tauri/src/automatizaciones.rs` lo conecta con un vigilante cada 30 s que también corre con la ventana escondida y se pone al día al abrir (una sola vez, motivo «atrasada»).
- Corre solo, sin aprobación, en solo lectura. Agente por defecto: Codex.
- En esta sesión trabajo solo con Codex y sus 3 cuentas; Gravity se usa en la otra sesión («Crear apps»).

Estado:
- Encargos `~/Documents/Quimera_noche/briefs/rediseno/47-codex-motor-automatizaciones.md` (cuenta actual) y `48-codex-pantalla-automatizaciones.md` (cuenta otra), lanzados en paralelo con `correr-automatizaciones.sh`; logs en `~/Documents/Quimera_noche/logs/automatizaciones/`.
- Rama `claude/automatizaciones-9b8c32`: commit 3239605c (2026-12-10, sin push, sin unir a integrado).
- Base: `bun test src` 1038/0, check 0/0.
- Facturas de ejemplo en `~/Documents/Quimera_noche/facturas-ejemplo`.
- 14:45: 47 y 48 terminados y VERIFICADOS fuera del sandbox (sin commit): bun 1053/0 (antes 1038), check 0/0, líneas OK, automatas-rs 9/0, fiber 611 + 2 inestables que pasan solas, src-tauri 212 + `no_propone…` (ya fallaba) + `parser_oculto_cache…` (inestable, sola pasa).
- Probado por el puente con CASTOR_PRUEBA_UI y `~/Documents/Quimera_noche/datos-prueba-automatizaciones` (vite en el puerto 5297 porque el 5199 estaba ocupado): plantilla, lista por proyecto, «Próxima: lunes 14 dic» y el error de corrida se ven bien. El modo de prueba bloquea agentes a propósito. El comando real de Codex de codex.rs se corrió a mano sobre las facturas de ejemplo y dio un buen resumen.
- Sin probar: corrida real dentro de la app, «Elegir carpeta», el selector de proyecto (el puente no los maneja), el aviso y el mensaje en el chat. Le toca a Jared con tauri dev normal.

Ver [[feedback-no-romper]] y [[feedback-motor-movimiento]].
