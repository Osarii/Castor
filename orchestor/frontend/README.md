# ORCHESTOR B3 — Landing OSARII, sesión y Mission Control

Frontend React + Vite y API local para el motor ORCHESTOR (B1/B2). El motor sigue siendo la autoridad: la API solo llama a `../src/**` y no reimplementa SHA, DAG, recibos ni permisos.

## Ejecutar en local

Requiere Node ≥ 22.22.2 (mínimo que exigen las dependencias del lockfile). Todo escucha en `127.0.0.1`.

```bash
cd orchestor/frontend
npm install            # dependencias locales, lockfile incluido

# Terminal 1: API local (http://127.0.0.1:4317). Imprime el código de operador.
npm run api

# Terminal 2: frontend en desarrollo (http://127.0.0.1:5173, /api va por proxy a 4317)
npm run dev
```

Modo de un solo proceso (compila y sirve `dist/` desde la API): `npm start` → http://127.0.0.1:4317

Proyecto desechable de demostración (opcional, explícito; crea un plan v2 **sin aprobar** y no ejecuta nada):

```bash
npm run demo:project            # id por defecto: demo-desechable
npm run demo:project -- otro-id
```

Los datos locales (sesiones, registro de proyectos, repos desechables, evidencias) viven en `orchestor/.data/` (ignorado por Git). Para usar otra ruta: `ORCHESTOR_DATA_DIR=/ruta npm run api`.

## Rutas

| Ruta | Qué es |
|---|---|
| `/` | Landing OSARII: hero, cómo funciona, estado real, tarjeta de sesión, footer halftone `osarii`. |
| `/workspace` | Abre directamente el chat local de la sesión actual. |
| `/workspace/chat/:id` | Chat operativo: selector Codex/Claude, progreso SSE, pruebas y auditoría. |
| `/workspace/launcher` | Lanzador heredado de sesión, disponible por separado. |
| `/sessions/:id` | Mission Control heredado: proyecto, DAG, simulaciones M0, aprobaciones, auditoría y eventos. `?tarea=<id>` selecciona una tarea. |

## Seguridad de la API

- Solo `127.0.0.1`; `Host` en lista blanca (anti DNS-rebinding); `Origin` en lista blanca; `Sec-Fetch-Site` entre sitios rechazado.
- Cookie de cliente `HttpOnly; SameSite=Strict` + cabecera `X-Orchestor-CSRF` (HMAC) en toda mutación; JSON obligatorio; cuerpo ≤ 16 KB; timeouts.
- Aprobar plan, preparar tarea y verificar exigen además el **código de operador** que imprime la terminal (límite de intentos por cliente y global) y, para aprobar, la frase `I_APPROVE_ORCHESTOR_PLAN` ligada al SHA del plan y al commit base.
- Sin endpoints de shell, rutas de filesystem ni push. Los proyectos solo se nombran por id del registro local.
- Abrir una sesión no concede permisos (`grants: []`) y no ejecuta proveedores; los modos LiveRunner solo arrancan tras una acción explícita y autorización de operador.
- **Sesiones privadas por cliente.** Cada sesión pertenece a la cookie `orch_cid` que la abrió. En disco solo se guarda un digest SHA-256 no reversible de esa cookie (nunca la cookie), y ninguna respuesta ni log incluye cookie ni digest. `latest_id`, el recuento de sesiones, el chat, los objetivos, los eventos, la selección de proyecto y el `session_id` de las acciones del motor se filtran por propietario; la sesión de otro cliente responde igual que una inexistente (`404 SESSION_NOT_FOUND`). Una sesión abierta por cliente; tras reiniciar la API, la misma cookie recupera su sesión. CSRF y emparejamiento de operador siguen siendo comprobaciones independientes (el emparejamiento es por cliente y no sobrevive a un reinicio).
- **Migración.** Una base `orchestor.workspace/v1` se migra en sitio a `v2` sin borrar filas; sus sesiones, que no tenían propietario, quedan en disco pero en cuarentena (inaccesibles desde la API) y la terminal indica cuántas hay. Un esquema o una estructura desconocidos detienen el arranque con `ORCH_M05B3_WORKSPACE_SCHEMA` o `ORCH_M05B3_WORKSPACE_MIGRATION_UNKNOWN_LAYOUT`, sin tocar el archivo.

### Modelo: local y de un solo operador

Esto **no** es autenticación de producción. La cookie identifica a un navegador, no a una persona, y cualquiera con acceso a esa cookie o a `orchestor/.data/` actúa como ese cliente. El **registro de proyectos es global**: cualquier cliente local con cookie ve la lista de proyectos registrados y su estado del motor (plan, DAG, recibos), y dos sesiones que seleccionan el mismo proyecto comparten ese estado. No se garantiza confidencialidad entre proyectos; solo las sesiones (chat, objetivos, eventos) están aisladas por cliente.

## Estado de las integraciones

| Integración | Estado |
|---|---|
| Motor B1/B2 (plan, DAG, worktrees, recibos, aprobación) | Conectado vía `../src/**` |
| Claude Code / Codex CLI: detección | Solo `--version` por el broker de B2, bajo demanda («Comprobar CLI») |
| Lanzador genérico B2: inferencia | **No disponible**: `ISOLATION_UNAVAILABLE` (sin aislamiento verificado de macOS para ese lanzador) |
| LiveRunner: `single`, `mission`, `gravity-codex` | Rutas separadas; cada una informa su propio estado de contención, requiere habilitación y autorización de operador y puede invocar los proveedores configurados. Codex permite DNS y HTTPS por TCP 443; Claude y Antigravity usan la red predeterminada del sistema. |
| Cuenta del proveedor | No verificada por ORCHESTOR |
| Director de planificación automático | No existe en B2: los objetivos se guardan y el chat indica el paso que falta |

## Pruebas

```bash
npm run typecheck   # TypeScript
npm test            # Vitest: helpers halftone, montaje/limpieza, tarjeta, rutas, Mission Control, cliente API
npm run build
npm run smoke -- http://127.0.0.1:5173 ../.data/evidence/run [CÓDIGO-OPERADOR]   # Playwright E2E
cd .. && npm test   # motor B1/B2 + tests de la API B3 (node --test)
```

`npm run smoke` necesita API + frontend en marcha. Con código de operador y un proyecto sin aprobar registrado, recorre también emparejar → aprobar plan → preparar tarea.
