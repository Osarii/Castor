# Traspaso: captura automática antes/después por fase

Para quien lleve el lado de Diseño (navegador y Lodge). Fiber y `fase_evidencia` ya guardan y muestran la captura; lo que falta es **tomarla sola** al empezar y al verificar cada fase. Contexto: `docs/diseno_plan_maestro_fases.md` (sección «3 ter») y `docs/rediseno-ui.md` («Ronda 3»).

## Ya existe

* `objetivos-resultados/<run_id>.json` guarda `before_capture_id` y `after_capture_id` (opcionales) y `file_diffs`.
* `fase_evidencia(run_id, project_id, capture_id?, momento?)` valida la captura en el almacén de Diseño y la ata al resultado (`momento`: `antes` | `despues`). Hoy la UI la llama cuando el usuario elige una captura a mano en la pestaña Fases.
* `design_mode` con la acción `capture_save` (`src-tauri/src/design.rs`) guarda una captura de la página cargada y devuelve la captura con su `id`. Requiere una sesión abierta (`open`), una página cargada y el `session_id` de esa página.

## Qué se pide

1. **Cuándo capturar.**
   * «Antes»: al pasar la tarea de la fase a `EnCurso`.
   * «Después»: al quedar la tarea `Verificada`.
   * Solo si el proyecto tiene interfaz visible y una URL de vista previa configurada, y hay una sesión de Diseño abierta para ese `project_id`. Si no, se omite sin error y sin fallar la fase.
2. **Cómo.** La UI (que ya tiene la sesión de Diseño) escucha el cambio de estado de la tarea, llama a `capture_save` y luego a `fase_evidencia` con el `id` devuelto y el `momento` correspondiente. Fiber no abre navegadores ni toma capturas.
3. **Manual sigue disponible.** La selección manual de la pestaña Fases se conserva y puede reemplazar la automática.

## Reglas

* La captura es **evidencia de apoyo**: no cambia el estado de la fase; `VERIFIED` y la auditoría siguen decidiendo.
* Un fallo al capturar (sesión cerrada, página no cargada, timeout) se muestra como aviso en la fase, nunca como fallo de la fase.
* No guardar imágenes en el JSON de Fiber, solo el id. Sin capturas en proyectos sin interfaz.
* La captura «después» debe corresponder al estado integrado/verificado, no a un intento fallido. Si hay reintentos, se conserva la última.

## Por decidir con quien lleve Diseño

* Si la vista previa debe recargarse antes de la captura «después» (el servidor de desarrollo puede tardar tras aplicar el cambio).
* Tamaño y URL de la captura por proyecto (hoy `capture_save` toma la página actual).
* Qué hacer con fases en paralelo (plan no lineal): una sesión de Diseño por proyecto implica capturas en serie.

## Estado

Sin implementar. Sin probar en vivo. Fiber no requiere cambios para esta función.
