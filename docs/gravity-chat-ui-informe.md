# Informe: Interfaz del chat de orquestación (`gravity/chat-ui`)

Fecha: 2026-11-20  
Rama: `gravity/chat-ui` (salida de `fiber-rust`)

## Resumen de lo implementado

Se implementó la interfaz del chat de orquestación de Castor en Svelte 5 + TypeScript (`bun`, sin Node) contra el contrato del comando Tauri `chat_castor`.

### 1. Servicio y pruebas (`chat_castor`)
- `prototipo/src/lib/servicios/chatCastor.ts`:
  - Tipos del contrato: `IntencionChatCastor`, `ContextoChatCastor`, `RespuestaChatCastor`.
  - `validarContextoChat`: verifica que existan `proyecto_id` (trabajo vinculado), `repo` y `base_commit` antes de enviar; informa exactamente qué falta y bloquea el envío si está incompleto.
  - `requiereConfirmacionAccion`: marca `cancelar` como acción que requiere confirmación explícita.
  - `crearServicioChatCastor(invocar = invoke)` y `servicioChatCastor`: invoca `chat_castor` de forma asíncrona sin datos simulados en la app.
- `prototipo/src/lib/servicios/chatCastor.test.ts`: pruebas unitarias con doble de `invoke` (5 pruebas).

### 2. Estado local persistente por proyecto
- `prototipo/src/lib/estado/chats.svelte.ts`:
  - Historial de conversación por proyecto (`proyectoId`) y configuración local de contexto Git (`repo`, `base_commit`, `test_command`) persistidos en `localStorage` con `try/catch`.
- `prototipo/src/lib/estado/chats.test.ts`: pruebas de persistencia y recarga tras reinicio (2 pruebas).

### 3. Sección «Chats» en la barra lateral y navegación
- `prototipo/src/lib/layout/ListaChats.svelte`: bloque «CHATS» debajo de «PROYECTOS» en la barra lateral de Castor (`Barras.svelte`), con botón `+` para abrir el chat de un proyecto sin conversación y lista de proyectos con su último mensaje o estado de fase.
- `prototipo/src/lib/layout/Barras.svelte`, `prototipo/src/lib/estado/navegacion.svelte.ts`, `prototipo/src/lib/modulos/registro.ts`, `prototipo/src/lib/iconos.ts`: registro de la pantalla `chat`, ícono `chat` y contenedor desplazable para «Proyectos» + «Chats» sin desplazar la tarjeta DEVSEC ni «Tu cuenta».

### 4. Módulo de chat (`prototipo/src/lib/modulos/chat/`)
- `VistaChat.svelte`:
  - Muestra el contexto del proyecto (`Proyecto.trabajo_id`, `repo`, `base_commit`, `test_command?`).
  - Si el proyecto no está vinculado a un trabajo, explica cómo usar el selector **«Vincular a un trabajo»** en la vista del proyecto (con botón directo para abrirlo) y deshabilita el envío.
  - Si faltan `repo` o `base_commit`, indica qué falta y no envía nada hasta completarlos.
- `ListaMensajes.svelte`: historial accesible (`role="log"`, `aria-live="polite"`), renderizado de tarjetas de plan y confirmación explícita antes de ejecutar `servicioObjetivos.cancelar(id)`.
- `TarjetaPlan.svelte`: muestra el plan por fases con el prompt de cada una, título y criterio editables, aviso de verificación con Fiber (*«Cada fase se verifica con el motor Fiber (pruebas + auditoría). Si una fase no pasa, no se continúa con la siguiente.»*) y botón de confirmación explícita **«Enviar al orquestador»** (`servicioObjetivos.crear` + `servicioObjetivos.continuar`). No duplica la validación de Rust.
- `CompositorChat.svelte`: teclado (`Enter` envía, `Shift+Enter` salto de línea), foco accesible, sugerencias rápidas e icono de carga con `.gira` (sin `backdrop-filter`).
- `AvanceObjetivo.svelte`: muestra debajo del chat el avance real del objetivo (fase actual y estado por fase) leído de `servicioObjetivos.listar()` con sondeo no bloqueante cada 5 s.

## Verificación
- `bun test` en `prototipo/`: **158 pass, 0 fail** (28 archivos, 517 aserciones; incluye 7 pruebas nuevas para `chatCastor` y `chats.svelte`).
- `bunx --bun svelte-check --tsconfig ./tsconfig.json` en `prototipo/`: **0 errors, 0 warnings**.
- Límite de líneas (`bun run lineas`): todos los archivos nuevos y modificados están muy por debajo de 950 líneas (el mayor, `VistaChat.svelte`, tiene ~300 líneas).
- No se modificaron archivos prohibidos (`prototipo/.gitignore`, `bun.lock`, `package.json`, `vite.config.ts`, `supabase/cambios-05.sql`, `wrangler.jsonc`, `vite.tauri.config.ts`) ni `modulos/persistente/`.
- Nota: no se lanzó `tauri dev` en ventana gráfica ni misiones reales desde esta sesión; queda pendiente la revisión visual en `tauri dev` una vez integrado el comando Rust `chat_castor` de Codex.
