# Informe para Fable 5.2: Castor `.sp` (auditoría + prueba real de costo)

Rama `claude/castor-estilos`. Commits de Codex: 06087df, 7850789 (packs autocontenidos), c40bf78 (validador seguro), 9907c98, efe326e (montaje de prueba). Sin merge ni push.

## 1. Auditoría de packs autocontenidos: APPROVED (tras una ronda de corrección)
- Ronda 1: CORRECTION NEEDED. El validador aceptaba packs maliciosos: ruptura de `</style>`, selectores múltiples (`.sp-a,body`), reglas en `@media`, `expression()`/escapes CSS, `javascript:` literal en `href`, atributo tras `/`.
- Ronda 2 (c40bf78): los 18 casos se rechazan. `bun test` 87/87 (antes 76); build: entrada 50,13 KB gzip (límite ~60); 2 ejemplos × 3 packs cumplen el validador; `raw { }` desactivado por defecto.
- Sin verificar: la vista «Estilos» en navegador (solo SSR).

## 2. Prueba real de costo (modelo gpt-6-sol, `codex exec`, tarifa US$2 / 0,20 / 10 por millón: entrada / caché / salida)
Condiciones: A = prompt `.sp` con catálogo; B = guía en prosa; C = JSON completo. 17 de 18 corridas (falta Contacto C rep. 2).

| Cond. | n | Costo/corrida US$ | Cumple validador | `raw` | Entrada media | Sin caché media |
|---|---:|---:|---:|---:|---:|---:|
| A `.sp` | 6 | 0,126 | 4/6 | 5/6 | 249.756 | 28.636 |
| B prosa | 6 | 0,063 | 6/6 | 0 | 113.158 | 10.886 |
| C JSON | 5 | 0,057 | 5/5 | 0 | 91.399 | 11.962 |

Por página (A / B / C, US$): Portafolio 0,106 / 0,071 / 0,066; Contacto 0,091 / 0,052 / 0,054; Producto 0,182 / 0,066 / 0,049.

## 3. Conclusión
- `.sp` NO ahorra: cuesta ~2× la guía en prosa, cumple menos y casi siempre necesita `raw`. La guía en prosa gana o empata en todas las páginas.
- Causa: el costo lo domina el contexto fijo del agente (67 k–406 k tokens de entrada, ~89 % en caché); el catálogo pesa ~130 tokens y la salida `.sp` ahorra ~300 tokens (~US$0,003). Los reintentos repiten ese contexto.
- Cuando `.sp` acierta al primer intento (Portafolio A2) cuesta US$0,048, menos que B y C: el problema es la fiabilidad, no el tamaño.
- Catálogo estrecho: Contacto necesita campo de correo que `form` no tiene; Producto necesita tabla de precios.
- Ventajas no medidas: determinismo, versionado, validación y seguridad de packs.

## 4. Límites
Muestra de 2 repeticiones; variación de A (US$0,048–0,206) mayor que algunas diferencias; «cumple» solo valida compilación/CSS (no fidelidad visual ni accesibilidad); costo API equivalente, no facturación real; tope de la tanda 1 contaba caché (corregí a «sin caché» en `ejecutar.js`, sin commit; Producto se midió aparte).

## 5. Decisión pendiente
Posicionar `.sp` por consistencia/seguridad, no por ahorro. Si se insiste en ahorro: ampliar el catálogo (form con correo, tabla), repetir con más corridas y mejorar la tasa de acierto al primer intento. Archivos: `informes/veredicto-sp-prueba.pdf`, `informes/sp-prueba.md` (en `informes/` de la raíz del worktree), `sp-prueba-resultados.jsonl`, `sp-prueba-producto.jsonl`.
