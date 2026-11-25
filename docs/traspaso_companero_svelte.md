# Traspaso de integración Svelte + Tauri

Las cuatro firmas de los comandos se verificaron en `prototipo/src-tauri/src/vista_fases.rs`; están registradas en el handler de `src-tauri/src/lib.rs:92-97`. Las claves de argumentos en `invoke` usan camelCase.

## Comandos a conectar

```ts
import { invoke } from '@tauri-apps/api/core';

type ContextoProyecto = {
  repo: string;
  base_commit: string;
  archivos_codigo: string[];
  archivos_pruebas: string[];
  comando_pruebas: string | null;
};

type FasePrevista = {
  id: string;
  titulo: string;
  area: string;
  detalle: string;
  archivos: string[];
  depende_de?: string[];
};

const contexto = await invoke<ContextoProyecto>('detectar_contexto_proyecto', { repo });
const guardadas = await invoke<FasePrevista[] | null>('fases_previstas_guardadas', { prompt, repo });
const fases = await invoke<FasePrevista[]>('planificar_fases', { prompt, repo });
const objetivo = await invoke<Record<string, unknown>>('crear_objetivo_por_fases', {
  prompt,
  repo,
  plantilla, // JSON válido para fiber_rs::objetivos::NuevoObjetivo
  cuentaCodex: null, // opcional
});
```

Firmas reales (incluyendo tipos de retorno Rust):

- `detectar_contexto_proyecto(repo: String) -> Result<ContextoProyecto, String>` — `vista_fases.rs:14-23`. `ContextoProyecto` contiene `repo`, `base_commit`, `archivos_codigo`, `archivos_pruebas`, `comando_pruebas` (`fiber-rs/src/contexto_proyecto.rs:4-11`).
- `fases_previstas_guardadas(prompt: String, repo: String) -> Result<Option<Vec<FasePrevista>>, String>` — `vista_fases.rs:91-101`. `None` significa que no hay caché para esa combinación actual de prompt, repo y HEAD.
- `planificar_fases(prompt: String, repo: String) -> Result<Vec<FasePrevista>, String>` — `vista_fases.rs:77-89`. Ejecuta en `spawn_blocking`; muestra estado de carga y permite manejar fallo.
- `crear_objetivo_por_fases(prompt: String, repo: String, plantilla: serde_json::Value, cuenta_codex: Option<String>) -> Result<serde_json::Value, String>` — `vista_fases.rs:103-133`. Requiere fases guardadas para el mismo prompt/repo/HEAD. `plantilla` debe deserializar como `NuevoObjetivo`; `cuentaCodex` se omite o pasa `null` si no corresponde.

El comando existente `actividad_corrida(app, mision, desde, objetivo_id?, tarea_id?)` devuelve pasos incrementales; cada paso tiene `ruta: Option<String>` en Rust (`fiber-rs/src/actividad_corrida.rs:6-28`). En TS está tipada como `ruta?: string | null` y se conserva en el adaptador (`prototipo/src/lib/servicios/vistaFases.ts:15-28, 49-50, 104-116`). No descartes `ruta`: `LineaActividad` la usa para presentar el archivo asociado. Si se llama directamente, pasar `mision` y `desde` como mínimos; `objetivoId` y `tareaId` se convierten a `objetivo_id`/`tarea_id` en el payload Tauri.

## Errores que debe tratar la UI

Todos los comandos devuelven `Result<…, String>`; Tauri rechaza el `Promise` y el mensaje llega como error. Mostrar el error en la vista y dejar reintentar, en vez de asumir listas vacías.

- Contexto: ruta inexistente/no accesible, repo Git inválido o sin commits (`contexto_proyecto.rs:13-23`).
- Fases guardadas: error de carpeta de datos o caché; una respuesta `null` es ausencia normal, no error.
- Planificar: error de carpeta de datos, agente/proveedor o planificación; errores internos del hilo tienen prefijo `Fallo interno del hilo de planificación`.
- Crear: caché ausente/obsoleta (`No hay fases previstas guardadas…`), plantilla inválida, validación de fases o error de creación. Tras `HEAD` distinto hay que volver a planificar.
- Actividad: IDs/alcance inválidos, lectura de actividad o hilo fallido. Un fallo transitorio conserva la actividad previa; componente actual detiene el sondeo tras el umbral configurado.

## Piezas listas

- Servicio y tipos básicos: `prototipo/src/lib/servicios/vistaFases.ts`; ya exporta `planificarFases` y `actividadCorrida`. Añadir allí las envolturas de `detectar_contexto_proyecto`, `fases_previstas_guardadas` y `crear_objetivo_por_fases` para mantener el patrón.
- Vista de preview de plan: `prototipo/src/lib/modulos/persistente/FasesPrevistas.svelte`; ya llama `planificarFases` y muestra estados de carga/error/fases.
- Formulario y contrato de creación: `CrearObjetivo.svelte` y `TrabajoPersistente.svelte`; el formulario ya arma una plantilla `NuevoObjetivo` desde el contexto y maneja error de guardado. Conectar el flujo por fases al lado de este formulario, sin reemplazar el flujo de creación actual.
- Actividad en vivo: `ActividadEnVivo.svelte` adapta cada paso con `convertirPasoActividad` y representa rutas en `LineaActividad.svelte`; ya evita consultas solapadas y limpia su intervalo al desmontarse.
- Registro de comandos: `prototipo/src-tauri/src/lib.rs:92-97` incluye los cuatro comandos y `actividad_corrida`.
