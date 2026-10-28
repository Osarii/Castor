# inventario

## Qué hace
Gestiona el catálogo de artículos con control de stock, alertas por agotamiento y registro de movimientos de entrada y salida. Si auth está presente asocia el autor. Los datos demo incluyen historial de movimientos. Aporta la ruta /inventario, enlace en barra lateral y tarjeta en Inicio.

## Endpoints
- CRUD /api/articulos — Catálogo de artículos y existencias
- GET|POST /api/articulos/:id/movimientos — Registro y consulta de movimientos
- GET /api/inventario-resumen — Totales de artículos y valor estimado
- GET /api/inventario-alertas — Alertas por existencias bajo mínimo
- GET /api/inventario-reporte — Unidades de salida por periodo (desde, hasta, periodo)

## Tablas
- articulos — Catálogo de existencias y precios
- movimientos — Entradas y salidas de almacén

## Páginas
- /inventario — Control de stock, movimientos y alertas

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Campos de artículo en el esquema de crearRecurso en backend/src/modulos/inventario/index.js
- Consulta de alertas por stock bajo en backend/src/modulos/inventario/index.js
- Valor del inventario (stock por costo) en crearResumen y unidades de salida en crearReporte, en backend/src/modulos/inventario/index.js

## Pruebas
- backend/tests/modulo-inventario.test.js — Pruebas de movimientos de stock, alertas y datos demo
- frontend/tests/ModuloInventario.test.jsx — Pruebas de tabla de artículos, alertas y modal de movimiento
