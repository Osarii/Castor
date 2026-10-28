# facturacion

## Qué hace
Gestiona clientes de facturación, catálogo de servicios, emisión de facturas con cálculo de IVA y registro de pagos. Los datos demo incluyen historial de transiciones y abonos. Aporta a la aplicación las rutas /facturas y /facturas/:id/imprimir, enlace en la barra lateral y tarjeta en Inicio.

## Endpoints
- CRUD /api/clientes-fact — Catálogo de clientes de facturación
- CRUD /api/servicios — Catálogo de productos y servicios facturables
- CRUD /api/facturas — Emisión y consulta de facturas
- POST /api/facturas/:id/estado — Cambio de estado de factura
- GET /api/facturas/:id/lineas — Detalle de líneas y conceptos facturados
- POST /api/facturas/:id/pagos — Registro de abonos y cobros
- GET /api/facturas/:id/pagos — Consulta de historial de pagos
- GET /api/facturas/:id/historial — Historial de transiciones de factura
- GET /api/facturacion-resumen — Resumen de totales facturados y pendientes
- GET /api/facturacion-alertas — Facturas vencidas o próximas a vencer
- GET /api/facturacion-reporte — Reporte consolidado de facturación y cobro

## Tablas
- clientes_fact — Clientes receptores de facturas
- servicios — Servicios y productos con precio unitario
- facturas — Encabezados de facturas emitidas
- lineas_factura — Detalle de partidas y subtotales
- pagos — Registro de cobros y pagos efectuados
- historial — Registro cronológico de estados de factura

## Páginas
- /facturas — Gestión y emisión de comprobantes fiscales
- /facturas/:id/imprimir — Vista de impresión y detalle de factura

## Roles
- admin — Control total de emisión, anulación y cobros
- agente — Registro de facturas y cobros ordinarios

## Dependencias
- auth

## Puntos de ajuste
- Tasa impositiva en TASA_IVA en backend/src/modulos/facturacion/index.js
- Reglas de transición en flujoFacturas en backend/src/modulos/facturacion/index.js
- Campos de factura en el esquema de crearRecurso en backend/src/modulos/facturacion/index.js

## Pruebas
- backend/tests/modulo-facturacion.test.js — Pruebas de emisión, cálculos de IVA, pagos y estados
- frontend/tests/ModuloFacturacion.test.jsx — Pruebas de listado de facturas, modal de pago e impresión
