---
name: project-bot-reuniones-2026-11-16
description: "Investigación 2026-11-16 del bot de reuniones del FDE: Anthropic sacó Claude Meetings; decisión de reducir a copiloto que escucha; prueba con 2 videos hecha; falta una entrevista real"
metadata:
  node_type: memory
  type: project
  originSessionId: cb40395f-40f2-4047-8a76-465e7f84a770
  modified: 2026-11-18T16:38:41.603Z
---

Estado al 2026-11-16 (sin PC; plazo del curso: ~1 mes, o sea mediados de diciembre).

**Investigado (fuentes de prensa/blogs, no los textos oficiales):** Claude Meetings (beta, 10-nov-2026, solo Google Meet, planes Team/Enterprise, bloquea externos por defecto); OpenClaw tiene plugins para Meet/Zoom/Teams desde Chrome; Qwen3-TTS (0.6B ~4 GB, 1.7B ~6-8 GB VRAM, español, streaming); Coucou resultó ser un notch para Claude Code, no sirve. Anthropic dejó de cubrir con la suscripción Pro/Max el uso en arneses de terceros como OpenClaw (4-abr-2026); Claude Code sí está cubierto. Pro/Max entrenan por defecto salvo opt-out.

**Decisión (con la opinión de Fable 5.2, que el usuario pegó):** reducir el alcance a un **copiloto que solo escucha** (captura de audio local, p. ej. BlackHole en Mac), cuyo producto es el documento de requisitos con supuestos que alimenta a Weir. Sin voz ni unidor de reuniones; OpenClaw descartado como base. La voz queda para después y solo si el documento sirve.

**Prueba hecha:** 2 transcripciones de YouTube (tienda online ~44 ítems; charla pymes ~41 ítems) por `claude -p --tools ""` con citas textuales obligatorias; 100 % de citas verificadas por script. No mide lo omitido ni que la conclusión se siga de la cita; ninguno es una entrevista de requisitos real. Diseño escrito en `orchestor/docs/entrevista-diseno.md` (sin commit). Los archivos de prueba están en el scratchpad temporal de esa sesión (pueden borrarse).

**Pendiente:** una entrevista real propia de 15-20 min (el usuario eligió esta vía el 2026-11-16), transcrita con whisper.cpp en el Mac; revisar privacidad de la cuenta y NDA antes de usar datos de un cliente; el usuario no quiere escribir listas de referencia a mano (le da pereza).

**Cadena de sesiones (2026-11-17/18):** la sesión «Entrevista real para el bot de reuniones» (local_8bebd567) generó por su cuenta una cadena de ~13 sesiones hijas (extractor de contradicciones, revisión de Codex y Gravity, calibración de Castor, app con Gemini en la rama `gemini/f1-contrato` con commits locales sin subir, biblioteca de errores propia, replay, cola nocturna, revisión de noche). Casi todas se alejaron de la entrevista real; el usuario no pidió esas ramas. Están en reposo salvo `revision-noche`. Pendientes del usuario: reiniciar sesión en `agy` (fase 2 de Gemini) y Ollama en la PC (calibración de Castor). Falta decidir cuáles archivar; no se archivó ni detuvo nada. Para no repetirlo: al lanzar sesiones hijas, decir en el brief que no abran otras sin permiso del usuario.

**Why:** Anthropic cubrió la idea original; el hueco es la salida (requisitos con supuestos para las fases con compuertas), no el bot.
**How to apply:** no proponer voz ni unidor de reuniones antes de validar el documento. Ver [[project_enfoque_fde]] y [[user_pc_gpu]].
