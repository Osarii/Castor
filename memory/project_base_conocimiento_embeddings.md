---
name: project-base-conocimiento-embeddings
description: Mejora futura pedida 2026-11-16: guardar problemas/soluciones/requisitos de cada proyecto con embeddings para reutilizarlos en reuniones con otros empresarios
metadata:
  type: project
---

El usuario quiere que Weir guarde los problemas, soluciones y requisitos de cada proyecto (con embeddings) y que, en una reunión futura con otro empresario, sugiera casos parecidos. Detalle y riesgos en `~/Documents/weir-reuniones/mejoras-futuras.md`.

**Why:** reutilizar lo aprendido entre clientes acelera al FDE.
**How to apply:** no construirlo antes de validar el documento de requisitos ([[project_bot_reuniones_2026_11_16]]); anonimizar y revisar NDA; embeddings locales, sin APIs de pago; lo recuperado entra como `supuesto` con fuente, nunca como confirmado. Ver [[project_enfoque_fde]].

- 2026-12-06: MeMo («Memory as a Model», arXiv 2605.15156, preprint) evaluado y DESCARTADO por ahora: exige entrenar un modelo abierto por corpus (14B, 90–180 h de H200 + generación de datos), reentrenar cuando cambian los documentos, y no cabe en la RTX 4060. Se mantiene el plan de embeddings locales (RAG).
