# Informe: Rutas de alcance en la interfaz del chat (`gravity/chat-ui-rutas`)

Fecha: 2026-11-20  
Worktree: `/Users/osariii/Documents/ORCHESTOR_F8/castor-chat-ui2`  
Rama: `gravity/chat-ui-rutas` (salida de `gravity/chat-ui`)

## Cambios realizados

1. **Servicio y validación (`prototipo/src/lib/servicios/chatCastor.ts`)**:
   - Se amplió `ContextoChatCastor` con `archivos_codigo?: string[]`, `archivos_pruebas?: string[]` y `carpeta_docs?: string` (además de `test_command?: string` y `objetivo_id?: string`).
   - Se añadieron `parsearListaRutas`, `validarRutaArchivoFiber`, `validarCarpetaDocs`, `validarRutasAlcance` y `esMensajeControl`.
   - Validación previa al envío:
     - Exige rutas exactas relativas dentro de `src/`, `tests/`, `workflows/` o `docs/`.
     - Rechaza rutas absolutas, con `..`, con barras invertidas `\` o con comodines (`*`, `?`, `[`).
     - Valida que `carpeta_docs` (opcional) viva dentro de `docs/`.
     - Impide que una misma ruta aparezca en `archivos_codigo` y `archivos_pruebas`.
     - Para peticiones de construcción exige que ambas listas no estén vacías antes de invocar Tauri; para controles (`estado`, `informe`, `pausar`, `continuar`, `cancelar`, `ayuda`) no exige esas listas.

2. **Persistencia local por proyecto (`prototipo/src/lib/estado/chats.svelte.ts`)**:
   - Se amplió `ContextoLocalProyecto` para guardar `archivos_codigo`, `archivos_pruebas`, `carpeta_docs` y `test_command` junto a `repo` y `base_commit` en `localStorage` (con compatibilidad hacia atrás y `try/catch`).

3. **Interfaz del chat**:
   - `prototipo/src/lib/modulos/chat/VistaChat.svelte`: panel de contexto ampliado con campos multilínea para `archivos_codigo` y `archivos_pruebas`, además de `carpeta_docs` y `test_command`, con mensajes claros de validación en español neutro.
   - `prototipo/src/lib/modulos/chat/TarjetaPlan.svelte`: muestra por cada fase las rutas exactas de `manifiesto.authorized_files` antes de pulsar «Enviar al orquestador».

4. **Pruebas (`chatCastor.test.ts` y `chats.test.ts`)**:
   - Cobertura de listas vacías, rutas con `..`, absolutas, comodines, raíz no permitida, carpeta `docs/` inválida, solapamiento código/pruebas, controles sin listas de archivos y persistencia local.

## Verificación
- `bun test` en `/Users/osariii/Documents/ORCHESTOR_F8/castor-chat-ui2/prototipo`: **164 pass, 0 fail** (28 archivos, 542 aserciones).
- `bunx --bun svelte-check --tsconfig ./tsconfig.json`: **0 errors, 0 warnings**.
- Sin cambios en archivos prohibidos ni en la rama del repositorio principal (`castor-app-diseno`).
