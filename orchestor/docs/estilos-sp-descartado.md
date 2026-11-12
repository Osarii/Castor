# Por qué se retiró el formato `.sp`

Decisión del 11 de noviembre de 2026. `.sp` («Style Pack compacto») era un formato de texto con un compilador determinista: el agente escribía una especificación corta (`hero titulo="…" | footer`) y el compilador generaba el HTML y el CSS. La idea era **ahorrar tokens de salida** al agente de frontend. La medición real no lo confirmó, y el costo de mantenerlo era alto.

## Qué se midió

Prueba real con `gpt-6-sol` (CLI `codex-cli 0.162.1`), conversaciones efímeras y corridas secuenciales. El informe completo y los datos crudos están en `informes/sp-prueba.md` y `informes/sp-prueba-resultados.jsonl` (rama `claude/castor-estilos`). Se detuvo por presupuesto tras **11 de 18 corridas** (1.532.344 tokens de entrada), así que es una muestra pequeña y desigual: sirve para descartar, no para fijar un ahorro general.

| Condición | n | Entrada media | Salida media | Intentos | Cumplimiento |
|---|---:|---:|---:|---:|---:|
| A `.sp` | 4 | 192.423 | 1.961 | 2,0 | 3/4 |
| B guía en prosa | 4 | 110.412 | 2.081 | 1,0 | 4/4 |
| C JSON completo | 3 | 107.002 | 1.653 | 1,0 | 3/3 |

Costo medio por corrida con la tarifa de `gpt-6-sol` (US$2 / 0,20 caché / 10 salida por millón): en Portafolio, A US$0,106 contra B US$0,071 y C US$0,066; en Contacto, A US$0,091 contra B US$0,052.

## Por qué no fue viable

1. **El ahorro de salida es mínimo y se paga con entrada.** En Portafolio `.sp` ahorró unos 311 tokens de salida frente a la guía en prosa (≈ US$0,003) pero añadió 73.238 tokens de entrada por corrida. No se observó punto de equilibrio.
2. **El catálogo se paga en cada llamada.** La firma de componentes del pack (~517 caracteres, unos 130 tokens estimados) viaja en cada conversación nueva; la caché lo abarata pero no lo elimina.
3. **Los agentes se salen del formato.** `raw { }` apareció en 3 de las 4 corridas A, por encima del umbral de un tercio que se había fijado para decidir si el catálogo servía. Faltaban campos reales (Contacto exige correo y el componente `form` no lo tiene; Producto exige una tabla).
4. **Más ciclos y más fallos.** A necesitó 2 intentos de media contra 1 de B y C, y fue la única condición con un fallo de cumplimiento.
5. **Costo de mantenimiento.** Parser, compilador, convertidor, validador de packs, CLI, scripts de medición y una pestaña de interfaz: unas 2.600 líneas de código y pruebas, más tres packs reescritos en un segundo formato, para un beneficio no demostrado.

Límites de la prueba: no se midió Producto ni la segunda repetición de Contacto C, ni fidelidad visual, accesibilidad completa, comportamiento del formulario ni facturación real.

## Qué queda y qué lo reemplaza

- **Se conserva el candado de seguridad.** El validador de HTML y CSS libres (`validarHtml`, `validarCss`, `validarHtmlLibre`) y `escaparHtml` se movieron a `src/lib/estilos/plantillas/` con sus pruebas: lista blanca de etiquetas y atributos, URLs con esquema permitido (rechaza `javascript:` ofuscado) y CSS sin `@import`, `url()` ni expresiones.
- **Los tres packs son datos planos** en `src/lib/estilos/packs.js` (idénticos a los que producía la conversión). `variables_css` reemplaza al mapa de tokens que se leía del `.sp`.
- **Plantillas zip con marcadores** (`plantillas/plantilla.js`): el zip trae solo `plantilla.json` e `index.html` con `{{campo}}`; el agente devuelve un JSON pequeño, los valores se escapan como texto y el documento final pasa por `validarHtmlLibre`. Se leen en memoria y se rechazan zip-slip, zip64, cifrado, enlaces simbólicos, duplicados y bombas de descompresión.
- **Lo que se quitó:** `src/lib/estilos/sp/` completo, `scripts/packs-a-sp.js`, los scripts `sp:*` de `package.json`, la pestaña «Compilador de páginas .sp» de la vista Estilos y las líneas de `.sp` del prompt de estilo.

La historia de git conserva todo el código retirado (último commit con `.sp`: ver `git log -- orchestor/desktop/ui/src/lib/estilos/sp`).
