---
name: project-bot-reuniones-prueba-sintetica
description: Estado 2026-11-16 de la prueba sintética del extractor de requisitos (whisper.cpp en el Mac, prompt v2, 78/78 citas) y qué sigue
metadata:
  type: project
---

El usuario NO quiso hacer una entrevista real; otra IA escribió guion+audio (ElevenLabs, soda ficticia). Todo en `~/Documents/weir-reuniones/` (fuera del repo): whisper.cpp compilado en `whisper/` (small, solo CPU: con GPU Metal en el Mac Intel sale basura; usar `-ng -nfa`), `extractor/` (prompt v2, verificar_citas.py, correr_extractor.sh), `salida/`, `informe.md`.

Resultado: v1 93 ítems con 4 saltos; v2 78 ítems, 78/78 citas, saltos eliminados; cuesta ~US$0,85 por corrida. Informe completo en informe.md.

**Pendiente:** repetir con entrevista realista y desordenada (prompt `prompt-otra-ia-guion-realista.md` en la carpeta de notas de la sesión local_533008fd…; el usuario pega guion, audio y clave, con la clave sin mostrarme hasta después de correr). Ideas anotadas en `mejoras-futuras.md` (base de conocimiento con embeddings: [[project_base_conocimiento_embeddings]]). dLLM en la PC: descartado por ahora (8 GB VRAM, sin soporte en Ollama). El usuario tiene `ELEVENLABS_API_KEY` exportada en su shell: aconsejar no dejarla permanente.

**Why:** validar el documento de requisitos antes de voz o unidor ([[project_bot_reuniones_2026_11_16]]).
**How to apply:** nada commiteado; no proponer voz ni unidor aún.

**Actualización 2026-11-16 (tarde):** corrida realista (ferretería) hecha: 57 ítems, 57/57 citas, 9/9 necesidades (incluida la de mención única), 1/3 contradicciones detectadas; US$0,70. Detalle en informe.md. Pendiente: ajustar prompt para contradicciones entre hablantes. Subtítulos de la clase 1 del Pura Vida Bootcamp (GrantFox) en `weir-reuniones/pura-vida/clase1.txt` (yt-dlp instalado con pip --user): organizadores promueven la IA, sin regla escrita; confirmar con el organizador.
