# Catálogo de módulos de Castor

Funcionalidades completas y probadas (backend, frontend y pruebas) que se instalan en un proyecto creado con
`templates/fullstack-base`. La idea es que el planificador **elija** módulos en lugar de pedir que los agentes
los programen desde cero, y que los agentes solo escriban lo propio de cada app: unir módulos, ajustar campos
y reglas del negocio.

## Uso

```bash
node catalog/instalar.mjs --lista                         # ver el catálogo
node catalog/instalar.mjs <carpeta-del-proyecto> tickets  # instala tickets y su dependencia auth
```

La instalación **solo copia archivos** (nunca sobrescribe) y anota en `castor.modulos.json` la versión y el
SHA-256 de cada archivo. No se edita ningún archivo existente: la plantilla descubre los módulos sola.

En el motor, el catálogo se lee desde el commit fijado de ORCHESTOR, nunca desde el proyecto de la misión.
El planificador recibe fichas compactas y elige `modulos`; el motor resuelve dependencias, comprueba los
hashes registrados, instala los archivos que faltan en un worktree y verifica las pruebas antes de usar
ese commit como base de la primera fase. La evidencia conserva el hash del catálogo, la versión y los hashes
por archivo. La instalación no invoca proveedores ni usa red.

- Backend: `backend/src/modulos.js` carga cada `backend/src/modulos/<id>/index.js`, ordena por dependencias,
  crea sus tablas (`esquema`, `preparar`), siembra datos de ejemplo (`datos`, `sembrar`) y monta sus rutas (`montar`).
- Frontend: `frontend/src/modulos/index.js` descubre cada `frontend/src/modulos/<id>/modulo.jsx` con
  `import.meta.glob` y agrega sus rutas, su grupo en la barra lateral, su tarjeta en Inicio y, si
  `activaSesion` es true, el inicio de sesión obligatorio.
- Pruebas: `backend/tests/modulo-<id>.test.js` (con `tests/modulos-apoyo.js`, socket Unix) y
  `frontend/tests/Modulo<Id>.test.jsx`.

## Formato de un módulo

```
catalog/modulos/<id>/
  modulo.json      ficha (schema castor.modulo/v1): título, descripción, dependencias, etiquetas,
                   ideas del PDF que cubre, tablas, rutas de API, páginas, roles y puntos de ajuste
  archivos/        se copia tal cual sobre el proyecto
    backend/src/modulos/<id>/index.js
    backend/src/modulos/<id>/SPEC.md
    backend/tests/modulo-<id>.test.js
    frontend/src/modulos/<id>/modulo.jsx
    frontend/tests/Modulo<Id>.test.jsx
```

La ficha es lo único que lee el planificador (unos cientos de tokens por módulo); el código entra al proyecto
sin pasar por ningún modelo. Cada módulo incluye su `SPEC.md` según las reglas descritas en [SPEC-FORMATO.md](SPEC-FORMATO.md).

## Módulos

| id | Qué resuelve | Depende de | Ideas del PDF |
|---|---|---|---|
| `auth` | Usuarios, sesión con token, roles admin y agente, gestión de usuarios | — | todas |
| `tickets` | Mesa de ayuda: flujo de estados, asignación, comentarios, historial, SLA | `auth` | 7 |
| `citas` | Profesionales y citas sin traslapes, agenda por día y semana | — (usa sesión si hay `auth`) | 2, 6, 10 |
| `inventario` | Artículos, entradas y salidas, stock mínimo, valor y reporte de salidas | — (usa sesión si hay `auth`) | 1, 5, 13 |

## Reglas para módulos nuevos

1. Construir solo con las utilidades de la plantilla (`lib/recurso.js`, `estados.js`, `agenda.js`, etc.) y sus
   componentes; nada de dependencias nuevas.
2. Nombres de tablas y rutas propios del módulo (sin chocar con otros módulos ni con `schema.sql`).
3. Pruebas de backend y frontend que pasen instaladas solas y junto con los demás módulos.
4. Datos de ejemplo realistas de Costa Rica en `sembrar`.
