# Formato de especificación viva (SPEC.md)

Cada área del proyecto cuenta con un archivo SPEC.md vivo, corto y estructurado que documenta su estado real en el código.

Pertenencia de archivos por área:
- Módulo: los archivos bajo backend/src/modulos/<id>/, frontend/src/modulos/<id>/ y sus pruebas asociadas pertenecen al módulo (<id>).
- Documentación: los archivos bajo docs/ no pertenecen a ningún área de código.
- Aplicación: todos los demás archivos del repositorio pertenecen al área principal (app).

Para quién es:
El implementador actualiza el SPEC.md en la misma asignación en que realiza cambios en el área correspondiente. El motor valida el formato de forma automatizada y suministra su contenido como datos al planificador y al auditor.

Restricciones generales del formato:
- Tamaño máximo de 4096 bytes y hasta 120 líneas en codificación UTF-8.
- Sin caracteres de control excepto saltos de línea ordinarios.
- Sin bloques de código con triple tilde ni etiquetas HTML.
- Sin delimitadores internos reservados del motor.
- Primera línea obligatoria: encabezado de nivel 1 con el identificador del área (# app o # <id>).
- Exactamente ocho secciones de nivel 2, en este orden estricto:
  1. ## Qué hace
  2. ## Endpoints
  3. ## Tablas
  4. ## Páginas
  5. ## Roles
  6. ## Dependencias
  7. ## Puntos de ajuste
  8. ## Pruebas
- La sección Qué hace contiene un único párrafo descriptivo de 1 a 500 caracteres sin viñetas.
- Las secciones 2 a 8 contienen exclusivamente viñetas que inician con un guion y espacio (- ), con un máximo de 30 líneas por sección y hasta 200 caracteres por línea.
- Si una sección no tiene elementos aplicables, contiene exactamente la línea: - ninguno
- El contenido describe únicamente artefactos que existen en el código fuente actual; no contiene planes futuros ni instrucciones.

Ejemplo ilustrativo de especificación:

# ejemplo

## Qué hace
Módulo de ejemplo para ilustrar la estructura formal de una especificación viva de Castor.

## Endpoints
- CRUD /api/items — Gestión completa de elementos del catálogo
- POST /api/items/:id/activar — Activa un elemento registrado previamente

## Tablas
- items — Elementos del catálogo con nombre y estado

## Páginas
- /items — Listado y administración de elementos

## Roles
- admin — Control total del catálogo y activación de elementos

## Dependencias
- ninguno

## Puntos de ajuste
- Constante MAX_ITEMS en backend/src/modulos/ejemplo/index.js

## Pruebas
- backend/tests/modulo-ejemplo.test.js — Pruebas unitarias y de integración del backend
- frontend/tests/ModuloEjemplo.test.jsx — Pruebas de componentes de interfaz de usuario
