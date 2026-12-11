# Encargo 71: verificación

1. Fases resuelve la tarea antes de montar el contenido: una sola tarea muestra directamente su plan de tarjetas.
2. Con varias tareas prioriza en curso, atención y actividad reciente; el selector compacto vive en la barra y conserva el foco.
3. La elección se recuerda por proyecto durante la sesión; los enlaces explícitos de Portada conservan su tarea y fase exactas.
4. La carga tardía resuelve antes de pintar, sin lista intermedia ni pasos extra de historial; se reutiliza el movimiento existente del motor, documentado en el catálogo.
5. Se conservan todas las pruebas, formatos guardados y dependencias. No se hizo commit ni push.

## Conteos y comprobaciones

Base: HEAD `6e2cd884` (encargo 70), árbol limpio antes de empezar.

| Comprobación | Antes | Después |
| --- | ---: | ---: |
| `bun test` | 1164 pass, 0 fail | 1174 pass, 0 fail |
| `bun run check` | 0 errores, 0 avisos según encargo 70 | 0 errores, 0 avisos |
| `bun scripts/lineas.ts` | Máximo 939, límite 950 | Máximo 939, límite 950 |

`git diff --check` sin errores. No se modificaron archivos ni pruebas Rust.

Los diez casos nuevos cubren tarea única, aislamiento por proyecto, prioridad, desempates por actividad, elección recordada, elección eliminada, enlaces explícitos y carga tardía sin pasos de historial.

Se agregaron dos casos Playwright con las vistas reales para tarea única, selector, foco y recuerdo de la elección. Se intentó ejecutarlos junto con los tres casos existentes de Portada. El servidor no pudo abrir los puertos 5198 ni 5291 (`EADDRINUSE`); `lsof` no muestra listeners y una prueba con `Bun.serve` y puerto automático falla igualmente. Por tanto, la verificación visual y de foco en navegador queda pendiente en un entorno que permita abrir el servidor local. Se eliminó la configuración temporal usada para el segundo puerto.

El contrato de objetivos no expone una fecha general de modificación. El desempate usa creación, integración y creación/edición/entrega de mensajes, además de cambios de firma observados durante la sesión. No se inventa ni persiste un campo nuevo.

## Archivos tocados

- `src/lib/estado/fasesProyectoModelo.ts`
- `src/lib/estado/fasesProyectoModelo.test.ts`
- `src/lib/estado/navegacion.svelte.ts`
- `src/lib/estado/navegacion.test.ts`
- `src/lib/shell/Principal.svelte`
- `src/lib/modulos/proyecto/Proyecto.svelte`
- `tests/design/fasesProyecto.pw.ts`
- `docs/catalogo-movimiento.md`
- `docs/encargo-71-verificacion.md`
