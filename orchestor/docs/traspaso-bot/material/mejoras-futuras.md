# Mejoras futuras (anotado 2026-11-16)

## Base de conocimiento entre proyectos (con embeddings)
Idea del usuario: guardar de cada proyecto los problemas, soluciones, requisitos, supuestos y decisiones, indexados con embeddings. En una reunión futura con otro empresario, si ya hay casos parecidos, el sistema los sugiere («esta ferretería tuvo el mismo problema de inventario; se resolvió así»).

Qué guardar por proyecto: sector, dolores, requisitos confirmados, supuestos y su resolución, solución construida, qué funcionó y qué no, costo y plazo reales.

Usos:
1. Antes de la reunión: preguntas sugeridas a partir de casos parecidos.
2. Durante: avisar «esto se parece a X» y proponer el requisito típico que suele faltar.
3. Después: pre-llenar el documento de requisitos con candidatos marcados como `supuesto` hasta que una persona los confirme.

Condiciones y riesgos a resolver antes de construirlo:
- **Confidencialidad entre clientes:** lo de un cliente no debe filtrarse a otro. Guardar versiones anonimizadas (sin nombres, cifras ni datos identificables) y revisar el NDA de cada cliente para ver si permite reutilizar lo aprendido.
- **Sugerir no es afirmar:** lo recuperado entra como `supuesto` con fuente (proyecto y cita), nunca como `dicho` ni `confirmado`.
- **Sin APIs de pago:** embeddings con un modelo local (en el Mac o en la PC con GPU vía Ollama) y un almacén simple (SQLite con vectores, o archivos); no hace falta un servicio.
- **Medir antes de creer:** probar si la recuperación mejora las preguntas o solo añade ruido (ejemplo: con 3 proyectos hay muy pocos casos).
- **Primero validar el documento de requisitos** (ver informe.md); esto va después.
