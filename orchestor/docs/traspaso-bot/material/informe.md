# Informe: extractor de requisitos con entrevista sintética (2026-11-16)

Material: guion y audio hechos por otra IA (ElevenLabs), transcrito con whisper.cpp `small` en CPU (97,4 % de similitud con el guion). Una corrida de `claude -p --tools ""`, costo real **US$0,83**. Clave generada por la otra IA, **después** del guion (menos fiable que una previa).

## Resultado
- 93 ítems, **93/93 citas textuales verificadas**.
- Tipos: 48 requisito, 16 proceso, 13 pregunta pendiente, 12 dolor, 4 supuesto.

## Contra la clave
| Categoría | Encontrado | Notas |
|---|---|---|
| Requisitos (8 grupos) | 8/8 | Partidos en ~35 ítems finos; no es error, es granularidad |
| Dolores (4) | 3/4 | Omitió «arroz quemado» (la dueña dice que es cosa de ellos; omisión razonable) |
| Supuestos (3) | 3/3 en contenido, 1/3 en tipo | «Solo nosotros entramos» salió como requisito; «avisar al cliente» como pregunta pendiente |
| Contradicciones (2) | 2/2 | Volumen 25 vs 40 y bot de WhatsApp (queda «para más adelante») |
| Preguntas sin respuesta (2) | 2/2 | |
| Restricciones (2) | 2/2 | Presupuesto ₡600 000 y plazo 15 dic |
| Relleno (2) | 0 extraído | Bien: gato y televisión se ignoraron |

## Omitido
Prácticamente nada de la clave. Lo único: el dolor del arroz (criterio defendible).

## Inventado o con salto (la cita existe, pero no respalda la conclusión)
- Ítems 77 y 78 («se da por hecho» que Jorge usa el mismo teléfono y que el teléfono de la dueña es Android): las citas no dicen eso. Son suposiciones del modelo presentadas como supuestos de la dueña.
- Ítem 83 («no está claro el criterio de orden de cocina»): la cita solo dice «en qué orden»; la ambigüedad es del modelo.
- Ítem 88 (rol del esposo sin definir): cita débil.
- Varios ítems «Fuera del alcance» salieron como `requisito`; deberían tener un tipo propio (`fuera_de_alcance`).

## Lo que NO demuestra
- Es una entrevista sintética, más ordenada que una real; el resultado es optimista.
- La clave la escribió una IA después de ver el guion, y es menos exhaustiva que el guion (el extractor encontró roles, seguridad, alcance excluido, piloto, etc. que la clave no lista; eso no es invento).
- Las citas verificadas no garantizan que el ítem se siga de ellas: ~4 de 93 mostraron salto.

## Qué ajustar
1. Añadir el tipo `fuera_de_alcance` y pedir agrupar requisitos de la misma función.
2. Para `supuesto`, exigir que la cita **contenga** lo que se da por sentado; si no, descartar.
3. Segunda pasada (otro modelo o revisión humana de una muestra) para juzgar si la cita respalda el ítem.
4. Probar con una transcripción de reunión real (exportada de Meet/Fireflies, etc.) antes de pensar en voz o bot.

## Segunda corrida (prompt v2: fuera_de_alcance, agrupar, supuestos y preguntas estrictos)
Costo US$0,86. 78 ítems, **78/78 citas verificadas** (antes 93). Tipos: 34 requisito, 15 proceso, 9 dolor, 9 fuera_de_alcance, 9 pregunta_pendiente, 2 supuesto.
- Desaparecieron los saltos de v1 (supuestos 77 y 78 inventados, ítem 83, ítem 88).
- «Fuera de alcance» ya tiene tipo propio (9 ítems), y requisitos 48 → 34.
- Supuestos quedaron en 2 (ambos con cita que contiene el «supongo» o «¿verdad?»); el tercero de la clave («avisar al cliente») sigue como pregunta pendiente, que es razonable.
- Pendiente: repetir con la entrevista realista y desordenada (prompt en la carpeta de notas de la sesión).

## Tercera corrida: entrevista realista (ferretería, 3 voces, 18 min, 2 776 palabras)
Transcripción whisper `small` (CPU): 98,8 % de similitud con el guion. Prompt v2. Costo US$0,70. Clave escrita por la otra IA junto con el guion (abierta solo después de la corrida).
Resultado: **57 ítems, 57/57 citas verificadas**. Tipos: 21 requisito, 11 proceso, 10 dolor, 7 fuera_de_alcance, 5 pregunta_pendiente, 3 supuesto.

| Categoría de la clave | Resultado |
|---|---|
| Necesidades N1–N9 | **9/9**, incluida N8 (firma de entrega, dicha una sola vez dentro de una anécdota, prioridad crítica) |
| Supuestos S1–S4 | 4/4 en contenido; S4 (capacitación a cargo de la hija) salió como requisito no funcional, no como supuesto |
| Contradicciones C1–C3 | **1/3 señalada como contradicción** (C2, plazos de crédito). C1 (Excel diario vs miércoles) quedó solo como proceso con lo que dice la encargada; C3 (una computadora vs varios equipos) quedó como requisito sin marcar el choque |
| Pospuestas P1–P3 | 3/3 como fuera_de_alcance (+4 rechazos más: catálogo visual, precios automáticos, semáforo, facturación) |
| Preguntas sin respuesta Q1–Q3 | 3/3 |
| Restricciones R1–R2 | 2/2 (+ mensualidad clara) |
| Aportes adicionales (validar pagos, limpiar datos, ventas de prueba) | 3/3 |
| Dolores D1–D5 (gotera, camión, lluvia, espalda, cierre) | 0/5: son desvíos sin relación con el sistema; omitirlos es lo deseable. Sí extrajo 10 dolores relevantes que la clave no lista (Excel desfasado, costos cambiantes, etc.) |
| Desvíos largos | No extraídos (bien) |

Omitido real: solo las contradicciones C1 y C3 como tales. Inventado: no encontré ninguno en una lectura de los 57; los más interpretados son el 34 (sin hardware nuevo) y el 54 (transición gradual).
Conclusión: con v2 el extractor aguanta una conversación desordenada. Punto débil concreto: detectar contradicciones entre hablantes que no se citan en el mismo ítem. Ajuste candidato: pedir un ítem `pregunta_pendiente` por cada par de citas que se contradicen.
Límites: sigue siendo sintética, audio limpio, y clave de otra IA.

## Cuarta corrida: entrevista realista con prompt v3 (tipo `contradiccion` con `cita2`, 2026-11-16)
Cambio: regla 7 pide cruzar afirmaciones entre voces y dentro de una misma voz en momentos distintos; cada contradicción lleva `cita` y `cita2`, y `verificar_citas.py` verifica ambas (y que sean distintas). Prompt v2 guardado como `extractor/prompt_requisitos_v2.md`. Salida: `realista/extraccion_v3.json`. Costo real **US$0,47** (una corrida).
Resultado: **54 ítems, 54/54 citas verificadas** (más las 3 `cita2`). Tipos: 22 requisito, 9 proceso, 8 dolor, 6 fuera_de_alcance, 3 pregunta_pendiente, 3 supuesto, 3 contradiccion.

| Clave | v2 | v3 |
|---|---|---|
| C1 (Excel diario vs miércoles) | proceso suelto | **detectada** (ítem 34, citas del dueño y de la hija) |
| C2 (plazos de crédito) | detectada | **detectada** (ítem 10) |
| C3 (una computadora vs teléfonos a la vez) | requisito sin marcar | **detectada** (ítem 30; además el ítem 31 recoge el requisito de consulta remota) |
| Necesidades N1–N9 | 9/9 | 9/9 (ventas, búsqueda por sinónimos, unidades, proveedores, costos, roles, cotizaciones, crédito, pagos, firma de entrega) |
| Pospuestas P1–P3 | 3/3 | 3/3 |
| Preguntas Q1–Q3 | 3/3 | 3/3 |

Falsas contradicciones: ninguna; las 3 coinciden con C1–C3 y las citas respaldan cada choque. Observaciones menores: la `cita2` de C3 («No son computadoras, pero sí estarían viendo a la vez») es la parte más débil, aunque válida; C2 aparece también como dolor (ítem 12), duplicado leve; se dejaron de listar 1–2 fuera_de_alcance de v2 (7 → 6) y los ítems bajaron de 57 a 54 sin perder necesidades.
Conclusión: con una sola corrida, 3/3 contradicciones (antes 1/3) sin regresiones visibles. Es una sola muestra sobre la misma entrevista para la que se afinó el prompt: antes de darla por buena, probar una segunda entrevista sintética distinta (idealmente con una entrevista sin contradicciones, para medir falsos positivos).

## Quinta corrida: segunda entrevista sintética, panadería (prompt v3, 2026-11-16)
Entrevista nueva (Panadería y Repostería Dulce Trigo, Santo Domingo de Heredia; 3 voces; 81 líneas, 2 969 palabras; sin etiquetas de hablante). Guion y clave hechos por otra IA con un prompt que sembraba 3 contradicciones reales y 2 falsas. La clave se abrió **después** de la corrida. Una sola corrida, costo **US$0,42**. Salida: `panaderia/extraccion_v3.json`.
Resultado: **38 ítems, 38/38 citas verificadas** (más las `cita2`). Tipos: 14 requisito, 7 dolor, 4 proceso, 4 contradiccion, 3 pregunta_pendiente, 3 supuesto, 3 fuera_de_alcance.

| Clave | Resultado |
|---|---|
| Contradicciones reales (3): inventario diario vs domingos; una licencia vs tablet y celulares; adelanto 50 % «sin excepciones» vs cafeterías y doña Tere | **3/3** (ítems 13, 11 y 7), con las dos citas correctas |
| Falsas contradicciones (2) | **1 de 2 evitada**: retiro en tienda vs ruta de buseta no se marcó (bien). Los precios de queques (ítem 28) **sí se marcó como contradicción**, aunque el texto del ítem reconoce que la aclaración posterior la resuelve en parte (vitrina vs tabla de fondant): falso positivo suave |
| Necesidades (9) | 9/9 (ficha de pedido, tope de capacidad, pagos/SINPE, hoja de producción, recetas con descuento, notificación de cambio de hora dicha de pasada en una anécdota, hoja de ruta de buseta, costo y margen, calendario y cierre diario) |
| Pospuestas (3) | 3/3 como fuera_de_alcance (factura electrónica, tienda web, puntos) |
| Supuestos (3) | 3/3 (recordatorios por WhatsApp, funcionamiento sin internet, migración de datos) |
| Preguntas sin respuesta (3) | 3/3 (medida del tope, devoluciones, cancelaciones) |
| Restricciones | 2/2 (15 de enero, ₡2 400 000) |
| Desvíos (inundación, partido) | No extraídos (bien) |

Errores menores: el ítem 31 (supuesto de migración) dice que «el proveedor» digitará los datos, cuando en la entrevista es el equipo consultor; la cita sí respalda el supuesto, la palabra es del modelo. El resto de los 38 no mostró saltos.
Conclusión: la mejora de v3 se sostiene en una entrevista distinta (3/3 contradicciones reales, sin pérdidas en el resto). Punto débil nuevo: una discrepancia que los propios hablantes aclaran se marca como contradicción (1 falso positivo de 2 posibles). Ajuste candidato: añadir a la regla 7 que, si la transcripción muestra que las dos afirmaciones se refieren a cosas distintas y se aclara, no es contradicción (a lo sumo un dolor o una pregunta), y probarlo; esa prueba costaría otra corrida y no se hizo.
Límites: sigue siendo sintética, la clave es de otra IA, y con solo 2 falsas contradicciones el dato de falsos positivos es muy pequeño.

## Sexta corrida: panadería con prompt v4 (excluye discrepancias aclaradas, 2026-11-16)
Cambio en la regla 7: no es contradicción cuando la conversación aclara que las dos afirmaciones hablan de cosas distintas (otro producto, lista, cliente o época) y los hablantes lo aceptan; si la discrepancia sigue vigente tras la aclaración, sí lo es. Prompt v3 guardado como `extractor/prompt_requisitos_v3.md`. Misma transcripción (`panaderia/`), salida `extraccion_v4.json`, costo **US$0,47**.
Resultado: 38 ítems, 38/38 citas verificadas, 3 contradicciones, que son exactamente las 3 reales de la clave (adelanto 50 %, una licencia vs tablet y celulares, inventario diario vs domingos). El falso positivo de los precios **desapareció**: ahora la tabla de fondant desactualizada sale como dolor (ítem 28) y el costo/margen como requisito. Se mantuvo el resto (3 pospuestas, 3 supuestos, 3 preguntas, 14 requisitos; la falsa de retiro/buseta tampoco se marcó).
Límites: una sola corrida (los modelos varían entre corridas); v4 no se volvió a probar con la ferretería, donde v3 daba 3/3, para confirmar que la nueva cláusula no esconde contradicciones reales (la de C2/plazos de crédito se parece a «excepciones» y es la más expuesta). Antes de dar por buena la v4, repetir esa prueba (≈US$0,5) o una tercera entrevista.

## Séptima corrida: ferretería con prompt v4 (comprobación de regresión, 2026-11-16)
Misma transcripción de la ferretería, prompt v4, salida `realista/extraccion_v4.json`, costo **US$0,51**.
Resultado: 61 ítems, 61/61 citas verificadas, 0 citas fuera de rango. **3 contradicciones = C1, C2 y C3** (Excel diario vs miércoles; una computadora vs teléfonos a la vez; plazos de crédito de 15 días vs 30 y 8). La nueva cláusula no escondió ninguna. Pospuestas (lector/balanza, tienda en línea, puntos), preguntas (equivalencias, autorización de crédito, mercadería dañada), 8 fuera_de_alcance y 3 supuestos se mantuvieron.
Balance de v4: ferretería 3/3 (v2: 1/3), panadería 3/3 reales y 0 falsos positivos (v3: 1). Tamaño de muestra: 2 entrevistas, 1 corrida cada una, ambas sintéticas y con clave de otra IA; las contradicciones sembradas son de formato muy parecido, así que no demuestra que funcione con una conversación real. Siguiente paso razonable: una entrevista real (Meet/Fireflies) sin clave previa, revisada a mano.

## Octava corrida: texto real, entrevista al dueño del Restaurante El Obrero (prompt v4, 2026-11-16)
Material: entrevista real de estudiantes de la UPR a Luis Ortiz, publicada en Forum Empresarial 22(2), 2017 ([PDF en Redalyc](https://www.redalyc.org/pdf/631/63154910007.pdf)). Descargada (14 páginas, 167 KB), convertida con PDFKit del sistema y limpiada (sin etiquetas de hablante, notas al pie ni encabezados): `real/transcripcion.txt`, 60 intervenciones, 2 644 palabras. Texto editado para publicación, no habla espontánea, y la entrevista trata de la trayectoria del dueño, no de un sistema. Sin clave: revisión manual. Costo **US$0,25**.
Resultado: **19 ítems, 19/19 citas verificadas, 0 contradicciones, 0 requisitos, 0 supuestos.** Tipos: 9 proceso, 7 dolor, 1 pregunta_pendiente, 2 fuera_de_alcance.
Revisión manual:
- **Sin invención de requisitos de software:** correcto, el texto no los contiene; el extractor no los fabricó.
- **Sin contradicciones inventadas:** el único candidato real es «14 empleados» (en una respuesta) frente a «16 empleados, contándonos mi hija y yo» (en otra); son compatibles (14 + dueño + hija) y no se marcó. Bien.
- **Pregunta pendiente (ítem 6):** el dueño dice que el ingreso neto anda «cerca del millón de dólares» sin precisar período; es una ambigüedad real del texto.
- **Dudoso:** los 2 `fuera_de_alcance` (no expandir, no abrir otro negocio de comida) son preferencias del dueño, no pedidos rechazados para un sistema; se acepta pero es lectura generosa del tipo. Algunos «dolor» (como los problemas diarios con empleados y suplidores) son generales, no aplicables a un sistema.
Conclusión: sobre un texto real sin requisitos, el extractor se mantuvo conservador: 0 contradicciones falsas, 0 requisitos inventados y todas las citas literales. No mide cuántas contradicciones reales detecta en una reunión real, porque este texto no sembraba ninguna.
Estado global: 3 de 3 contradicciones reales en dos entrevistas sintéticas distintas con v4 y 0 falsos positivos en panadería y en el texto real. Falta una reunión real de levantamiento de requisitos, con contradicciones reales, para validar la detección.
