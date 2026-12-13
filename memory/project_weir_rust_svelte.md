---
name: project-weir-rust-svelte
description: Decisión 2026-11-09: Weir pasa a app Tauri (Rust) + Svelte, sin Node; Gravity limpia y borra lo visual antes; un amigo lo hace en Windows
metadata:
  type: project
---

El 2026-11-09 el usuario paró todo y decidió: app de escritorio con Tauri 2 (Rust) + Svelte; **Node fuera del producto** (Fiber se reescribe en Rust); se descartan la landing y el workspace de React, porque no le gustan. Antes, Gravity analiza el proyecto y borra lo que sobra, incluido todo el frontend, con informe previo y aprobación. Un amigo hace lo mismo en Windows a partir de la especificación del motor; Castor (Go) puede quedar compartido en la red.

**Why:** quiere una app más rápida y liviana; Rust es lo más usado hoy (vio el anuncio de Discord: Rust + GPUI).
**How to apply:** documentos en `orchestor/docs/roadmap/`: `Weir To Rust.md` (plan) y `Fiber - motor de orquestacion.md` (especificación para el amigo). El prompt de Gravity está en side-session-notes/local_efd9428a-…/prompt-gravity-limpieza.md. Antes de que Gravity borre hay que hacer commit o respaldo del trabajo sin guardar ([[project-fiber-castor-medicion]]). El prompt viejo de Codex para Tauri con sidecar de Node (prompt-codex-weir-tauri.md) quedó obsoleto.
