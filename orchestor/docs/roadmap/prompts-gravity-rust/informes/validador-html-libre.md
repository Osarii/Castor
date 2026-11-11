# Validador de HTML libre para páginas escritas por agentes

## Resumen
Se implementó y exportó la función `validarHtmlLibre(documentoHtml)` en `orchestor/desktop/ui/src/lib/estilos/sp/pack.js`, reutilizando el tokenizador existente y las reglas de seguridad de HTML y CSS de los Style Packs sin duplicación de lógica ni alteración del comportamiento de `validarPack`.

## Cambios realizados
1. **Reutilización del tokenizador HTML (`validarHtml`)**:
   - Se parametrizó `validarHtml(html, error, { etiquetas, atributos, esLibre })`.
   - `validarPack` conserva los valores predeterminados (lista base de 18 etiquetas y atributos originales, rechazando etiquetas estructurales y bloques `<style>` directos en componentes).
   - `validarHtmlLibre` utiliza:
     - `ETIQUETAS_LIBRE`: lista base ampliada con las estructurales del documento (`html`, `head`, `body`, `meta`, `title`, `style`).
     - `ATRIBUTOS_LIBRE`: lista base ampliada con atributos necesarios (`lang`, `charset`, `content`, `id`, `for`).
     - Soporte para la declaración `<!DOCTYPE html>` / `<!doctype html>`.
     - Detección y validación de cada bloque `<style>` con extracción y verificación de cierre obligatorio `</style>`.
2. **Separación de regla de prefijo de selector en CSS (`validarCss`)**:
   - Se añadió el parámetro `exigirPrefijoSp` (por defecto `true` para packs).
   - En `validarHtmlLibre` se valida el CSS de cada `<style>` con `exigirPrefijoSp = false`, permitiendo selectores normales (`body`, `h1`, `.hero`, etc.) mientras se preservan estrictamente todas las reglas de seguridad:
     - Rechazo de caracteres prohibidos `<`, `>`, `\\`.
     - Prohibición de `@import`, `url()`, `expression()`, `javascript:`, `behavior:`, `-moz-binding:`.
     - Lista blanca de reglas at (`@media` y `@supports`).
     - Prohibición de anidamiento CSS inválido y control de llaves balanceadas.
3. **Pruebas en `pack.test.js`**:
   - Documento completo limpio con doctype, meta, head, style, body, nav, hero, formulario y footer pasa la validación.
   - Rechazo de `<script>` y `<SCRIPT>`.
   - Rechazo de atributos de evento como `onclick`.
   - Rechazo de esquemas no seguros en `href` (`javascript:`, `data:`, `vbscript:`).
   - Rechazo de etiquetas no autorizadas como `<iframe>`.
   - Rechazo de rupturas de `<style>` con etiquetas embebidas (`</style><script>`) tanto dentro de CSS como en la transición de bloques.
   - Rechazo de `url()`, `@import`, `expression()` y escapes `\\` dentro de `<style>`.

## Verificación
- `bun test`: 93 pruebas ejecutadas y aprobadas (89 existentes + 4 nuevas de `validarHtmlLibre`).
- `bun run build`: entrada `dist/assets/index-*.js` en 50,13 KB gzip (límite ≤ ~60 KB).
- Los packs oficiales se mantienen sin advertencias y `validarPack` mantiene intacto su comportamiento.
- Archivo `ejecutar.js` intacto sin modificaciones.

MENORES-B: TERMINADO
