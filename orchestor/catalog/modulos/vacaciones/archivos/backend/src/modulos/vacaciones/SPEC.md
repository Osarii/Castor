# vacaciones

## Qué hace
Gestiona colaboradores y solicitudes de ausencia con control de saldos y aprobaciones. Los datos demo incluyen historial de solicitudes y cambios de estado. Aporta a la aplicación las rutas /vacaciones y /vacaciones/equipo, enlace en la barra lateral y tarjeta con resumen y alertas en Inicio.

## Endpoints
- CRUD /api/colaboradores — Catálogo de colaboradores y datos de ingreso
- GET /api/colaboradores/:id/saldo — Consulta de saldo de días de vacaciones
- CRUD /api/solicitudes — Solicitudes de vacaciones y permisos
- POST /api/solicitudes/:id/estado — Aprobación o rechazo de solicitud
- GET /api/solicitudes/:id/historial — Historial de estados de la solicitud
- GET /api/vacaciones-resumen — Resumen de solicitudes del periodo
- GET /api/vacaciones-alertas — Alertas de ausencias concurrentes o pendientes

## Tablas
- colaboradores — Registro de personal con fecha de ingreso
- solicitudes_ausencia — Peticiones de vacaciones y permisos
- historial — Bitácora de aprobaciones y transiciones

## Páginas
- /vacaciones — Portal de solicitud personal y saldos
- /vacaciones/equipo — Calendario y gestión de ausencias de equipo

## Roles
- admin — Aprobación final y configuración de saldos
- agente — Registro y solicitud de permisos propios

## Dependencias
- auth

## Puntos de ajuste
- Días anuales por ley en DIAS_ANUALES_LEY en backend/src/modulos/vacaciones/index.js
- Catálogo de ausencias en TIPOS_AUSENCIA en backend/src/modulos/vacaciones/index.js
- Reglas de transición en flujoAusencias en backend/src/modulos/vacaciones/index.js

## Pruebas
- backend/tests/modulo-vacaciones.test.js — Pruebas de cálculo de saldos, solicitudes y datos demo
- frontend/tests/ModuloVacaciones.test.jsx — Pruebas de vista de calendario, saldos y aprobaciones
