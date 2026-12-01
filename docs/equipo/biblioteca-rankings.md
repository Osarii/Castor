# Biblioteca · Rankings y empresas (contrato L2 para la interfaz)

Este documento define los comandos Tauri, tipos TypeScript y funciones puras que debe usar el agente que implemente la interfaz de **L2 (Rankings y empresas)** dentro del panel `Skills y plugins`.

Todo es **carga diferida**: no se ejecuta nada al arrancar Quimera ni al importar estos módulos. Las descargas de `trending-data.json` y `companies.json` ocurren únicamente en `src-tauri` con `reqwest`, limitadas a `https://www.aitmpl.com` y `https://aitmpl.com`, con validación estricta, caché en disco versionada y respaldo en caché si la red o el formato remoto fallan.

---

## 1. Archivos que debe importar la interfaz

- Tipos y funciones puras: `prototipo/src/lib/modulos/skills/rankingsModelo.ts`
- Servicio diferido (IPC): `prototipo/src/lib/modulos/skills/rankingsServicio.ts`
- Utilidades existentes de catálogo y detalle (L1):
  - `prototipo/src/lib/modulos/skills/catalogoModelo.ts` (`insigniaSeguridad`, `nombreTipo`, `nombreTipoSingular`, `textoAutor`, `textoLicencia`, `tiposPrincipales`, `tiposExtra`)
  - `prototipo/src/lib/modulos/skills/catalogoServicio.ts` (`servicioCatalogo().obtenerDetalle(id)`, `limpiarErrorBiblioteca`)
  - `prototipo/src/lib/modulos/skills/DetalleElemento.svelte` (para abrir detalle si el elemento tiene `catalogoId`)

---

## 2. Comandos Tauri (`biblioteca(accion, datos)`)

El servicio `servicioRankings()` envuelve las siguientes acciones del comando `biblioteca`:

| Acción | Parámetros (`datos`) | Respuesta validada |
| --- | --- | --- |
| `ranking` | `{ lista?: 'dia' \| 'semana' \| 'subida' \| 'instalados', tipo?: 'todos' \| TipoElemento, limite?: number, forzar?: boolean }` | `RespuestaRanking` |
| `rankings_resumen` | `{ tipo?: 'todos' \| TipoElemento, limite?: number, forzar?: boolean }` | `RespuestaRankingsResumen` |
| `empresas` | `{ origen?: 'todas' \| 'oficial' \| 'comunidad', texto?: string, orden?: 'instalaciones' \| 'componentes' \| 'recientes' \| 'nombre', limite?: number, forzar?: boolean }` | `RespuestaEmpresas` |
| `empresa_detalle` | `{ slug: string, forzar?: boolean, cargarCatalogo?: boolean }` | `DetalleEmpresa` |

Notas del backend:
- Errores siempre llevan prefijo `BIBLIOTECA_...`: usar `limpiarErrorBiblioteca(err, respaldo)` antes de mostrarlos.
- `ranking` y `empresas` enriquecen con `components.json` **solo si ya está en caché**, sin disparar descargas extra de 3 MB.
- `empresa_detalle` carga `components.json` bajo demanda (`cargarCatalogo: true` por defecto) **solo cuando la empresa declara componentes** y aún no hay catálogo en caché. Si la empresa no declara componentes, nunca descarga `components.json`.
- Si falla `trending-data.json` y se pide `lista: 'instalados'` existiendo catálogo en caché, el backend cae a `components.json` indicando la fuente real (`components.json`), su fecha y un `aviso` explícito. Para `dia`, `semana` y `subida` nunca inventa cifras.
- Acciones puras de caché en el motor (`fiber_rs::biblioteca::comando`): `ranking_cache`, `rankings_resumen_cache`, `empresas_cache`, `empresa_detalle_cache` y `estado_cache` (que incluye `tendencias` y `empresas`).

---

## 3. Tipos TypeScript (`rankingsModelo.ts`)

### Filtros y enums

```ts
export type TipoRanking = 'dia' | 'semana' | 'subida' | 'instalados';
export type FiltroTipoRanking = 'todos' | TipoElemento;
export type OrigenEmpresa = 'oficial' | 'comunidad';
export type FiltroOrigenEmpresa = 'todas' | OrigenEmpresa;
export type OrdenEmpresas = 'instalaciones' | 'componentes' | 'recientes' | 'nombre';
export type EstadoComponentesEmpresa =
  | 'completos'
  | 'parciales'
  | 'sin_catalogo'
  | 'no_disponibles';

export type FiltroRanking = {
  lista?: TipoRanking;
  tipo?: FiltroTipoRanking;
  limite?: number;
};

export type FiltroEmpresas = {
  origen?: FiltroOrigenEmpresa;
  texto?: string;
  orden?: OrdenEmpresas;
  limite?: number;
};
```

### Rankings

```ts
export type ElementoRanking = {
  posicion: number;
  catalogoId: string | null;       // null si no se puede identificar inequívocamente en components.json
  idFuente: string | null;
  tipo: TipoElemento | null;
  name: string;
  category: string;
  path: string;
  downloadsToday: number | null;
  downloadsWeek: number | null;
  downloadsMonth: number | null;
  downloadsTotal: number;
  installersWeek: number | null;
  installersPrevWeek: number | null;
  deltaInstaladores: number | null;
  crecimientoPorcentaje: number | null;
  author: string | null;
  license: string | null;
  skillspector: RevisionSeguridad | null;
  politica: string | null;
  disponibleEnCatalogo: boolean;
};

export type RespuestaRanking = {
  version: number;
  lista: TipoRanking;
  tipo: FiltroTipoRanking;
  fuente: string;                  // URL final (ej. https://aitmpl.com/trending-data.json)
  fechaDato: string | null;        // lastUpdated de la fuente, si existe
  actualizadoEn: number;           // Unix en segundos de la consulta/caché
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;           // "Cifras de instalaciones registradas en el catálogo de aitmpl.com, no globales."
  total: number;
  limite: number;
  tiposDisponibles: TipoElemento[];
  items: ElementoRanking[];
};

export type RespuestaRankingsResumen = {
  version: number;
  tipo: FiltroTipoRanking;
  limite: number;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  tiposDisponibles: TipoElemento[];
  dia: ElementoRanking[];
  semana: ElementoRanking[];
  subida: ElementoRanking[];
  instalados: ElementoRanking[];
};
```

### Empresas

```ts
export type ResumenEmpresa = {
  slug: string;
  name: string;
  description: string;
  website: string | null;
  github: string | null;
  githubUrl: string | null;        // Normalizado a https://github.com/... si es válido
  official: boolean;
  origen: OrigenEmpresa;           // 'oficial' | 'comunidad'
  installs: number;
  counts: Record<string, number>;
  totalComponentes: number | null;
  componentesDeclarados: number;
  componentesResueltos: number;
  estadoComponentes: EstadoComponentesEmpresa;
  lastAdded: string | null;
};

export type RespuestaEmpresas = {
  version: number;
  origen: FiltroOrigenEmpresa;
  orden: OrdenEmpresas;
  fuente: string;                  // URL final (ej. https://aitmpl.com/companies.json)
  fechaDato: string | null;        // última fecha lastAdded reportada, si existe
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  totalEmpresas: number;
  totalOficiales: number;
  totalComunidad: number;
  totalFiltradas: number;
  items: ResumenEmpresa[];
};

export type DetalleEmpresa = {
  version: number;
  fuente: string;
  fechaDato: string | null;
  actualizadoEn: number;
  desdeCache: boolean;
  aviso: string;
  alcanceCifras: string;
  empresa: ResumenEmpresa;
  componentesDeclarados: string[];
  componentes: ResumenElemento[];
  componentesNoResueltos: string[];
};
```

---

## 4. Constantes y funciones puras (`rankingsModelo.ts`)

| Símbolo | Uso recomendado en la interfaz |
| --- | --- |
| `NOTA_ALCANCE_CIFRAS` | Texto legal/informativo sobre que las cifras son solo de `aitmpl.com`, no globales. |
| `listasRanking` | Pestañas o selectores para las 4 listas (`dia`, `semana`, `subida`, `instalados`). |
| `filtrosOrigenEmpresa` | Chips/filtro para `Todas`, `Oficiales` y `Comunidad`. |
| `ordenesEmpresa` | Selector de orden (`instalaciones`, `componentes`, `recientes`, `nombre`). |
| `nombreListaRanking(lista)` | Título legible de la lista activa. |
| `formatearNumero(valor)` | Formato numérico en español (`'Sin dato'` si es nulo). |
| `formatearFechaDato(fechaIso, actualizadoEnUnix)` | Fecha legible priorizando `fechaDato` de la fuente y cayendo a `actualizadoEn`. |
| `etiquetaFuente(url)` | Etiqueta compacta (`aitmpl.com/trending-data.json`). |
| `resumirFuenteFecha(respuesta)` | Devuelve `{ fuente, nombreFuente, fechaTexto, desdeCache, alcanceCifras }` para mostrar en el encabezado o pie de cada lista. |
| `metricaPrincipalRanking(item, lista)` | Devuelve `{ valor, etiqueta }` para la columna/insignia principal de cada fila. |
| `formatearVariacionSemanal(delta, porcentaje)` | Muestra crecimiento en `En subida` (ej. `+40 (+50 %)`, `Sin cambio`, `Sin dato previo`). |
| `insigniaOrigenEmpresa(official)` | Devuelve `{ clase: 'trabajando' \| 'hecha', etiqueta: 'Oficial' \| 'Comunidad', detalle }` alineado con los tokens y estilos de Quimera. |
| `mensajeComponentesEmpresa(estado, declarados, resueltos)` | Devuelve `{ disponibles, etiqueta, detalle }` explicando con honestidad cuando la fuente no especifica componentes. |
| `resumenConteosEmpresa(counts)` | Lista ordenada de `{ tipo, nombre, cantidad }` para mostrar conteos declarados por tipo. |
| `urlExternaSegura(url)` | Valida `https://`/`http://` sin credenciales antes de renderizar un enlace externo. |
| `separarEmpresasPorOrigen(empresas)` | Agrupa en `{ oficiales, comunidad }` sin volver a invocar IPC. |
| `filtrarYOrdenarEmpresas(empresas, filtro)` | Filtrado/búsqueda/orden instantáneos en memoria sobre `RespuestaEmpresas.items`. |
| `ordenarRankingLocal(items, lista)` | Reordena elementos localmente recalculando `posicion`. |
| `validarRespuestaRanking`, `validarRespuestaRankingsResumen`, `validarRespuestaEmpresas`, `validarDetalleEmpresa` | Validación estricta de contratos IPC (ya aplicada dentro de `rankingsServicio.ts`). |

---

## 5. Servicio diferido (`rankingsServicio.ts`)

```ts
import { servicioRankings } from './rankingsServicio';
import { limpiarErrorBiblioteca } from './catalogoServicio';

const api = servicioRankings();

// Opción A: una lista puntual (Top del día, semana, subida o más instalados)
const ranking = await api.consultarRanking({ lista: 'dia', tipo: 'todos', limite: 25 }, false);

// Opción B: las cuatro listas en una sola llamada
const resumen = await api.consultarResumenRankings('todos', 10, false);

// Empresas (oficiales y comunidad)
const empresas = await api.consultarEmpresas({ origen: 'todas', orden: 'instalaciones' }, false);

// Detalle de empresa (con componentes resueltos solo si la fuente los declara)
const detalle = await api.obtenerDetalleEmpresa('anthropic', { forzar: false, cargarCatalogo: true });
```

Para pruebas de interfaz con dobles de prueba, usar `crearServicioRankings({ invocar })`.

---

## 6. Reglas obligatorias para la interfaz de L2

1. **Fuente y fecha visibles en cada lista**: renderizar siempre `resumirFuenteFecha(respuesta)` (`nombreFuente`, `fechaTexto`, si viene de caché y `alcanceCifras`).
2. **Oficial vs. Comunidad y sin logotipos**: mostrar siempre `insigniaOrigenEmpresa(empresa.official)`. No descargar ni mostrar logotipos externos de empresas.
3. **No inventar componentes de una empresa**: usar `mensajeComponentesEmpresa(empresa.estadoComponentes, empresa.componentesDeclarados, empresa.componentesResueltos)`. Si `estadoComponentes === 'no_disponibles'`, mostrar solo los metadatos y `resumenConteosEmpresa(empresa.counts)` sin atribuirle elementos del catálogo.
4. **Enlace al detalle del catálogo**: habilitar abrir `DetalleElemento.svelte` (vía `servicioCatalogo().obtenerDetalle(item.catalogoId)`) únicamente cuando `item.catalogoId` no sea `null`. Respetar `insigniaSeguridad(item.skillspector)` (`DO_NOT_INSTALL` permanece bloqueado).
5. **Respaldo ante fallos**: si `aitmpl.com` falla sin caché, ofrecer botón para ir al explorador de GitHub ya existente (`alIrAGithub`).
6. **Tokens y accesibilidad**: usar solo tokens de `prototipo/src/app.css` (sin colores literales), textos en español y transiciones respetando movimiento reducido.
