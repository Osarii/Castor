# Prueba real de Castor `.sp`

Fecha: 11 de noviembre de 2026. Modelo: `gpt-6-sol`; CLI: `codex-cli 0.162.1`. Cada intento abrió una conversación efímera en una carpeta temporal aislada. Se usó `--sandbox workspace-write` para que el agente pudiera escribir allí. Las corridas fueron secuenciales. Los datos crudos están en `sp-prueba-resultados.jsonl`, sin rutas ni credenciales.

La prueba se detuvo conforme al presupuesto en **1.532.344 tokens de entrada**, tras **11 de 18 corridas**. No se midió Producto ni la segunda repetición de Contacto C. Esta muestra pequeña y desigual es preliminar: no permite establecer un ahorro general ni evaluar la tabla de precios.

## Resultados observados

Las cifras muestran media por corrida y rango. «Total» es entrada más salida; la entrada en caché ya está incluida en entrada. En el JSONL, caracteres de salida es el tamaño del último archivo escrito por el agente, no la suma de versiones intermedias.

| Condición | n | Entrada | Entrada en caché | Salida | Total | Intentos | Segundos | Cumplimiento |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| A `.sp` | 4 | 192.423 (111.443–296.667) | 170.016 (100.992–258.944) | 1.961 (645–3.709) | 194.384 (112.088–300.376) | 2,0 (1–3) | 64,1 (24,4–102,2) | 3/4 |
| B guía en prosa | 4 | 110.412 (88.466–143.550) | 100.096 (79.360–131.200) | 2.081 (1.600–2.604) | 112.492 (90.066–145.922) | 1,0 | 50,9 (41,0–60,0) | 4/4 |
| C JSON completo | 3 | 107.002 (66.978–141.923) | 93.483 (57.600–121.344) | 1.653 (1.247–2.187) | 108.655 (68.503–144.110) | 1,0 | 43,3 (36,2–54,2) | 3/3 |

`raw { }` apareció **3 veces en 4 corridas A**: una en Portafolio (sin cumplimiento) y una en cada Contacto. Supera el umbral de un tercio que cuestiona la utilidad del catálogo. Contacto exige correo, campo ausente del componente `form`; Producto, que exige una tabla, no llegó a medirse. A necesitó 2 ciclos de media, justo en el umbral señalado, mientras B tuvo consistencia mejor en las páginas observadas.

## Costo relativo y punto de equilibrio

La [tarifa oficial de `gpt-6-sol`](https://developers.openai.com/api/docs/models/gpt-6-sol) indica **US$2 por millón de tokens de entrada sin caché, US$0,20 por millón en caché y US$10 por millón de salida**: proporción **1 : 0,1 : 5**. Es un costo API equivalente para comparar mezclas de tokens, no necesariamente el cargo de una suscripción Codex. Aplicada a los eventos JSONL, la media por corrida fue, en Portafolio, **A US$0,106, B US$0,071, C US$0,066**; en Contacto, **A US$0,091 y B US$0,052**. C solo tuvo una corrida de Contacto (US$0,054).

En Portafolio, A ahorró de media **311 tokens de salida** frente a B, pero añadió **73.238 tokens de entrada** por corrida y tuvo un fallo. El ahorro de salida equivale a US$0,0031; el costo total medio subió unos US$0,0347. En Contacto, A usó más tokens tanto de entrada como de salida. **No se observó un punto de equilibrio** en las páginas medidas con conversaciones efímeras. B ganó en costo y cumplimiento en ambas páginas observadas; la variación entre repeticiones de A impide extrapolar esta diferencia.

El prompt A mide **1.917 caracteres** y su línea de catálogo **517 caracteres**. Su costo aislado es una *estimación* de unos **130 tokens por llamada** por caracteres/4; los eventos no separan el catálogo del resto del contexto. El catálogo se paga en cada conversación nueva. La caché abarata parte de la entrada, pero no la elimina. La salida `.sp` puede ser corta (550 caracteres en Portafolio A2) mientras el flujo completo cuesta más por contexto, herramientas y reintentos.

## Ejecución y límites

Se ejecutó `bun test` antes del montaje (87/87) y después de añadir las pruebas (89/89), `bun run sp:prueba --dry-run`, `bun run build`, `bun run sp:prueba` y `bun run sp:prueba:resumir` en `orchestor/desktop/ui`. El build pasó; el chunk de entrada fue **50,13 KB gzip** y el código de la prueba no entró al bundle. Los ejemplos `.sp` compilados cumplieron el validador en la prueba previa.

Hubo un piloto descartado por una política de solo lectura que impidió crear el archivo. Tras habilitar escritura solo en el scratchpad comenzó la medición registrada. En Portafolio A1, tres intentos no produjeron CSS validable; las otras diez corridas registradas sí cumplieron el validador. No se midió fidelidad visual, accesibilidad completa, comportamiento del formulario ni facturación real. El cumplimiento comprueba compilación y CSS en A, o CSS en B y C; no certifica todos los textos y controles pedidos.

SP-PRUEBA: INCOMPLETO
