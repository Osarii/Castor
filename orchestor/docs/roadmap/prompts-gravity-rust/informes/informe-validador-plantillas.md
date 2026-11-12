# Informe: Especificación y Validador Técnico de Plantillas

## 1. Resumen de la Tarea

Se implementó de forma completa y desacoplada la especificación formal del formato de plantillas para Weir / Fiber, junto con la herramienta CLI de desarrollo `validar_plantilla` y su suite de pruebas de integración automatizadas.

Para evitar colisiones con el trabajo en paralelo de Codex (quien modifica `templates.rs`, `contracts.rs` y `live_runner.rs`), no se modificó ninguno de esos archivos ni `lib.rs`, ni se agregaron dependencias externas al `Cargo.toml`. El validador opera de forma 100% autónoma implementando su propio lector e inspector de paquetes ZIP seguro.

---

## 2. Artefactos Nuevos Entregados

### 2.1. `orchestor/docs/plantillas/ESPECIFICACION.md`
Especificación exhaustiva del estándar de plantillas:
- **Estructura del paquete ZIP**: Requisito estricto de `plantilla.json` y `LICENSE-ATRIBUCION.md` en la raíz, junto al archivo de salida principal (`salida`, por defecto `index.html`) y assets estáticos locales.
- **Sintaxis de marcadores**: Marcadores simples `{{campo}}`, iteradores de lista `{{#lista}}...{{/lista}}` y subcampos, con balanceo estricto y correspondencia biyectiva obligatoria con `plantilla.json`.
- **Límites de capacidad y seguridad**:
  - Máximo 64 archivos dentro del ZIP.
  - Máximo 1 MB (1,048,576 bytes) para el archivo comprimido y el tamaño total descomprimido.
  - Máximo 20 elementos en colecciones de listas (`max_items <= 20`).
  - Máximo 80 caracteres para campos simples de texto (`max <= 80`).
  - Longitud de nombres de campos hasta 32 caracteres en snake_case minúsculas (`[a-z][a-z0-9_]*`).
  - Protección estricta contra Zip-Slip: rechazo de segmentos `..`, barras iniciales absolutas `/` o `\`, dos puntos `:`, bytes nulos o enlaces simbólicos.
- **Reglas de licencia y atribución**: Exclusivamente licencias permisivas aprobadas (`MIT`, `Apache-2.0`, `BSD-2-Clause`/`BSD-3-Clause` e `ISC`). Obligatoriedad de cita de autoría, copyright o enlace al repositorio/fuente original. Prohibición de licencias copyleft (GPL, AGPL), no comerciales o propietarias.
- **Reglas de seguridad y candado HTML**: Cero scripts remotos fuera de `permite_externos`. JavaScript obligatoriamente precompilado. Prohibición total de marcadores dentro de archivos `.js` o etiquetas `<script>` ejecutables; los marcadores deben ubicarse en `config.json` o en atributos/elementos del DOM. Candado HTML contra `<iframe`, `<object`, `<embed`, manejadores inline `on*` y `javascript:`.
- **Guía de integración React**: Pasos para compilar una sola vez fuera de Weir (`npm run build` con `base: './'`), empaquetar únicamente los artefactos de distribución (`dist/`), desacoplar datos mediante `config.json` o JSON embebido, y verificar con el validador.

### 2.2. `orchestor/fiber/examples/validar_plantilla.rs`
Herramienta de desarrollo CLI autónoma:
- Recibe la ruta a un archivo ZIP: `cargo run -p fiber --example validar_plantilla -- <ruta-al-zip>`.
- Parser ZIP autónomo basado en `flate2::read::DeflateDecoder` (soporta compresión Store 0 y Deflate 8) con prevención de zip bombs y verificación de CRC32.
- Inspecciona rutas seguras, límites de archivos y bytes, presencia y validez de `LICENSE-ATRIBUCION.md` y `plantilla.json`.
- Valida la ausencia de URLs `http(s)` externas no autorizadas en `permite_externos`.
- Detecta e impide marcadores dentro de archivos JavaScript o bloques `<script>`.
- Comprueba que todos los marcadores estén bien formados, que no existan marcadores no declarados en `plantilla.json` y que no existan campos declarados huérfanos sin uso.
- Emite un informe estructurado por consola y finaliza con código de salida `0` si la plantilla es válida, o código `1` con el desglose de errores si falla alguna comprobación.

### 2.3. `orchestor/fiber/tests/validar_plantilla.rs`
Suite de 16 pruebas de integración sin binarios nuevos en el repositorio (construyendo paquetes ZIP en memoria o mediante `NamedTempFile`):
1. `test_plantilla_valida_minima`: Plantilla válida con marcadores simples y licencia MIT.
2. `test_plantilla_valida_con_lista_y_recursos_externos`: Lista con subcampos, salida `panel.html` y dominios autorizados en `permite_externos`.
3. `test_rechazo_zip_slip_y_rutas_inseguras`: Detección de `../`, rutas absolutas y `:`.
4. `test_rechazo_limite_archivos`: Rechazo al superar el límite de 64 archivos.
5. `test_rechazo_limite_tamano_descomprimido`: Rechazo al superar 1 MB descomprimido.
6. `test_rechazo_limite_campo_simple_max_superado`: Rechazo si un campo simple tiene `max > 80`.
7. `test_rechazo_limite_lista_max_items_superado`: Rechazo si una lista tiene `max_items > 20`.
8. `test_rechazo_falta_archivos_obligatorios`: Detección de falta de `plantilla.json`, `LICENSE-ATRIBUCION.md` o archivo `salida` inexistente.
9. `test_rechazo_licencia_invalida_o_sin_atribucion`: Rechazo de GPL y licencias sin autoría.
10. `test_rechazo_recursos_externos_no_autorizados`: Detección de URLs remotas no autorizadas.
11. `test_rechazo_marcadores_en_codigo_javascript`: Detección de marcadores en `.js` o en `<script>`.
12. `test_rechazo_marcadores_mal_formados`: Detección de llaves sin cerrar, cierres huérfanos y desbalance de bloques de lista.
13. `test_rechazo_correspondencia_biyectiva`: Rechazo de marcadores no declarados y campos declarados no usados.
14. `test_rechazo_candado_html`: Rechazo de `<iframe`, `onload=` y `javascript:`.
15. `test_validacion_desde_archivo_tempfile`: Validación leyendo archivos temporales desde disco con `NamedTempFile`.
16. `test_ejecucion_proceso_cli`: Verificación de invocación como proceso ejecutable CLI y códigos de salida 0 y != 0.

---

## 3. Verificación de Calidad

Ejecutado en `orchestor`:

```bash
cd orchestor
cargo fmt --check -p fiber
# Salida: Código 0 (sin diferencias de formato)

cargo clippy -p fiber --all-targets
# Salida: Código 0 (cero warnings en targets principales, examples y tests)

cargo test -p fiber --test validar_plantilla
# Salida: ok. 16 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.14s
```

La suite global de `fiber` (`cargo test -p fiber`) mantiene su comportamiento previo ya documentado en informes anteriores (fallos en pruebas de servidor y de sandbox en macOS por restricciones de Seatbelt en el entorno de agente, ajenos a las plantillas). Todas las pruebas del validador de plantillas pasaron en verde al 100%.

---

## 4. Cumplimiento de Reglas Duras

- Rama de trabajo: `gravity/validador-plantillas` (sin cambiar de rama ni tocar otros worktrees).
- Commits locales pequeños realizados:
  - `docs(plantillas): especificacion tecnica de formato, limites y seguridad`
  - `feat(fiber): herramienta validar_plantilla para inspeccion autonoma de zips`
  - `test(fiber): pruebas de integracion para validar_plantilla con zips en memoria`
- Sin operaciones de push, merge ni borrado de ramas.
- Sin consumo de cuota externa ni invocaciones a Claude/Codex/AGY (únicamente herramientas locales de Cargo).
- Sin Node.js en el motor y sin dependencias nuevas añadidas a `Cargo.toml`.
- Sin tocar `orchestor/.data`, PDFs, `.jsonl` de informes ni `evidence/`.
- Archivos de Codex preservados intactos (`templates.rs`, `contracts.rs`, `live_runner.rs`, `lib.rs`).
- Puerto 4327 no utilizado.
- Entorno Windows: **Sin probar en Windows**.

LISTO
