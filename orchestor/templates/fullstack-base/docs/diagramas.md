# Diagramas

Generado con `node scripts/diagramas.mjs` a partir del esquema de la base de datos. No lo edites a mano.

## Modelo de datos (entidad-relación)

```mermaid
erDiagram
  categorias ||--o{ productos : "categoria_id"
  categorias {
    INTEGER id PK
    TEXT nombre UK
  }
  productos {
    INTEGER id PK
    TEXT nombre
    REAL precio
    INTEGER stock
    INTEGER categoria_id FK
  }
```

## Arquitectura

```mermaid
flowchart LR
  usuario([Persona usuaria]) --> spa[Frontend React + Vite<br/>páginas, componentes de layout]
  spa -- "fetch /api (JSON)" --> api[Backend Express<br/>rutas crearRecurso, auth, flujos]
  api --> lib[lib/: validar, errores, estados,<br/>agenda, reportes, alertas, csv]
  api --> db[(SQLite<br/>node:sqlite)]
  ci[GitHub Actions] -. pruebas y build .-> api
  docker[Docker: un contenedor<br/>sirve API y frontend] -. despliegue .-> api
```
