# Traspaso: actividad en vivo por archivo — lo que falta en la UI

Para el agente que implemente el lado UI (Svelte/TS). Rust ya está hecho y mergeado en `integrado` (PR #18). No toques Rust ni el brief de diseño sin avisar; el diseño completo y las decisiones están en `docs/actividad_concepts_brief.md` (sección «Resultados del Paso 0» al final).

## Qué ya entrega el motor

Comando Tauri `actividad_corrida(mision, desde, objetivo_id?, tarea_id?)` → `ActividadCorrida`:

```
ActividadCorrida { pasos: PasoActividad[], total: number, alcance: { definido: boolean, fuera: string[] } }
PasoActividad {
  id, tipo ("archivo" | "salida" | "fin" ...), titulo, subtitulo?, ruta?, duracion_ms?,
  fallo, en_curso, cuerpo_tipo? ("diff" | "texto"), cuerpo?, comando?, codigo_salida? (null en cancelación),
  rol?  ("supervisor" | "implementer" | "auditor"), agente? ("codex", "antigravity", "claude"),
  ts?   (epoch ms, monotónico; resolución ~500 ms), truncado (bool)
}
```

- `rol`, `agente`, `ts`, `truncado` son nuevos y opcionales: tolerar JSONL viejos sin ellos.
- `alcance` se calcula en Rust sobre todo el JSONL, solo si pasás `objetivo_id` y `tarea_id`. Sin ellos devuelve `definido: false`. Es orientativo; la auditoría del motor decide.
- El agente se llama «antigravity» (no «agy») en `agente`.
- `id` es único por misión pero NO consecutivo; el sondeo usa `desde` (índice absoluto), no el id.

## Tareas pendientes (UI)

1. **Pasar `objetivo_id` y `tarea_id`** desde `FasesResumen`/`DetalleObjetivo` a `vistaFases.ts` → `actividad_corrida`. Sin esto el paso 5 del Paso 0 (alcance) está bloqueado.
2. **Tipos TS:** actualizar `PasoLineaActividad` (`vistaCambios.ts`) y la respuesta (`RespuestaActividadCorrida`) con `rol`, `agente`, `ts`, `truncado`, `alcance`.
3. **Fusión por índice absoluto** (`actividadModelo.ts`): conservar el último snapshot por ruta; un `cuerpo` vacío para una ruta la quita de la lista (el Paso 4 de verificación no se probó en vivo).
4. **Atribución:** el diff es acumulado, así que el auditor re-emite archivos del implementador y los archivos sin commit previo salen atribuidos al supervisor. Atribuir cada ruta al **primer emisor** y no mostrar al auditor como autor de cambios ajenos.
5. **Truncado:** si `truncado` es true, indicarlo y describir el resumen `+/-` como parcial (el motor corta el diff a ~32 KiB; verificado con un diff de ~53 KB).
6. **Antigüedad/«esperando»:** usar `ts`; pasar a «esperando» a los 30 s sin eventos nuevos.
7. **Estados `fin`:** es por agente. `codigo_salida: null` con cuerpo `CANCELLED` = «detenido»; el estado global sale de `tarea.estado`. No existe estado «Cancelado» propio.
8. **Pausar/continuar/cancelar:** pausar CANCELA las misiones y marca el objetivo pausado; continuar lanza una misión NUEVA (otro JSONL, ids desde 1), no reanuda. Decirlo así en la UI; «cancelar» es acción distinta. No llamar pausa a `aprobar_tarea` ni `confirmar_integracion`.
9. **Fallo del sondeo:** tras 5 fallos seguidos mostrar «conexión perdida» y reintentar. Un archivo de actividad inexistente NO es fallo (lista vacía). Paso 8 sin probar.
10. **Mensaje del motivo:** el motor ya expone `reason`/error (p. ej. `IMPLEMENTER_NO_CHANGES`); la UI mostraba solo «FAILED:<hash>» sin texto: mostrar el motivo.

## Verificado en vivo (Paso 0)

Pasan: JSONL por misión, snapshot acumulado, `fin` por agente, rol/agente/ts, cancelar (`codigo_salida` null + `CANCELLED`), truncado, pausar/continuar. Sin probar: revertir ruta (4) y fallo del sondeo (8). Alcance (5) espera el punto 1.

## Cómo probar

- App: `cd prototipo && ORCHESTOR_AGY_KEYCHAIN_CLI=1 bun x tauri dev`. Un reinicio mata las misiones; no edites Rust con una corrida activa.
- Repo de prueba: `~/Desktop/castor-paso0`. Crear tareas NUEVAS (no «Continuar fase»: reutiliza el prompt viejo). Con Codex como supervisor/implementador es lo más estable; agy puede fallar al arrancar con «empty conversation id» (estado local suyo).
- JSONL: `~/Library/Application Support/cr.castor.fde/fiber/objetivos-actividad/<mision>.jsonl`.
- Tests: `cd prototipo/fiber-rs && cargo test`; UI con `bun test`.

## Riesgos

El JSONL guarda en disco salida cruda de agentes y diffs (hasta 32 KiB por archivo), sin política de retención; puede incluir URLs OAuth u otros secretos. Conocido y fuera de esta iteración. No usar `--dangerously-skip-permissions` con agy.
