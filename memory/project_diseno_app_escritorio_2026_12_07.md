---
name: diseno-app-escritorio-2026-12-07
description: "7 dic 2026 — Jared siente que Quimera \"parece página web\"; Gravity investigó diseño de apps de escritorio para hacer una skill"
metadata:
  node_type: memory
  type: project
  originSessionId: 65363336-5106-45ca-92ce-6f6779d65c6c
  modified: 2026-12-07T14:43:12.388Z
---

7 dic 2026: Jared probó la release de 1c9facd6 (compilada en ~/Documents/Quimera_noche/target-release vía snapshot-13-14) y dijo que la interfaz parece página web; le gustó un mockup oscuro con panda rojo como guía, no para copiarlo. Quiere una skill para diseñar APPS (no webs).

Investigación de Gravity en ~/Documents/Quimera_noche/investigacion-apps/ (notas/01-07, fuentes.md con 53 URLs, SKILL-borrador.md, RECOMENDACION-QUIMERA.md). Conclusiones: lo web no es la barra lateral sino saludo/tarjetas/«Ver todos»/cursor de mano/sin menú nativo ni atajos; usar lista de fuentes + toolbar unificada + inspector; dock interno NO; Ajustes a ventana con ⌘,; Consumo a barra de estado/menú.

Cómo correr agy con web: `--settings` con permissions.allow ["search_web","read_url(*)","read_file(<dir>)","write_file(<dir>)"], modelo `gemini-4-neon-high` (no se combina --model con --effort).

**Why:** base para la skill y el rediseño de navegación de Quimera.
**How to apply:** siguiente paso = convertir el borrador en skill y auditar las pantallas con su checklist; relacionado [[quimera-2026-12-06-commit-medicion]].

Skill creada (aprobada por Jared): ~/.claude/skills/diseno-app-escritorio/ (SKILL.md + referencias/lista-verificacion, navegacion, tauri-svelte, fuentes). No se pudo poner en el .claude del repo (el hook lo bloquea desde sesiones compartidas). Correcciones aplicadas al borrador: pasos de trabajo, tokens de Quimera, animaciones expresivas permitidas, errores copiables, prevent-default marcado como de la comunidad, sección de identidad (panda, rojo).

09:00–10:00: brief 27 (login: fuera Unicorn Studio, DiagramaAgentes SVG con pulsos) hecho por Codex, 815 pruebas OK, SIN commit, falta verlo en la app. Brief 28 (revisión de pantallas) DETENIDO a pedido de Jared hasta analizar ADE; parcial en respaldos/identidad-visual/revision28-parcial-detenido*.patch; árbol = solo 27. Gravity analizó 27 ADE en investigacion-apps/ades/ (incl. Symvibe symvibe.com, Orca orca.dev, Deska deska.dev); skill actualizada con «Reglas de ADE» y lista «Trabajo agéntico y auditoría»; brief 28 actualizado. Relanzar 28 con cadena: BRIEF=28-revision-escritorio.md ETQ=revision28- zsh correr.sh.

~10:00: brief 28 TERMINADO (814 pruebas, check 0/0, lineas OK, cargo tauri OK, contraste 98 pares). Informe en prototipo/docs/revision-escritorio.md (16 pantallas × 38 criterios, top 10, orden propuesto: Overlay → lista de fuentes → inspector → Ajustes ⌘, → Consumo en barra de estado → menú nativo → clic derecho → ⌘K → ⌘1–5). Árbol del worktree = 27 + 28 SIN COMMIT (respaldos login27-01-despues y revision28-01-despues). Release compilándose DESDE EL WORKTREE (no snapshot) a target-release, log logs/release-27-28.log.
PENDIENTE próxima sesión: Jared prueba el release (login con diagrama, cursor/selección/foco, copiar error con ⌘C); si aprueba → commit (commitear.sh revision28 incluye 27 porque el parche es contra HEAD; o commitear a mano) y push; luego decidir con Jared los cambios de estructura del informe.

DECISIÓN Jared (7 dic ~10:15): REHACER TODA LA INTERFAZ con la skill diseno-app-escritorio, en RAMA APARTE (no tocar el diseño actual de claude/festive-northcutt-bdeaf4). Glass/translucidez: SÍ (medir en Mac Intel). Panda: sin decidir (no meterlo aún). Mantener tal cual: animación de voz a texto (montículo de glifos) y animaciones del orbe. Trabajo enviado a Codex desde una sesión nueva, por fases con release + aprobación de Jared en cada una.
