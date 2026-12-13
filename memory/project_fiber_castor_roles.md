---
name: project-fiber-castor-roles
description: Fiber controla las IAs y es el único que llama a Castor (motor de búsqueda) al recibir un error de un agente; los agentes no llaman a Castor
metadata:
  node_type: memory
  type: project
  originSessionId: cb85417c-e6e0-4b7b-9e02-106efb8deebc
  modified: 2026-11-09T23:14:41.580Z
---

Decisión del usuario (2026-11-09): en el ecosistema **Weir** hay dos motores:
- **Fiber**: el motor que controla las IAs (planes, fases, agentes, pruebas, auditoría). Es lo que el código y los documentos todavía llaman ORCHESTOR.
- **Castor**: el motor de búsqueda de errores (FTS5 + bge-m3 + reranker).

**Los agentes NO llaman a Castor.** Quien llama a Castor es Fiber, cuando recibe un error de un agente (por ejemplo, pruebas que fallan o hallazgos de auditoría en un ciclo de reparación). Fiber agrega lo que encuentra al prompt de reparación.

**Why:** el usuario lo dejó claro tras ver que el diseño del commit e72173f (MCP de Castor para los implementadores, ORCHESTOR_CASTOR_MCP=1) ponía a los agentes a llamar a Castor.

**How to apply:** no proponer MCP de Castor para los agentes. Castor solo se mide en misiones con ciclos de reparación: una misión que pasa sin errores nunca lo invoca. Ver [[project_estado_castor]].
