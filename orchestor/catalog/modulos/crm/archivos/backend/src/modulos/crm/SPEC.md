# crm

## Qué hace
Gestiona empresas, contactos, oportunidades comerciales por etapas y tareas de seguimiento. Los datos demo incluyen historial de actividad y cambios de estado. Aporta a la aplicación las rutas /crm y /crm/empresas, enlace en la barra lateral y tarjeta con alertas de oportunidades en Inicio.

## Endpoints
- CRUD /api/empresas — Catálogo de empresas cliente
- CRUD /api/contactos — Personas de contacto asociadas a empresas
- CRUD /api/oportunidades — Oportunidades comerciales y embudo
- POST /api/oportunidades/:id/estado — Cambio de fase de oportunidad
- GET /api/oportunidades/:id/historial — Historial de cambios de la oportunidad
- POST /api/oportunidades/:id/responsable — Asignación de agente responsable
- GET|POST /api/oportunidades/:id/tareas — Listado y registro de tareas de seguimiento
- POST /api/oportunidades/:id/tareas/:tareaId/estado — Actualización de estado de tarea
- GET /api/crm-resumen — Métricas del embudo y conteos generales
- GET /api/crm-alertas — Alertas de oportunidades sin actividad reciente
- GET /api/crm-reporte — Reporte de conversión y métricas comerciales

## Tablas
- empresas — Empresas clientes y prospectos
- contactos — Contactos vinculados a empresas
- oportunidades — Oportunidades comerciales en el embudo
- tareas_crm — Tareas y compromisos de seguimiento comercial
- historial — Registro histórico de cambios en oportunidades

## Páginas
- /crm — Tablero de oportunidades, embudo y alertas
- /crm/empresas — Listado y ficha de empresas y contactos

## Roles
- admin — Gestión comercial completa y reasignación
- agente — Gestión de prospectos y tareas asignadas

## Dependencias
- auth

## Puntos de ajuste
- Reglas de transición en flujoOportunidades en backend/src/modulos/crm/index.js
- Umbral de días sin actividad en DIAS_INACTIVIDAD en backend/src/modulos/crm/index.js
- Validación de campos en ESQUEMA_OPORTUNIDAD en backend/src/modulos/crm/index.js

## Pruebas
- backend/tests/modulo-crm.test.js — Pruebas de endpoints comerciales, tareas, alertas y datos demo
- frontend/tests/ModuloCrm.test.jsx — Pruebas de embudo de ventas, filtros y detalle de oportunidad
