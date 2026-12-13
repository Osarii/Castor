---
name: feedback_paralelismo
description: "In development, running things in parallel is OK (user, 2026-11-04); only latency/speed measurements still run alone"
metadata:
  node_type: memory
  type: feedback
  originSessionId: ba1d44c2-7aa6-4be5-8a75-ccaf07f4b509
  modified: 2026-11-05T04:16:10.362Z
---

**Desarrollo: el paralelismo está permitido.** El usuario lo autorizó el 2026-11-04 («para el desarrollo si quiero usar en paralelo ok»). Cubre:
- los trabajos por lotes en la PC;
- los benchmarks que solo miden aciertos;
- los builds;
- las tareas que se solapan.

**La excepción son las mediciones de velocidad o latencia** (comparar modelos por tokens/s, p50 de búsqueda…). Esas se corren **una a la vez**: el usuario lo pidió el 2026-11-04 durante la comparación de LLM locales.

**Why:** en paralelo los tiempos salen inflados, pero los aciertos y la calidad no cambian.

**How to apply:**
- Paralelizar sin pedir permiso en desarrollo y en las medidas de aciertos.
- Para que la PC realmente atienda solicitudes en paralelo, `OLLAMA_NUM_PARALLEL` ya está en 4.
- Si un trabajo mide latencia, correrlo solo y decirlo.
- Las suites de pruebas pesadas del repo de Castor siguen corriendo en serie, porque en paralelo se colgaban.

Relacionado: [[user_pc_gpu]].
