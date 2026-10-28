# app

## Qué hace
Proporciona la base de una aplicación web completa con servidor Express, base de datos SQLite integrada, sistema de autenticación extensible y frontend React con componentes de diseño, enrutamiento y soporte de módulos. Aporta la estructura modular, página de inicio con tarjetas de módulos, navegación lateral y páginas de patrones de interfaz.

## Endpoints
- GET /api/health — Comprobación de estado del servicio

## Tablas
- categorias — Categorías de clasificación de productos
- productos — Catálogo base de artículos de ejemplo

## Páginas
- / — Página de inicio con accesos y tarjetas de módulos
- /acerca — Información general de la aplicación
- /estilo — Guía de estilos y componentes base
- /patrones/listado — Patrón de interfaz para listados
- /patrones/detalle — Patrón de interfaz para vista de detalle
- /patrones/panel — Patrón de interfaz para paneles de control
- /patrones/tabla-datos — Patrón de interfaz para tablas de datos
- /patrones/formulario-secciones — Patrón de interfaz para formularios por secciones
- /patrones/barra-lateral — Patrón de interfaz para navegación lateral
- /patrones/tablero — Patrón de interfaz para tableros tipo kanban
- /patrones/crud — Patrón de interfaz para operaciones CRUD
- /patrones/flujo — Patrón de interfaz para flujos de estados
- /patrones/agenda — Patrón de interfaz para calendarios y agenda
- /patrones/login — Patrón de interfaz para inicio de sesión

## Roles
- ninguno

## Dependencias
- ninguno

## Puntos de ajuste
- Nombre de la aplicación y elementos de navegación en frontend/src/app/navegacion.js
- Definición de tablas y esquema relacional en backend/src/schema.sql
- Datos iniciales y catálogo de prueba en backend/src/seed.sql

## Pruebas
- backend/tests/app.test.js — Pruebas del servidor Express y endpoint de health
- backend/tests/csv.test.js — Pruebas de exportación e importación de datos en formato CSV
- backend/tests/negocio.test.js — Pruebas de lógica de negocio y validaciones
- backend/tests/productos.test.js — Pruebas de base de datos para catálogo de productos
- backend/tests/recurso.test.js — Pruebas del generador de endpoints CRUD
- backend/tests/seed.test.js — Pruebas de ejecución y siembra del script seed.sql
- backend/tests/specs.test.js — Validación de formato y coherencia de archivos SPEC.md
- frontend/tests/App.test.jsx — Pruebas de enrutamiento y estructura principal de la aplicación
- frontend/tests/Convenciones.test.jsx — Verificación de importaciones válidas en pruebas de componentes
- frontend/tests/Crud.test.jsx — Pruebas del componente de interfaz CRUD
- frontend/tests/Ejemplo.test.jsx — Pruebas de la página de estilos y componentes de ejemplo
- frontend/tests/Inicio.test.jsx — Verificación de renderizado de tarjetas INICIO_MODULOS en Inicio
- frontend/tests/Negocio.test.jsx — Pruebas de componentes visuales de lógica de negocio
- frontend/tests/Patrones.test.jsx — Pruebas de renderizado de páginas de patrones de diseño
- frontend/tests/PatronesAdaptados.test.jsx — Pruebas de adaptación responsiva de patrones
- frontend/tests/Tablero.test.jsx — Pruebas del componente visual de tablero tipo kanban
- frontend/tests/UsuarioBarra.test.jsx — Pruebas de visualización de perfil de usuario en barra lateral
- frontend/tests/formato-lib.test.js — Pruebas unitarias de utilidades de formato
- frontend/tests/useFetch.test.jsx — Pruebas del hook useFetch para peticiones asíncronas
