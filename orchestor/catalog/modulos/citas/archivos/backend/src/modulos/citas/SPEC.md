# citas

## Qué hace
Gestiona citas y agenda para profesionales con rangos horarios y huecos configurables. Si el módulo auth está instalado, integra la sesión actual como autor de cambios. Aporta a la aplicación la ruta /agenda, enlace en la barra lateral y tarjeta de resumen de citas del día en Inicio.

## Endpoints
- CRUD /api/profesionales — Gestión de profesionales y especialidades
- CRUD /api/citas — Gestión de citas con filtros opcionales desde y hasta
- POST /api/citas/:id/estado — Transición de estado de cita
- GET /api/citas/:id/historial — Historial cronológico de cambios de la cita

## Tablas
- profesionales — Profesionales disponibles para asignación de citas
- citas — Reservas de turnos y citas programadas
- historial — Bitácora de cambios de estado y eventos

## Páginas
- /agenda — Calendario interactivo y gestión de turnos

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Configuración de jornada en componente Agenda (horaInicio, horaFin, minutosPorHueco) en frontend/src/modulos/citas/modulo.jsx
- Reglas de transición en flujoCitas en backend/src/modulos/citas/index.js
- Validación de campos en ESQUEMA_CITA en backend/src/modulos/citas/index.js

## Pruebas
- backend/tests/modulo-citas.test.js — Pruebas de endpoints, transiciones de citas e historial
- frontend/tests/ModuloCitas.test.jsx — Pruebas de visualización de agenda y formulario de citas
