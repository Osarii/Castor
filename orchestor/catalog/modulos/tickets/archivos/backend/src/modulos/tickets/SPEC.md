# tickets

## Qué hace
Gestiona incidentes y solicitudes de soporte con asignación a responsables, tiempo límite de atención definido en SLA_HORAS, comentarios e historial de cambios. Aporta a la aplicación la ruta /tickets, enlace en la barra lateral y tarjeta con resumen de tickets pendientes y fuera de SLA en Inicio.

## Endpoints
- CRUD /api/tickets — Gestión de incidentes y solicitudes de soporte
- POST /api/tickets/:id/estado — Cambio de estado del ticket
- POST /api/tickets/:id/asignar — Asignación de agente responsable
- GET|POST /api/tickets/:id/comentarios — Mensajes y notas internas del ticket
- GET /api/tickets/:id/historial — Historial de cambios y auditoría
- GET /api/tickets-resumen — Métricas de tickets abiertos y pendientes
- GET /api/tickets-alertas — Detección de tickets próximos o fuera de SLA

## Tablas
- tickets — Registro de casos e incidentes de soporte
- comentarios — Hilo de mensajes y respuestas del ticket
- historial — Registro de cambios de estado y asignaciones

## Páginas
- /tickets — Mesa de ayuda, filtros y gestión de tickets

## Roles
- admin — Reasignación y gestión global de mesa de ayuda
- agente — Atención y resolución de tickets asignados

## Dependencias
- auth

## Puntos de ajuste
- Horas límite de atención en SLA_HORAS en backend/src/modulos/tickets/index.js
- Reglas de transición en flujoTickets en backend/src/modulos/tickets/index.js
- Validación de campos en ESQUEMA en backend/src/modulos/tickets/index.js

## Pruebas
- backend/tests/modulo-tickets.test.js — Pruebas de ciclo de vida de tickets, comentarios y SLA
- frontend/tests/ModuloTickets.test.jsx — Pruebas de panel de tickets, filtros y detalle interactivo
