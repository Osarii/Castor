---
name: feedback-cambiar-de-sesion
description: "Proponer pasar a una sesión nueva cuando el contexto crece o cambia el tema, para ahorrar límite de uso"
metadata:
  node_type: memory
  type: feedback
  originSessionId: 5b0bf449-d22f-414f-95ab-ac0894e205a5
  modified: 2026-11-06T14:14:24.201Z
---

Cuando una sesión pase de ~25–30 mensajes del usuario, lleve muchas horas, acumule mucho contenido leído (capturas, archivos grandes, logs) o el usuario cambie a un tema distinto, proponé en una línea pasar a una sesión nueva desde cero, dejando antes el estado en ESTADO.md o en la memoria (o un resumen para pegar). No cambiar a mitad de una tarea: hacerlo al terminar un bloque.

**Why:** el 2026-11-05/06 una sesión de más de 8 h con más de 150k de contexto llenó el límite de 5 h y el 85 % del semanal (211 M de tokens de caché releídos). El usuario pidió automatizarlo.

**How to apply:** usar `/compact` antes de los ~100k si conviene seguir; preferir texto a capturas del navegador; no dejar procesos de fondo que despierten la sesión sin necesidad; para tareas mecánicas sugerir un modelo más liviano. Ver [[project_estado_castor]].
