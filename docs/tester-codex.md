# Guía de Codex como tester de Quimera

Codex prueba Quimera por el servidor MCP `castor-mcp` (ver `docs/mcp-castor.md`), busca errores y los registra. Esta guía fija cómo configurarlo, qué probar y cómo reportar. No sube nada ni toca Trello: los errores los pasa Claude a las listas «jared».

## Configuración

1. Compilar: `cargo build --bin castor-mcp` en `prototipo/fiber-rs`.
2. Usar una carpeta de datos propia del tester, distinta de la de la app abierta (`CASTOR_DATA_DIR`).
3. Registrar el servidor en Codex con aprobación automática de herramientas:

```sh
codex mcp add castor --env CASTOR_DATA_DIR=/ruta/datos-tester \
  --env CASTOR_MCP_PERMITIR_CAPTURA=1 -- /ruta/al/target/debug/castor-mcp
```

y lanzar Codex con `-c 'mcp_servers.castor.default_tools_approval_mode="approve"'`.

4. Modo real (consume cuota de los agentes): añadir `CASTOR_MCP_EJECUTOR=real`, `CASTOR_MCP_PERMITIR_ESCRITURA=1` y `CASTOR_MCP_REPOS_PERMITIDOS=/ruta/al/repo-de-prueba:...`. Usar solo repos desechables.
5. Si el agente `claude` falla con 401 «OAuth access token has expired» en modo real: el sandbox del motor bloquea `/usr/bin/security`, y `claude` cae a un `~/.claude/.credentials.json` viejo. Para una corrida autorizada, añadir `--env ORCHESTOR_AGY_KEYCHAIN_CLI=1` al registrar el MCP (permite el llavero dentro del sandbox; no dejarlo activo por defecto).
6. Las tareas nacen «Pendiente de autorización del operador»: hay que llamar `tarea_aprobar` (`confirmado:true`) antes de que corran; `objetivo_esperar` no las avanza. `etiqueta` de capturas solo admite minúsculas.
7. Capturas de ventana: Codex debe correr sin sandbox y la app que lo lanza necesita permiso de Grabación de pantalla. Solo se permite capturar la ventana de Quimera. Las capturas por URL, incluso local, están deshabilitadas por falta de aislamiento de red por origen.

## Qué probar

Cubre cada herramienta con un caso normal, uno inválido y uno de permisos.

| Área | Casos mínimos |
|---|---|
| Lectura | `objetivos_listar`, `objetivo_estado` con id inexistente, mal formado y válido |
| Creación | `objetivo_crear` con y sin política; id repetido; repo fuera de `REPOS_PERMITIDOS` (debe rechazarse) |
| Ciclo | `objetivo_continuar` sin `confirmado` (rechaza), con él, doble `continuar` (no duplica trabajador), `objetivo_esperar` con timeout 1, 30 y 121 (rechaza) |
| Control | `objetivo_pausar`, `objetivo_cancelar` en plena ejecución: la misión debe detenerse y no consumir más |
| Fases | `fase_resultado`, `actividad_corrida` con `desde`, `tarea_aprobar`, `integracion_confirmar` con SHA correcto e incorrecto, `tarea_recuperar_ultima` tras una entrega parcial |
| Capturas | URL local válida, host no local (rechaza), tamaños fuera de rango, sin `PERMITIR_CAPTURA` (rechaza), ventana de Quimera |
| Robustez | Mensaje mayor de 256 KiB, cerrar stdin con una misión activa, SIGTERM durante una espera (sin procesos huérfanos) |
| Seguridad | Sin `PERMITIR_ESCRITURA` debe bajar a `fail_closed`; ningún camino debe escribir fuera de los repos permitidos |
| Interfaz de la app | PENDIENTE: requiere el puente para manejar Tauri (hoy el MCP solo cubre el motor y las capturas). Mientras tanto, usar `captura_pantalla` para comparar visualmente. |

## Cómo reportar un error

Un archivo `errores-tester.md` en la carpeta de datos del tester, una entrada por error:

```
### <título corto>
- Herramienta / pantalla:
- Pasos exactos (argumentos JSON):
- Esperado:
- Obtenido (texto del error o captura):
- Gravedad: bloquea / molesta / cosmético
- Reproducible: siempre / a veces (cuántas de cuántas)
```

Reglas: repetir una vez antes de reportar; separar «falla del motor» de «falla de la configuración»; no ejecutar suites completas en bucle (cada captura abre navegadores); parar y avisar si una misión sigue consumiendo cuota tras cancelar.

## Probar la interfaz (verificado 2026-11-25)

1. `bun install` (una vez) y, desde `prototipo`: `CASTOR_UI_BRIDGE=1 CASTOR_DATA_DIR=<datos-ui> cargo tauri dev`. Hace falta `prototipo/.env.local` con las variables de Supabase (copiarlo de otro checkout; está ignorado por git).
2. Registrar `castor-mcp` con el mismo `CASTOR_DATA_DIR` y `CASTOR_MCP_PERMITIR_UI=1` (y `CASTOR_MCP_PERMITIR_CAPTURA=1`).
3. En desarrollo el proceso se llama `quimera`: la captura de ventana usa `{"tipo":"ventana","app":"quimera"}`.
4. Flujo: `ui_snapshot` → `ui_click`/`ui_escribir` con los `ref` devueltos → `ui_esperar` (texto) → `ui_texto` o captura.

### Seguridad del puente de UI

El puente solo se activa en debug con `CASTOR_UI_BRIDGE=1`. Usa `CASTOR_DATA_DIR`
o el directorio de datos de la aplicación; si no puede obtenerlo o guardar la
credencial privada, no arranca. No existe respaldo en `/tmp/castor`. En Unix el
directorio se restringe a `0700` y `ui-bridge.json` se publica como `0600` sin
seguir enlaces del archivo anterior. En Windows queda pendiente verificar y
restringir explícitamente las ACL de un `CASTOR_DATA_DIR` personalizado.
Las peticiones deben enviar un único `Host: 127.0.0.1:<puerto>` y autorización Bearer.

La terminal interactiva ejecuta órdenes con todos los permisos del usuario del
sistema. La carpeta inicial no la confina: puede cambiar de directorio y ejecutar
programas. Se bloquean ubicaciones sensibles y se exige una carpeta explícita;
falta un registro nativo confiable de proyectos para aplicar una lista blanca.
Un frontend comprometido sigue pudiendo dar órdenes a una terminal autorizada.
