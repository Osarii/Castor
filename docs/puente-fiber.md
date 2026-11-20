# Puente Castor → Fiber

## Qué hace Fiber hoy (investigado, sin lanzar nada)
- API HTTP local solo en loopback (puerto 4327). Hoy **no está corriendo** (`/api/health` no responde).
- Una misión (`POST /api/sessions/<id>/runs` con `mode: "mission"`) exige: cookie de cliente + token CSRF
  (`GET /api/bootstrap`), una sesión (`POST /api/sessions/open`), un proyecto desechable
  (`POST /api/live-projects`) y el código de operador, salvo que Fiber arranque con
  `ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1` (solo loopback).
- **La misión no recibe el plan por la API**: Fiber lee un manifiesto fijo desde la variable
  `ORCHESTOR_MISSION_MANIFEST` al arrancar. El manifiesto ata proyecto, commit base, objetivo
  (máx. 1200 caracteres), asignaciones (agente + archivos permitidos), presupuesto y aceptación
  (`node --test`). Por eso **cada trabajo necesita su propio manifiesto y un arranque de Fiber con él**.
- Agentes: Claude supervisor → Codex + Antigravity → Claude auditor. Evidencia en `evidence/<run_id>.json`.
  Antigravity necesita `ORCHESTOR_AGY_KEYCHAIN_CLI=1` solo en una corrida autorizada.

## Flujo
1. El FDE toma un trabajo (o crea uno propio) y pulsa **Lanzar** en el detalle, escribiendo el objetivo.
2. La app inserta una fila en `lanzamientos` (`pendiente`) y agrega un evento a la línea de tiempo.
3. El servicio puente (`prototipo/puente/`, en la Mac) consulta Supabase cada pocos segundos (solo
   llamadas salientes; sin túnel ni puertos abiertos), toma el lanzamiento (`pendiente → tomado`).
4. El puente crea el proyecto desechable en Fiber, genera el manifiesto desde la plantilla E2E_MANIFEST_006
   (cambia proyecto, base, objetivo, asignaciones, archivos permitidos), arranca Fiber con ese manifiesto
   y abre la misión.
5. Mientras corre, copia estado (`en_curso`), eventos y al final `verificado`/`fallido` con
   resultado (candidato, archivos, pruebas, veredicto del auditor) a `lanzamientos` y `eventos_trabajo`.
6. El iPhone solo lee esas filas.

## Reglas de seguridad
- El puente usa la clave de servicio de Supabase desde un archivo local `puente/.env` (ignorado por git); nunca se imprime.
- No lanza nada sin una fila `pendiente` creada por un FDE asignado (RLS). Un solo lanzamiento activo por trabajo.
- Fiber y el puente solo hablan por 127.0.0.1. La primera misión real requiere autorización del usuario.

## Cambios de esquema
`prototipo/supabase/cambios-06.sql`: tabla `lanzamientos` con RLS. No se aplica desde aquí.

## Preguntas abiertas
1. Asignaciones: el primer corte reparte dos módulos genéricos entre Codex y Antigravity. ¿Quién define los archivos reales de cada trabajo?
2. Proyecto base: cada trabajo parte de un repositorio desechable vacío. ¿Debe enlazarse un repositorio real del cliente?
3. Aprobación: ¿se mantiene la autorización manual del usuario para cada misión real, o se pasa a un tope por día?
4. Clave de servicio en la Mac vs. un usuario de Supabase dedicado para el puente.

## Decisiones posteriores (2026-11-19)
- Cada FDE usa sus propias suscripciones (Codex, Antigravity, Claude), sin APIs de pago.
- Meta: Fiber y el puente empaquetados dentro de la app de escritorio (Tauri, sidecar); el iPhone solo lee.
- El puente de la app usará la sesión del FDE, no la clave `service_role` (cambia el SQL de cambios-06).
- Windows: aislamiento directo con AppContainer / token restringido, sin modo básico. Fiber hoy exige macOS (`sandbox-exec`, llavero).
- Pendiente: probar en la PC Windows (SSH: ver memoria) que los tres agentes arrancan dentro de un AppContainer.
- Mientras tanto, en la Mac: `puente/arrancar.sh` o `puente/instalar-servicio.sh`.
