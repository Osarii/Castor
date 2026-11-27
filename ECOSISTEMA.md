# Ecosistema Quimera — de la entrevista al piloto

Guardado el 2026-11-17 para retomarlo después; queda pendiente pasarlo a PDF con dibujos.
Estado de cada paso: ✅ funciona hoy · 🟡 hecho, falta probar o conectar.

## Dibujo 1 · PC con Windows (bot de reuniones, `~/Documents/weir-reuniones/castor-bot`)

| Paso | Qué pasa | Pieza | Estado |
|---|---|---|---|
| 1. Entrevista grabada | Graba dos pistas: la del FDE y la del empresario | `capturar.py` | 🟡 sin probar con una grabación real en Windows |
| 2. Transcripción | Etiqueta quién habla y descarta el eco | `reuniones.py procesar-pistas` | 🟡 igual que el paso 1 |
| 3. Requisitos y contradicciones | Cada uno con su cita verificada y un selector de «cuál vale» | extractor, `verificar_citas.py`, `segunda_pasada.py` → `requisitos.json` | ✅ 42 pruebas y corridas reales (ferretería, panadería) |
| 4. Borrador S0 | Resumen de hasta 1200 caracteres más preguntas para el cliente | `borrador_s0.py` | ✅ |

## Dibujo 2 · App Quimera (Mac o Windows) + servidor Quimera (en la PC)

| Paso | Qué pasa | Pieza | Estado |
|---|---|---|---|
| 5. Llega a la app | «Llegó la transcripción…»: Quimera deja el proyecto preparado | `prototipo/` (Propuesta) | 🟡 con datos de ejemplo; el bot todavía no envía nada |
| 6. Quimera busca casos parecidos | Biblioteca privada; similitud ≥ 0,62 = hay caso, si no «No encontramos un caso parecido» | buscador Go `/search` | 🟡 funciona, pero no devuelve el coseno (falta para el umbral) |
| 7. Crear proyecto con un clic | Aparece en el lienzo con la entrevista y los requisitos conectados | `prototipo/` (lienzo) | 🟡 prototipo |

## Dibujo 3 · De la solución al piloto

| Paso | Qué pasa | Pieza | Estado |
|---|---|---|---|
| 8. Siguiente reunión | Aclarar las contradicciones (el Panel muestra las preguntas) | `prototipo/` (Panel) | 🟡 prototipo |
| 9. Solución | Weir arma la solución con agentes y consulta a Quimera | Weir/Fiber (Rust), puente `WEIR_PUENTE_CASTOR` | 🟡 existe, pero no está unido a la app |
| 10. Piloto | Lanzar desde el lienzo | botón «Lanzar» | 🟡 solo visual |
| 11. Caso guardado en Quimera | El caso resuelto entra a la biblioteca: la próxima vez sí aparece (↻ vuelve al paso 6) | buscador | 🟡 el buscador guarda y busca casos; falta el botón en la app |

## Qué falta conectar (tarea para Gemini)

1. Un formato común para una «sesión de entrevista»: transcripción con las dos pistas, requisitos, contradicciones, cliente y dispositivo. El bot la envía a Quimera.
2. Ampliar el API de Quimera: cuenta (rama `claude/castor-cuentas`), dispositivos, proyectos, bandeja de sesiones y similitud en `/search`.
3. Que la app hable con Quimera desde Rust (con el token guardado de forma segura) y llene `src/lib/servicios/` con datos reales.
4. Pruebas de punta a punta con `sesiones/demo` y `ferreteria`. La prueba con una grabación real necesita la PC encendida.
