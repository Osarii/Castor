# Auditoría: `.sp` autocontenido (commits 06087df, 7850789)

**Veredicto: APPROVED** tras la corrección `c40bf78` (primera ronda: CORRECTION NEEDED por huecos en el validador).

## Verificado y correcto
- `bun test`: 81/81 (antes 76). `bun run build`: correcto; entrada `index` 50,13 KB gzip (límite ~60), vista Estilos 26,20 KB gzip.
- Ejemplo 1 compila con los 3 packs; ejemplo 2 compila con los 3 solo con `--permitir-raw` (sin la opción falla con «raw desactivado», como se pide).
- Los 6 HTML/CSS resultantes cumplen `validarCssVisual` (`cumple: true`, 0 incumplimientos).
- `incluir componentes` y sustitución de `comp` con alias conservado/conflicto: cubiertos en `pack.test.js` y pasan.
- Rechazados al cargar: `<script>`, `<iframe>`, `<img>`, `onclick`/`ONCLICK`, `style=`, `url()`, `@import`, selector sin `sp-` (`body{}`), `raw` en pack. `raw` en la página: desactivado por defecto, activo con opción.
- Versión, hash y URL peligrosas (`javascript:`) en huecos: funcionan.

## Fallos (packs maliciosos que el validador ACEPTA)
Probado con script propio (no incluido en el repo):
1. **Ruptura de `<style>`**: CSS con `.sp-x{}</style><script>…` pasa → inyección de HTML/JS. Prioritario.
2. Selector múltiple `.sp-a,body{…}` pasa (solo se comprueba que *algún* texto contenga `sp-`).
3. Reglas dentro de `@media`/`@supports` (`@media(...){body{…}}`) pasan sin comprobar selectores internos.
4. `expression(...)` y escapes CSS (`\75rl(`) para evadir el bloqueo de `url()`.
5. `href="javascript:…"` literal en el `html` del pack pasa (solo se filtra en huecos).
6. Atributo tras `/` sin espacio (`<div class="sp-x"/onclick=1>`) evade el regex de atributos.

Recomendación: validar por selector (separar por comas y anidar @media), prohibir `<`, `\` y `expression` en CSS, validar valores de `href`/`src` literales y parsear atributos con un tokenizador en vez de regex.

## No verificado
- Vista «Estilos» en navegador: no la probé interactivamente (solo SSR vía `bun test`, que pasa). Cambios en la vista: casilla «Permitir raw» y advertencias del pack.
- Carga de un pack externo desde la UI: la vista solo usa packs integrados; no hay carga de archivos que probar todavía.
- Codex declaró «INCOMPLETO» (UI no verificada, empaquetador opcional sin hacer).

## Re-auditoría tras `c40bf78`
- `bun test`: 87/87. Build: entrada 50,13 KB gzip.
- Los 18 casos maliciosos de la primera ronda ahora se rechazan (ruptura de `<style>`, selectores múltiples, `@media`, `expression`, escapes, `javascript:` literal, atributo tras `/`).
- Los 6 resultados de ejemplos con los 3 packs siguen cumpliendo; `raw` sigue desactivado por defecto.
- Sigue sin verificarse la vista «Estilos» en navegador (solo SSR).
