# Plantilla Base Full-Stack para Castor / ORCHESTOR

Este repositorio contiene la plantilla base mínima full-stack que el **operador** utiliza como commit inicial para crear un proyecto desechable gestionado por Castor (ORCHESTOR).

## Versiones del Stack (Auditadas con 0 vulnerabilidades)

- **Backend:** Express `5.3.0` (pruebas con `node:test` nativo).
- **Frontend:** React `19.3.1`, React DOM `19.3.1`, React Router DOM `7.18.4`, Vite `8.3.5`, @vitejs/plugin-react `6.1.2`, Vitest `5.0.5`, JSDOM `30.1.3`, @testing-library/react `16.3.3`.
- **Base de datos:** node:sqlite (incluido en Node 22, sin dependencias).
- **Auditoría de seguridad:** 0 vulnerabilidades reportadas por `npm audit` en backend y frontend.

## Estructura del proyecto

```text
.
├── .gitignore
├── README.md
├── package.json                  # Scripts raíz para orquestar pruebas conjuntas
├── planner-policy.example.json   # Política del planificador para misiones por fases
├── backend/                      # Servicio API con Express 5 y pruebas nativas (node:test)
│   ├── package.json
│   ├── package-lock.json
│   ├── src/
│   │   ├── app.js
│   │   ├── db.js
│   │   ├── schema.sql
│   │   ├── server.js
│   │   └── services/
│   │       └── productos.js
│   └── tests/
│       ├── app.test.js
│       └── productos.test.js
└── frontend/                     # Aplicación SPA con React 19, Vite 8 y React Router 7
    ├── index.html
    ├── vite.config.js
    ├── package.json
    ├── package-lock.json
    ├── src/
    │   ├── main.jsx
    │   ├── App.jsx
    │   ├── services/
    │   │   └── api.js
    │   └── hooks/
    │       └── useFetch.js
    └── tests/
        └── App.test.jsx
```

## Uso con Castor / ORCHESTOR

1. **Inicialización:** El operador copia esta plantilla en un nuevo repositorio de Git desechable y realiza el commit inicial.
2. **Instalación limpia:** Ejecutar en cada subproyecto la instalación determinista sin scripts de ciclo de vida:
   ```bash
   (cd backend && npm ci --ignore-scripts)
   (cd frontend && npm ci --ignore-scripts)
   ```
3. **Misiones autónomas supervisadas:** Se configura el archivo de política del planificador (`planner-policy.example.json`) en la variable `ORCHESTOR_PLANNER_POLICY`.

> **Nota sobre `package_roots`:** F10 (dependencias) ya está disponible; F11 (red local en las pruebas, necesaria para tests/app.test.js) está en desarrollo; las pruebas de tests/productos.test.js ya funcionan dentro del sandbox de pruebas del motor porque no usan red.

## Comandos disponibles

### Ejecución de pruebas
- **Todas las pruebas (raíz):**
  ```bash
  npm test
  ```
- **Pruebas del backend (`node:test`):**
  ```bash
  npm --prefix backend test
  ```
- **Pruebas del frontend (`vitest run`):**
  ```bash
  npm --prefix frontend test
  ```

### Desarrollo local
- **Iniciar servidor backend (puerto 3000 o `PORT`):**
  ```bash
  npm --prefix backend start
  ```
- **Iniciar servidor frontend con Vite:**
  ```bash
  npm --prefix frontend run dev
  ```

### Construcción de producción
- **Compilar frontend:**
  ```bash
  npm --prefix frontend run build
  ```
