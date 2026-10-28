# Plantilla del README de la app

Al terminar la app, `docs/README.md` se escribe con estas secciones (el README de la raíz describe la plantilla). Las marcadas «persona» las
completa quien presenta el proyecto con su investigación real: el motor deja el título y una nota, y nunca
inventa entrevistas, datos ni métricas.

```markdown
# <Nombre de la app>

<Una frase: qué hace y para quién.>

## Problemática  (persona)
<Problema, a quién afecta y evidencia de la investigación: entrevistas, datos, observación.>

## Usuarios y roles
| Rol | Qué puede hacer |
|---|---|

## Alcance del MVP
### Historias de usuario
- Como <rol>, quiero <acción> para <beneficio>. Criterios de aceptación: …
### Fuera de alcance (backlog)
- …

## Arquitectura y stack
Ver [docs/diagramas.md](docs/diagramas.md). Frontend React + Vite, backend Express, base SQLite (node:sqlite),
pruebas con node:test y Vitest, CI con GitHub Actions y despliegue con Docker. <Justificación de cada elección.>

## Modelo de datos
Diagrama entidad-relación en [docs/diagramas.md](docs/diagramas.md) (`node scripts/diagramas.mjs` lo regenera).

## API
| Método | Ruta | Rol | Descripción |
|---|---|---|---|

## Cómo ejecutarla
1. `cp .env.example .env`
2. Backend: `cd backend && npm ci && npm start`
3. Frontend: `cd frontend && npm ci && npm run dev` y abrir http://localhost:5173
4. Usuarios de prueba: <correo / rol>

## Pruebas
`cd backend && npm test` · `cd frontend && npx vitest run`

## Despliegue
`docker build -t <app> .` y `docker run -p 3000:3000 -v <app>-datos:/datos <app>`. En Render o Railway: nuevo
servicio desde el repositorio (detecta el Dockerfile), variables de `.env.example` y un disco montado en `/datos`.
URL en producción: <url>

## Métricas de éxito  (persona)
<Cómo se medirá el impacto: tiempo ahorrado, errores reducidos, adopción.>

## Guía de uso
<Pasos del flujo principal con capturas.>
```
