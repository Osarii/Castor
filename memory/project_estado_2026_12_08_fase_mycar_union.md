---
name: estado-2026-12-08-fase-mycar-union
description: 2026-12-08 tarde — integrado f3724bf3; encargos 13–16 en la rama sin commit; app compilada sin abrir (leer primero)
metadata:
  node_type: memory
  type: project
  originSessionId: 076b5651-e7a8-4246-bbbd-090f1cf8e522
  modified: 2026-12-08T17:47:16.812Z
---

**origin/integrado f3724bf3** (subido 2026-12-08 mañana) desde `~/Documents/Quimera_noche/union-integrado`: rediseño + Gravity 09/10/11. De osmar672 solo letras, paleta, su móvil (sin animaciones) y sus funciones del modo Diseño.

**Rama `claude/rediseno-escritorio-63e16e`** (worktree rediseno-escritorio-63e16e), último commit a90d5367. **SIN commit** encima: encargos 13–16 de Gravity + arreglos míos:
- 13: borrador de «Nuevo proyecto» en localStorage (`quimera:borrador-nuevo-proyecto`), rutas de evidencia normalizadas (método, dominio local, `:id`) y descartadas si inválidas en vez de tumbar el plan.
- 14: barra de carga indeterminada al planificar (texto real + tiempo).
- 15: `ui/CampoSugerencia.svelte` (port de chatcn Inline Suggestion; sugerencias solo del historial local `quimera:historial-pedidos`), ñ y acentos en rutas.
- 16/16b: revisión del pedido devuelve tipo_proyecto, stack y palabras_skills; `RecomendacionesProyecto.svelte` recomienda skills instaladas y del catálogo (FTS5) e instala con aprobación; «Crear una skill para este proyecto» (`biblioteca/skill_generada.rs`, guardar_skill_local).
- Míos: `importacion.rs` dos `None` faltantes; CSS: `.fases-previstas` overflow-x clip y `.cuerpo` grid-auto-rows max-content (la casilla de autorización salía encogida).
- Verificado: 941 UI, 526 motor, check sin errores. App compilada en target-rediseno con el arreglo CSS **pero no reabierta**: Jared tiene el formulario lleno en la versión abierta.

**Regla nueva (error mío del 08-dic):** antes de cerrar Quimera, preguntar a Jared si tiene algo escrito, además de revisar fases corriendo. Perdí su pedido de «Generador de publicidad» (carpeta /Users/osariii/Desktop/generation) al cerrar.

Pendientes: abrir la versión nueva cuando Jared diga; que pruebe Nuevo proyecto completo; commit 13–16 y subir a integrado (re-unir en union-integrado); encargo 08 (lag de scroll) con MacPerf (no suma WebKit WebContent; necesita permiso de grabación para FPS). Pregunta abierta: cómo genera imágenes el proyecto de publicidad (IA de pago, local en la PC o plantillas).

`correr-gravity.sh` acepta `WT=`. Jared quiere que yo solo orqueste (Gravity/Codex hacen el trabajo).

**Why:** cierre de una sesión muy larga.
**How to apply:** leer esto primero en la sesión nueva. Ver [[rediseno-escritorio-2026-12-07]].

**Actualización 2026-12-08 11:55:** el borrador SÍ se guarda (localStorage cada 400 ms + pagehide); cerré con Cmd+Q con permiso y abrí la versión nueva (pid desde 11:51). Imágenes del «Generador de publicidad»: que Quimera decida, solo darle el pedido. Prueba de Jared encontró 3 fallos (sin commit todavía): (1) instalar una skill recomendada quita el estado «planificado» y no instala la skill; (2) al crear el proyecto sale «No se pudo abrir el proyecto» con error de Svelte dentro de FasesPrevistas (efectos anidados, probable bucle de actualización); (3) tras «Reintentar» el proyecto sale sin fases.
