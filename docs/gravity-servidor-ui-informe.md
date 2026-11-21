# Informe: Interfaz para el servidor Castor embebido (`gravity/servidor-ui`)

Fecha: 2026-11-20  
Rama: `gravity/servidor-ui` (base `fiber-rust`)  
Worktree: `/Users/osariii/Documents/ORCHESTOR_F8/castor-servidor-ui`

---

## 1. Contexto y objetivos

La aplicación de escritorio Castor (Tauri 2 + Svelte 5, Rust y Svelte sin dependencias de Node ni Go en ejecución) dependía históricamente de un servidor Go externo en `127.0.0.1:8080`. En una instalación nueva o equipo limpio, la aplicación iniciaba con apariencia vacía silenciosa: la barra lateral mostraba «No hay proyectos disponibles» sin reportar ningún error al usuario, a pesar de que la invocación a `listar_proyectos` o `listar_dispositivos` había fallado por falta de conexión o de token.

Mientras Codex porta e integra dicho servidor en Rust dentro de `src-tauri` (en su propio worktree), este encargo implementa la contraparte completa de interfaz en Svelte 5:
1. **Estados de error honestos**: Detección y distinción estricta entre fallos del servidor y listas vacías reales, con aviso claro y accionable en español y botón «Reintentar».
2. **Creación de proyectos propios**: Formulario corto desde el botón `+` de PROYECTOS con invocación al comando Tauri `crear_proyecto`.
3. **Eliminación de la fricción del token**: Ante `sin_token`, no se pide pegar un token; se presenta el aviso honesto mientras el servidor embebido lo genera automáticamente.
4. **Disponibilidad inmediata en Chats**: Acceso y ofrecimiento directo para abrir el chat del proyecto recién creado.

---

## 2. Detalle de cambios por tarea

### Tarea 1: Estados de error honestos («vacío de verdad» vs. «falló»)
- **Módulo de normalización de errores** (`prototipo/src/lib/estado/servidor.ts`):
  - Normaliza errores provenientes del backend Tauri (`ErrorServicio`: `sin_conexion`, `no_autorizado`, `sin_token`, `servidor`) o fallos de red en una estructura tipada `ErrorServidorCastor`.
- **Estado reactivo de proyectos y reuniones** (`prototipo/src/lib/estado/proyectos.svelte.ts` y `reuniones.svelte.ts`):
  - `cargarProyectos()` y `cargarReuniones()` capturan fallos y registran el error estructurado sin silenciarlo con listas vacías ficticias.
  - Se expone `obtenerErrorServidorBarra()` para consolidar el estado de error de proyectos, dispositivos y reuniones.
  - Función `reintentarCargaServidor()` que reintenta en paralelo la carga de proyectos, dispositivos y reuniones.
- **Barra lateral** (`prototipo/src/lib/layout/ListaProyectos.svelte`):
  - Si el servidor falla: muestra un contenedor de alerta honesto con título destacado **«No se pudo conectar con el servidor de Castor»**, descripción del motivo (`sin_conexion`, `sin_token`, `no_autorizado`, `servidor`) y botón **«Reintentar»** con retroalimentación visual de carga.
  - Si el servidor responde correctamente pero no existen proyectos («vacío de verdad»): muestra un estado limpio indicando «No hay proyectos todavía» y ofrece un botón directo para **«Crear proyecto»**.
- **Módulos DEVSEC** (`prototipo/src/lib/modulos/reuniones/Reuniones.svelte` y `Panel.svelte`):
  - En `Reuniones.svelte`, se reemplazó el `.catch(() => [])` silencioso por el uso del estado `reuniones`. Si falla la conexión, muestra la alerta con botón «Reintentar» en lugar de decir erróneamente «Aún no hay sesiones».
  - En `Panel.svelte`, el resumen informa si hubo error al comunicar con el servidor Castor en lugar de fingir cero sesiones.

### Tarea 2: Crear proyecto propio desde el «+» de PROYECTOS
- **Contrato de tipos** (`prototipo/src/lib/tipos.ts` y `prototipo/src/lib/servicios/tipos.ts`):
  - Se agregó la interfaz `DatosNuevoProyecto { nombre: string; repo?: string; base_commit?: string; }`.
  - Se añadieron `repo?: string;` y `base_commit?: string;` al tipo `Proyecto`.
  - Se añadió el método `crearProyecto(datos: DatosNuevoProyecto): Promise<Proyecto>;` a la interfaz `Servicios`.
- **Implementación en Tauri y adaptadores** (`prototipo/src/lib/servicios/tauri/index.ts`, `mapeo.ts`, `supabaseEscritorio.ts`):
  - Invocación de `invoke('crear_proyecto', { nombre, repo, base_commit })` coincidente con el comando Rust implementado por Codex.
  - Función `mapearProyecto(crudo: unknown): Proyecto` para adaptar la respuesta del servidor conservando todas las propiedades del dominio.
  - `serviciosReales` en `supabaseEscritorio.ts` delega a `serviciosTauri.crearProyecto` en entorno de escritorio.
- **Formulario `ModalCrearProyecto.svelte`** (`prototipo/src/lib/layout/ModalCrearProyecto.svelte`):
  - Formulario modal accesible (`role="dialog"`, `aria-modal="true"`, cierre con tecla Escape o botón Cancelar).
  - Campos: Nombre del proyecto (obligatorio), Ruta del repositorio (opcional), Commit base (opcional).
  - Manejo de estados de carga, validación en español y reporte de errores en caso de fallo del backend.
- **Flujo al crear** (`crearProyectoPropio` en `proyectos.svelte.ts`):
  - Si se proporcionaron `repo` o `base_commit`, se persisten en el contexto local del chat (`guardarContextoLocal`).
  - Recarga reactiva de proyectos (`cargarProyectos()`).
  - Apertura inmediata del chat y selección en el lienzo (`seleccionarChatProyecto(id)`, `abrirChat()`, `nav.abierto = id`).

### Tarea 3: Quitar la fricción del token
- Ante el código de error `sin_token` devuelto por el cliente HTTP de Tauri:
  - La interfaz ya no solicita ni pide al usuario introducir o pegar un token manualmente.
  - Muestra el aviso de la tarea 1 informando que se espera la inicialización del servidor de Castor, con el botón «Reintentar», permitiendo la conexión una vez que el servidor embebido genere su credencial local de forma transparente.

### Tarea 4: Bloque «Chats» y disponibilidad del nuevo proyecto
- **Actualización de `ListaChats.svelte`** (`prototipo/src/lib/layout/ListaChats.svelte`):
  - Cuando se crea un proyecto, `crearProyectoPropio` inicializa la conversación de chat y abre la pantalla `chat`.
  - En la lista de chats, si no hay conversaciones activas, se ofrece un botón directo para cada proyecto disponible («Abrir chat de [Nombre]»).
  - Si existen proyectos sin chat iniciado, se despliega una sección de acceso rápido para abrirlos directamente.
  - Ante error de conexión con el servidor, no muestra «Sin conversaciones activas» engañoso, sino que advierte que los chats no están disponibles mientras el servidor no responda.

---

## 3. Archivos modificados y creados

| Archivo | Tipo | Descripción |
|---|---|---|
| `prototipo/src/lib/tipos.ts` | Modificado | Agrega `repo`, `base_commit` a `Proyecto` y define `DatosNuevoProyecto`. |
| `prototipo/src/lib/servicios/tipos.ts` | Modificado | Agrega `crearProyecto` a la interfaz `Servicios`. |
| `prototipo/src/lib/servicios/tauri/mapeo.ts` | Modificado | Añade función exportada `mapearProyecto`. |
| `prototipo/src/lib/servicios/tauri/index.ts` | Modificado | Conecta `crearProyecto` con `invoke('crear_proyecto', ...)`. |
| `prototipo/src/lib/servicios/supabaseEscritorio.ts` | Modificado | Implementa `crearProyecto` delegando a `serviciosTauri`. |
| `prototipo/src/lib/estado/servidor.ts` | **Nuevo** | Normalización de errores `ErrorServicio` (`sin_conexion`, `sin_token`, `no_autorizado`, `servidor`). |
| `prototipo/src/lib/estado/reuniones.svelte.ts` | **Nuevo** | Estado reactivo y carga honesta de reuniones con detección de fallos. |
| `prototipo/src/lib/estado/proyectos.svelte.ts` | Modificado | Estado de error y carga, `crearProyectoPropio`, `reintentarCargaServidor`. |
| `prototipo/src/lib/estado/index.ts` | Modificado | Re-exporta `reuniones`, `servidor` y nuevas funciones de creación y reintento. |
| `prototipo/src/lib/layout/ModalCrearProyecto.svelte` | **Nuevo** | Componente de diálogo modal para crear proyecto propio con repo y base_commit. |
| `prototipo/src/lib/layout/ListaProyectos.svelte` | Modificado | Aviso honesto de error con botón Reintentar y estado «vacío de verdad». |
| `prototipo/src/lib/layout/Barras.svelte` | Modificado | Botón `+` en PROYECTOS abre el modal de creación de proyectos. |
| `prototipo/src/lib/layout/ListaChats.svelte` | Modificado | Ofrece abrir chat de proyectos nuevos y refleja honestamente el estado del servidor. |
| `prototipo/src/lib/modulos/reuniones/Reuniones.svelte` | Modificado | Muestra error honesto y botón reintentar en vez de lista vacía silenciosa. |
| `prototipo/src/lib/modulos/panel/Panel.svelte` | Modificado | Resumen honesto ante errores de servidor y uso del estado centralizado de reuniones. |
| `prototipo/src/App.svelte` | Modificado | Invoca `cargarReuniones` junto con `cargarProyectos` al iniciar sesión. |
| `prototipo/src/lib/estado/proyectos.test.ts` | Modificado | Pruebas de `crearProyectoPropio`, distinción vacío/fallo, error `sin_token` y reintento. |
| `prototipo/src/lib/servicios/tauri/mapeo.test.ts` | Modificado | Pruebas de mapeo de proyectos individuales creados vía `POST /proyectos`. |
| `prototipo/src/lib/estado/avisos.test.ts` | Modificado | Compatibilidad del doble con `crearProyecto`. |
| `prototipo/src/lib/estado/dispositivos.test.ts` | Modificado | Compatibilidad del doble con `crearProyecto`. |
| `prototipo/src/lib/estado/trabajos.test.ts` | Modificado | Compatibilidad del doble con `crearProyecto`. |
| `docs/gravity-servidor-ui-informe.md` | **Nuevo** | Informe técnico detallado de la entrega. |

---

## 4. Verificación y resultados

1. **Pruebas unitarias (`bun test` en `prototipo/`)**:
   - Resultado: **168 pruebas pasando, 0 fallos** en 28 archivos de prueba.
   - Incluye pruebas para la normalización de errores, creación de proyecto propio, apertura automática de chat/lienzo, manejo de `sin_token` y recuperación tras reintento.

2. **Chequeo de tipos y accesibilidad (`bun run svelte-check` en `prototipo/`)**:
   - Resultado: **0 errores, 0 advertencias** en 995 archivos analizados.

3. **Compilación de producción (`bun run build` en `prototipo/`)**:
   - Resultado: **Éxito total en 2.47 s**. Generación correcta de artefactos Vite/Svelte en `dist/`.

4. **Compilación de Rust (`cargo check` en `prototipo/src-tauri`)**:
   - Resultado: **Terminado sin errores** (`Finished dev profile [unoptimized + debuginfo]`).

5. **Reglas obligatorias**:
   - Todo el código y textos de usuario están en español neutro sin voseo.
   - No se utilizaron datos ficticios en código de producción (dobles únicamente en archivos `*.test.ts`).
   - No se modificaron archivos restringidos (`prototipo/.gitignore`, `bun.lock`, `package.json`, `vite.config.ts`, `supabase/cambios-05.sql`, `wrangler.jsonc`, `vite.tauri.config.ts`).
   - No se ejecutó `git push` ni se lanzaron agentes o misiones reales.
