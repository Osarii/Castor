# Instrucciones para el agente: bot de reuniones (castor-meet-bot)

Eres el agente de programación de un desarrollador que trabaja en Windows en el proyecto Weir/Castor. Lee este archivo completo antes de tocar nada. Lee también `LEEME-traspaso-bot-reuniones.md` (contexto) y `material/informe.md` (resultados de pruebas). Responde en español, sin jerga mexicana (el equipo es de Costa Rica).

## Objetivo

Construir un **copiloto que solo escucha** una entrevista entre un consultor (FDE) y el dueño de un negocio, y produce un **documento de requisitos con supuestos** en formato `weir.requirements/v1`. Ese documento alimenta después el plan de fases del motor de Weir.

Cadena a construir: audio (sistema + micrófono) -> transcripción local -> extractor (LLM) -> verificación de citas -> documento legible con casillas de confirmación.

## Reglas duras (no negociables)

1. **Sin APIs de pago.** El LLM se usa solo vía CLI de los agentes (`claude -p --tools "" --no-session-persistence --output-format json`) o modelos locales. No añadas claves de API al repo, a scripts ni a logs.
2. **Solo escucha.** No construyas voz sintética, bot que entre a llamadas (Meet/Zoom/Teams), ni uses OpenClaw. Anthropic ya lanzó Claude Meetings; no se compite ahí.
3. **No construyas** la base de conocimiento con embeddings (`material/mejoras-futuras.md`) hasta que el documento de requisitos esté validado.
4. **`confirmado` siempre es `false`** en la salida del modelo. Solo una persona lo confirma en la interfaz.
5. **Toda cita debe ser textual y contigua** (6 a 30 palabras) y pasar `verificar_citas.py`. Un ítem sin cita verificable se descarta, no se inventa.
6. No toques `orchestor/fiber/`, `orchestor/desktop/` ni `orchestor/server/` hasta que los pasos 1 a 4 funcionen. Tu código va en `bot-reuniones/` en la raíz de esta rama.
7. No subas audio ni transcripciones de clientes reales al repo. Antes de usar datos reales hay que revisar privacidad de la cuenta (Pro/Max entrenan por defecto salvo opt-out) y el NDA.
8. Commits pequeños, solo en la rama `castor-meet-bot`. No hagas push a `main` ni merge: lo decide Osariii. No borres nada fuera de tu carpeta.
9. Los Style Packs `.sp` están descartados: no los menciones ni los propongas.

## Datos del extractor (ya probado)

- Prompt: `material/prompt_requisitos.md` (v4). Úsalo tal cual como punto de partida; si lo cambias, repite las pruebas y anota el resultado.
- Salida esperada: `{"formato":"weir.requirements/v1","items":[{"tipo":"requisito|dolor|proceso|supuesto|pregunta_pendiente|fuera_de_alcance|contradiccion","texto":"...","cita":"...","cita2":"...","estado":"dicho|supuesto","confirmado":false,"pregunta":"...","criterio_aceptacion":"...","medible_por_motor":"si|no"}]}`
- Verificador: `python material/verificar_citas.py <transcripcion.txt> <extraccion.json>`
- Resultados previos (sintéticos): ferretería 57/57 citas y 3/3 contradicciones; panadería 3/3 sin falsos positivos; costo US$0,70 a 0,85 por corrida.
- Límite conocido: el verificador prueba que la cita existe, no que la conclusión se siga de ella ni que no se omitió algo.

## Tareas, en orden

1. **Captura de audio en Windows.** Loopback WASAPI (audio del sistema) mezclado con el micrófono, guardado a WAV de 16 kHz mono. Entrega: script `bot-reuniones/capturar.py` (o similar) con instrucciones de uso. Criterio: grabar 1 minuto de una llamada de prueba y reproducirlo.
2. **Transcripción local** con whisper.cpp (modelo `small`; probar `medium` si hay GPU). Entrega: `transcripcion.txt` y, si es posible, marcas de hablante. Criterio: similitud alta con un guion conocido (en el Mac se logró 97,4 % con `small` en CPU).
3. **Extractor portado a Windows** (script Python o PowerShell, no zsh) que reproduce la corrida de `material/correr_extractor_realista_v4.sh` y ejecuta siempre el verificador. Criterio: 100 % de citas verificadas sobre una transcripción de prueba.
4. **Documento legible** (HTML o PDF) agrupado por tipo, cada ítem con su cita, supuestos y preguntas pendientes destacados con la pregunta de confirmación, y casillas para que el humano confirme. El resultado de confirmar se guarda en JSON con `confirmado: true` solo donde la persona marcó.
5. **Entrevista real** de 15 a 20 minutos (con permiso) para validar. Reporta qué faltó y qué sobró.

Meta mínima del curso (entrega 2026-12-16): tareas 1 a 4 funcionando de punta a punta con una demostración.

## Cómo trabajar

- Antes de cada tarea, di en 3 líneas qué vas a hacer y cómo lo vas a probar. Después de cada tarea, deja una nota corta en `bot-reuniones/NOTAS.md`: qué hiciste, qué probaste, qué falló, qué falta.
- Si algo no está claro (formato esperado por el motor, dónde encaja el JSON en Weir), **pregunta al desarrollador**; no inventes. El diseño del flujo de fases está en `orchestor/docs/fases-diseno.md` en la rama `main` de la copia de Osariii; si no lo ves, pídelo.
- Informa fallos con el resultado real. Nada de «debería funcionar»: ejecuta y muestra la salida.
