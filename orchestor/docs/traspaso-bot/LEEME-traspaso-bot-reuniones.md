# Traspaso: el bot de reuniones (copiloto que escucha)

Fecha: 2026-11-16. Quien lo recibe trabaja en Windows. Plazo del curso: entrega el 2026-12-16.

## 0. Qué hay en esta rama (`castor-meet-bot`)

La rama sale de `main` (motor de Weir ya integrado, incluidos `fiber uso` y los avisos en compuertas) y **solo añade documentación** en `orchestor/docs/traspaso-bot/`. No hay código del bot todavía: lo construyes tú.

| Archivo | Para qué sirve |
|---|---|
| `LEEME-traspaso-bot-reuniones.md` | Este documento: contexto, decisiones y tareas. |
| `material/prompt_requisitos.md` | Prompt v4 del extractor. Punto de partida; no lo cambies sin repetir las pruebas. |
| `material/verificar_citas.py` | Comprueba que cada cita existe literal en la transcripción. Uso: `python verificar_citas.py transcripcion.txt extraccion.json` |
| `material/correr_extractor_realista_v4.sh` | Ejemplo de corrida (zsh de Mac). Hay que portarlo a Windows. |
| `material/informe.md` | Resultados y mediciones de las pruebas sintéticas. |
| `material/mejoras-futuras.md` | Ideas para después (base de conocimiento con embeddings). No construir aún. |

**Cómo empezar:**
1. `git fetch origin castor-meet-bot && git switch castor-meet-bot`, y lee este documento completo.
2. Lee `material/informe.md` para saber qué se probó y qué no.
3. Crea tu código en una carpeta nueva dentro de esta rama (por ejemplo `bot-reuniones/`), sin tocar `fiber/` ni `desktop/` hasta que el documento de requisitos funcione.
4. Haz commits pequeños en esta rama. Quien la integre a `main` es Osariii.
5. Para ver cómo encaja con el motor, mira `orchestor/docs/fases-diseno.md` si existe en tu copia; si no, pregúntale a Osariii.

## 1. Qué es Weir y dónde encaja el bot

Weir/Castor es una herramienta para el FDE (consultor que va a empresas). Flujo completo:

entrevista con el empresario → **requisitos con supuestos** → investigación previa → plan de fases con compuertas → construcción (motor) → entrega.

El humano decide qué se construye; Weir no inventa productos por su cuenta. El motor de construcción ya existe (Rust + Tauri/Svelte, en el repo `Osarii/Castor`, rama `main`). **La parte de entrevista es lo que falta y es lo que te toca.**

## 2. Qué se decidió (y qué NO hacer)

- Anthropic lanzó Claude Meetings (10-nov-2026, solo Google Meet, planes Team/Enterprise). Competir con un bot que se une a reuniones no tiene sentido.
- Decisión: **copiloto que solo escucha**. Captura el audio localmente, lo transcribe y produce un **documento de requisitos con supuestos**. Ese documento alimenta a Weir.
- **No construir todavía:** voz sintética, bot que entre a llamadas, OpenClaw como base (descartado), base de conocimiento con embeddings (ver `material/mejoras-futuras.md`, es para después y solo si el documento sirve).
- **Sin APIs de pago.** Se usan los CLI de los agentes (`claude -p`) y modelos locales.
- Los Style Packs `.sp` están descartados; no los toques.

## 3. Qué ya está probado

Hay un extractor que toma una transcripción y devuelve un JSON `weir.requirements/v1`.

- `material/prompt_requisitos.md`: prompt v4. Cada ítem lleva una **cita textual** de 6 a 30 palabras; `confirmado` siempre es `false` (solo una persona confirma); tipos: requisito, dolor, proceso, supuesto, pregunta_pendiente, fuera_de_alcance, contradiccion.
- `material/verificar_citas.py`: comprueba por script que cada cita aparece literal en la transcripción.
- `material/correr_extractor_realista_v4.sh`: ejemplo de corrida (es zsh de Mac; en Windows hay que portarlo a PowerShell o Python). Idea: concatenar prompt + transcripción, pasar por `claude -p --tools "" --no-session-persistence --output-format json`.
- Resultados (detalle en `material/informe.md`): transcripciones sintéticas (guion y audio hechos por otra IA), ferretería 57/57 citas y 3/3 contradicciones, panadería 3/3 sin falsos positivos; cada corrida cuesta entre US$0,70 y US$0,85. También se probó con 2 videos reales de YouTube (100 % de citas verificadas).
- Transcripción: whisper.cpp con el modelo `small`. En el Mac Intel hubo que usar solo CPU (`-ng -nfa`) porque la GPU Metal daba basura.

## 4. Límites conocidos (sé honesto con esto en la demo)

- Las citas verificadas prueban que el texto existe, **no** que la conclusión se siga de la cita, ni miden lo que el extractor omitió.
- Nunca se probó con una **entrevista real**; todo es sintético o de videos. Falta una entrevista real de 15-20 min.
- Privacidad: antes de usar datos de un cliente real hay que revisar la cuenta (Pro/Max entrenan por defecto salvo opt-out) y el NDA.

## 5. Qué tienes que construir (en orden)

1. **Captura de audio local en Windows.** Equivalente a BlackHole del Mac: capturar el audio del sistema (loopback WASAPI) + micrófono, guardarlo en un archivo.
2. **Transcripción local.** whisper.cpp en Windows (el modelo `small` o `medium` en CPU/GPU). Salida: `transcripcion.txt` con quién habla si es posible (los hablantes ayudan a detectar contradicciones).
3. **Extractor.** Portar el script al flujo de Windows, usando el prompt v4 tal cual como punto de partida. Correr el verificador de citas siempre.
4. **Documento de requisitos legible**, para el FDE: lista agrupada por tipo, cada ítem con su cita, los supuestos y preguntas pendientes bien visibles con la pregunta para confirmarlos, y casillas para que el humano confirme.
5. **Conexión con Weir.** El JSON `weir.requirements/v1` es la entrada para el plan de fases. Revisa `orchestor/docs/fases-diseno.md` en el repo para ver cómo se espera.
6. **Una entrevista real** de 15-20 min con alguien (puede ser un conocido con un negocio), con su permiso, para validar el documento.

Meta mínima para el curso: pasos 1 a 4 funcionando de punta a punta con una demostración.

## 6. Pendientes de ajuste del extractor

- Subir la detección de contradicciones entre hablantes en reuniones desordenadas y reales.
- Medir lo omitido: una clave (lista de necesidades) escrita **antes** del guion es más fiable que una generada después.

## 7. Notas

- Repo: `https://github.com/Osarii/Castor`, rama `main` (ya incluye `fiber uso` y avisos en compuertas).
- La carpeta `weir-reuniones` (whisper compilado, audios de prueba) está en el Mac de Osariii y no va en el repo; compártela solo si hace falta.
- No pegues claves de API en el repo ni en chats.
