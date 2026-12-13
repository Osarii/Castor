---
name: project-crear-apps-2026-12-10
description: "Crear apps de Quimera — encargos 47 y 48 hechos por Gravity, verificados, sin commit en worktree reverent-payne-cee474; lote 3 pendiente"
metadata:
  node_type: memory
  type: project
  originSessionId: 7ed7b383-9ecc-498c-a8c1-ad2872e75de3
  modified: 2026-12-10T22:14:26.289Z
---

«Crear apps» pasa por Fiber (crear_objetivo_por_fases → despacho_real); las herramientas de Apps (plantilla, Probar, Doctor, GitHub) corren aparte en aislamiento nativo. Jared quiere apps con **cualquier stack y lenguaje** y **lo más sencillo posible para el usuario**.

Estado 2026-12-10: encargos 47 (Nueva app de 3 campos, carpeta ~/Quimera/Apps/<nombre> + Git automáticos, catálogo de stacks ampliado, acción `carpeta_nueva`) y 48 (Apps en barra lateral, lista + inspector, Probar con confirmación en su sitio, borrador propio de Nueva app) hechos por Gravity en la rama claude/reverent-payne-cee474, **sin commit**. Verificado: bun 1038→1051, fiber lib 613→614, src-tauri 207 igual, solo los 3 fallos preexistentes. Briefs en ~/Documents/Quimera_noche/briefs/rediseno/47-* y 48-*.

Pendiente: probar en la app real la lista con inspector y Planificar (el modo de prueba bloquea crear tareas); lote 3 = Probar/preparar para stacks que no son Bun (hoy solo `bun install`), plantilla Tauri con nombre real y Probar que abra la ventana de la app.

**How to apply:** al retomar Apps, partir de esa rama; no hacer commit sin que Jared lo pida. Ver [[project-quimera-limpieza-apps-2026-11-30]].

Actualización 16:40: brief 49 (Codex, crate `dependencias-rs` + una condición en `fiber-rs/src/agents.rs` para usar `castor.json` aprobado en modo automático) en curso con `correr-codex-reverent.sh`; brief 50 (Gravity, centrar estado vacío de `ListaApps.svelte`) en cola tras el 49. Falta verificar ambos (base: bun 1051, fiber lib 614 + 84 integ, src-tauri 207) y revisar a mano el diff de fiber-rs. Sesión aparte «Rediseñar Conversar» (rediseno-conversar, worktree vigorous-chaplygin-ee9d05) abierta a pedido de Jared.

Actualización 17:00: 49 (Codex) y 50 (Gravity) terminados y verificados fuera del sandbox, sin commit: bun 1052, fiber lib 615 + 84 integ, src-tauri 212, dependencias-rs 6; solo los 3 fallos preexistentes. Fiber cambió solo en dos condiciones de `agents.rs` (castor.json aprobado → plan aprobado). Ojo: con permiso aprobado, `src-tauri/src/dependencias/pruebas.rs::ejecutar_fase` arma su propio EjecutorAgentes (camino nuevo, sin probar con una app real). Falta: prueba real de Nueva app con un stack no Bun; commit cuando Jared lo pida.

Commits 2026-12-10 (sin push), uno por encargo en claude/reverent-payne-cee474: e2ec7b7f (47), 4696fb65 (48), 093f961b (49), b66fc8bc (50). Los archivos nuevos del 47 llevan su versión posterior al 48 (no había respaldo propio).
