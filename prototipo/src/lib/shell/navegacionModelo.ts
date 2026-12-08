import type { NombreIcono } from '$lib/iconos';

type Opcion = { id: string; titulo: string; icono?: NombreIcono; alias?: string; atajo?: { texto: string; teclas: string } };
type Grupo = Opcion & { icono: NombreIcono; pestanas: readonly Opcion[]; mas: readonly Opcion[] };

export const destinosHoy = [
  { id: 'hoy', titulo: 'Te necesita', alias: 'Portada Hoy Tablero Te necesitan' },
  { id: 'en-curso', titulo: 'En curso' },
  { id: 'terminadas-hoy', titulo: 'Terminadas hoy' },
  { id: 'actividad', titulo: 'Actividad' },
] as const satisfies readonly Opcion[];

export const pestanasAjustes = [
  { id: 'ajustes', nombre: 'General', icono: 'ajustes' },
  { id: 'ajustes-agentes', nombre: 'Agentes', icono: 'agente' },
  { id: 'llaves', nombre: 'Cuentas', icono: 'candado' },
  { id: 'cuotas', nombre: 'Cuotas y modelos', icono: 'modelo' },
  { id: 'presupuesto', nombre: 'Presupuesto', icono: 'mosaico' },
  { id: 'trabajos', nombre: 'Teléfono', icono: 'celular' },
  { id: 'apariencia', nombre: 'Apariencia', icono: 'sol' },
] as const;

export const gruposNavegacion = [
  { id: 'hoy', titulo: 'Hoy', icono: 'sol', pestanas: [], mas: [{ id: 'concentracion', titulo: 'Concentración', icono: 'reloj' }] },
  { id: 'proyectos', titulo: 'Proyectos', icono: 'maletin', pestanas: [
    { id: 'lista-proyectos', titulo: 'Todos los proyectos', alias: 'Lista Proyectos y tareas' }, { id: 'lienzo', titulo: 'Lienzo' },
    { id: 'fases-proyecto', titulo: 'Fases', alias: 'Fases por proyecto Tablero de fases' },
    { id: 'integracion', titulo: 'Integración de fases', icono: 'nodo' },
  ], mas: [] },
  { id: 'bot-quimera', titulo: 'Conversar', icono: 'chat', atajo: { texto: '⌘⌥P', teclas: 'Meta+Alt+P' }, pestanas: [], mas: [
    { id: 'coordinar', titulo: 'Coordinar', icono: 'nodo' },
  ] },
  { id: 'conocimiento', titulo: 'Conocimiento', icono: 'libro', pestanas: [
    { id: 'cerebro', titulo: 'Memorias', icono: 'notas', alias: 'Cerebro notas memoria' },
    { id: 'preguntas', titulo: 'Preguntas', icono: 'alerta' },
    { id: 'biblioteca', titulo: 'Casos', icono: 'libro', alias: 'Biblioteca Casos verificados' },
  ], mas: [] },
  { id: 'reuniones', titulo: 'Reuniones', icono: 'video', pestanas: [
    { id: 'reuniones', titulo: 'Transcripciones', icono: 'mic' },
    { id: 'reportes', titulo: 'Reportes', icono: 'notas' },
  ], mas: [] },
  { id: 'herramientas', titulo: 'Herramientas', icono: 'codigo', pestanas: [
    { id: 'terminal', titulo: 'Terminal', icono: 'portatil', alias: 'Terminales' },
    { id: 'navegador', titulo: 'Navegador', icono: 'globo' },
    { id: 'notas', titulo: 'Notas', icono: 'notas', alias: 'Notas rápidas' },
    { id: 'complementos', titulo: 'Complementos', icono: 'herramienta', alias: 'Integraciones' },
    { id: 'inspector', titulo: 'Inspector web', icono: 'buscar' },
    { id: 'apps', titulo: 'Apps', icono: 'ventanas' },
  ], mas: [] },
  { id: 'automatizar', titulo: 'Automatizar', icono: 'reloj', pestanas: [
    { id: 'automatizaciones', titulo: 'Automatizaciones', icono: 'reloj' },
    { id: 'skills', titulo: 'Skills', icono: 'herramienta' },
    { id: 'agentes', titulo: 'Agentes', icono: 'agente' },
    { id: 'trabajos', titulo: 'Trabajos y teléfono', icono: 'celular' },
  ], mas: [] },
  { id: 'cuenta', titulo: 'Cuenta y uso', icono: 'ajustes', pestanas: [
    ...pestanasAjustes.filter(p => p.id !== 'trabajos').map(p => ({
      id: p.id, titulo: p.id === 'ajustes' ? 'Ajustes' : p.nombre, icono: p.icono,
      alias: p.id === 'llaves' ? 'Cuentas de IA Llaves API' : undefined,
    })),
    { id: 'consumo', titulo: 'Consumo' },
    { id: 'cupos', titulo: 'Cupos y modelos', icono: 'modelo' },
  ], mas: [] },
] as const satisfies readonly Grupo[];

export type GrupoNavegacion = typeof gruposNavegacion[number]['id'];
export type VistaNavegacion = typeof gruposNavegacion[number]['pestanas' | 'mas'][number]['id'] | typeof destinosHoy[number]['id'] | 'bot-quimera';
const destinosAnteriores = {
  tablero: 'hoy', panel: 'hoy', entradas: 'reuniones', transcripciones: 'reuniones',
  escucha: 'reportes', quimera: 'biblioteca', proyectos: 'lista-proyectos',
  'casos-verificados': 'biblioteca', directorio: 'cerebro', seguridad: 'cerebro', impacto: 'cerebro',
} as const satisfies Record<string, VistaNavegacion>;
export type DestinoNavegacion = VistaNavegacion | keyof typeof destinosAnteriores;
export type PestanasGuardadas = Partial<Record<GrupoNavegacion, VistaNavegacion>>;

export function vistaDestino(destino: DestinoNavegacion): VistaNavegacion {
  return Object.hasOwn(destinosAnteriores, destino)
    ? destinosAnteriores[destino as keyof typeof destinosAnteriores] : destino as VistaNavegacion;
}

export function esVistaAsistente(destino: DestinoNavegacion) {
  return destino === 'bot-quimera' || destino === 'coordinar';
}

export function pestanaDeAjustes(id: string) {
  return pestanasAjustes.find(p => p.id === (id === 'cupos' ? 'cuotas' : id))?.id;
}

export function seccionDeHoy(destino: DestinoNavegacion) {
  const vista = vistaDestino(destino);
  return vista === 'en-curso' || vista === 'terminadas-hoy' ? vista : undefined;
}

export function opcionesGuardables(grupo: typeof gruposNavegacion[number]): readonly (Opcion & { id: VistaNavegacion })[] {
  return grupo.id === 'hoy' ? [...destinosHoy, ...grupo.mas] : [...grupo.pestanas, ...grupo.mas];
}

export function grupoDe(destino: DestinoNavegacion) {
  const vista = vistaDestino(destino);
  return gruposNavegacion.find(grupo => grupo.id === vista ||
    opcionesGuardables(grupo).some(opcion => opcion.id === vista))!;
}

export function seccionFijada(id: string) {
  const vista = vistaDestino(id as DestinoNavegacion);
  for (const grupo of gruposNavegacion) {
    const opcion = opcionesGuardables(grupo).find(opcion => opcion.id === vista);
    if (opcion) return { ...opcion, icono: opcion.icono ?? grupo.icono };
  }
}

export function pestanaRecordada(id: GrupoNavegacion, guardadas: PestanasGuardadas): VistaNavegacion {
  const grupo = gruposNavegacion.find(g => g.id === id)!;
  return (opcionesGuardables(grupo).find(opcion => opcion.id === guardadas[id])?.id ?? grupo.pestanas[0]?.id ?? grupo.id) as VistaNavegacion;
}

const idsEspacio = ['conocimiento', 'reuniones', 'herramientas', 'automatizar'] as const;
export type GrupoEspacio = typeof idsEspacio[number];
const esGrupoEspacio = (id: unknown): id is GrupoEspacio => idsEspacio.some(grupo => grupo === id);
export const gruposEspacio = gruposNavegacion.filter(
  (grupo): grupo is Extract<typeof grupo, { id: GrupoEspacio }> => esGrupoEspacio(grupo.id),
);

export function ubicacionEspacio(destino: DestinoNavegacion) {
  const grupo = grupoDe(destino);
  if (!esGrupoEspacio(grupo.id)) return;
  const hijo = [...grupo.pestanas, ...grupo.mas].find(opcion => opcion.id === vistaDestino(destino));
  if (hijo) return { grupo: grupo.id, hijo };
}

export function acordeonesIniciales(guardados: GrupoEspacio[] | undefined, destino: DestinoNavegacion) {
  if (guardados) return guardados;
  const ubicacion = ubicacionEspacio(destino);
  return ubicacion ? [ubicacion.grupo] : [];
}

export function cambiarAcordeon(abiertos: GrupoEspacio[], grupo: GrupoEspacio, abrir: boolean) {
  if (abiertos.includes(grupo) === abrir) return abiertos;
  return abrir ? [...abiertos, grupo] : abiertos.filter(id => id !== grupo);
}

export function abrirAcordeonDeVista(abiertos: GrupoEspacio[] | undefined, destino: DestinoNavegacion, anterior: DestinoNavegacion = 'hoy') {
  const ubicacion = ubicacionEspacio(destino);
  return ubicacion ? cambiarAcordeon(acordeonesIniciales(abiertos, anterior), ubicacion.grupo, true) : abiertos;
}

export const MAX_FIJADOS = 5;
const vistasReanudables = [...destinosHoy.map(opcion => opcion.id), 'fases-proyecto', 'concentracion'] as const;
type VistaReanudable = typeof vistasReanudables[number];
export function esVistaReanudable(id: unknown): id is VistaReanudable {
  return vistasReanudables.some(vista => vista === id);
}
export type PreferenciasNavegacion = { ultimaVista?: VistaReanudable; pestanas: PestanasGuardadas; fijados: string[]; acordeones?: GrupoEspacio[] };
export const CLAVE_NAVEGACION = 'quimera:navegacion';
export const numeroCR = new Intl.NumberFormat('es-CR');

export function leerPreferencias(almacen?: Pick<Storage, 'getItem'>): PreferenciasNavegacion {
  const pestanas: PestanasGuardadas = {};
  let fijados: string[] = [];
  let acordeones: GrupoEspacio[] | undefined;
  let ultimaVista: VistaReanudable | undefined;
  try {
    const datos = JSON.parse(almacen?.getItem(CLAVE_NAVEGACION) ?? '{}');
    const guardada = datos?.ultimaVista ?? datos?.pestanas?.hoy;
    if (esVistaReanudable(guardada)) ultimaVista = guardada;
    for (const grupo of gruposNavegacion) {
      const id = datos?.pestanas?.[grupo.id];
      const vista = typeof id === 'string' ? vistaDestino(id as DestinoNavegacion) : undefined;
      const opcion = opcionesGuardables(grupo).find(pestana => pestana.id === vista);
      if (opcion) pestanas[grupo.id] = opcion.id;
      else if (grupo.id === 'proyectos' && id === undefined && datos?.pestanas?.hoy === 'fases-proyecto') {
        pestanas.proyectos = 'fases-proyecto';
      }
    }
    const anterior = datos?.pestanas?.conocimiento;
    if (anterior === 'integracion') pestanas.proyectos ??= anterior;
    if (anterior === 'cupos' || anterior === 'presupuesto') pestanas.cuenta ??= anterior;
    if (Array.isArray(datos?.fijados)) {
      fijados = [...new Set<string>(datos.fijados.filter((id: unknown) => typeof id === 'string' && id.trim()))].slice(0, MAX_FIJADOS);
    }
    if (Array.isArray(datos?.acordeones)) {
      acordeones = [...new Set<GrupoEspacio>(datos.acordeones.filter(esGrupoEspacio))];
    }
  } catch { /* La navegación sigue disponible sin almacenamiento. */ }
  return { pestanas, fijados, ...(acordeones && { acordeones }), ...(ultimaVista && { ultimaVista }) };
}

export function alternarFijado(fijados: string[], id: string) {
  if (fijados.includes(id)) return fijados.filter(fijado => fijado !== id);
  return fijados.length < MAX_FIJADOS && id.trim() ? [...fijados, id] : fijados;
}

export function inicialesCuenta(nombre: string) {
  return nombre.trim().split(/\s+/u).slice(0, 2).map(palabra => [...palabra][0] ?? '').join('').toLocaleUpperCase('es-CR');
}
