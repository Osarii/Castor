import type { EstadoCarpeta } from '$lib/layout/nuevaTareaModelo';
import type { TipoProyecto } from '$lib/servicios/vistaFases';

export type TipoApp = 'auto' | 'web' | 'escritorio' | 'movil' | 'terminal' | 'api';

export interface OpcionTipoApp {
  id: TipoApp;
  etiqueta: string;
  textoPedido: string;
}

export const OPCIONES_TIPO_APP: readonly OpcionTipoApp[] = [
  { id: 'auto', etiqueta: 'Que Quimera decida', textoPedido: '' },
  { id: 'web', etiqueta: 'Web', textoPedido: 'web' },
  { id: 'escritorio', etiqueta: 'Escritorio', textoPedido: 'escritorio' },
  { id: 'movil', etiqueta: 'Móvil', textoPedido: 'móvil' },
  { id: 'terminal', etiqueta: 'Terminal', textoPedido: 'terminal' },
  { id: 'api', etiqueta: 'API o servicio', textoPedido: 'API o servicio' },
];

const MARCA_APP = 'Construir la app «';
const MARCA_APP_ESCRITORIO = 'Construir la app de escritorio «';

export function esTipoAppValido(valor: unknown): valor is TipoApp {
  return typeof valor === 'string' && OPCIONES_TIPO_APP.some((o) => o.id === valor);
}

export function pedidoApp(nombre: string, descripcion: string, tipo: TipoApp = 'auto'): string {
  const titulo = nombre.trim();
  const detalle = descripcion.trim();
  const opcion = OPCIONES_TIPO_APP.find((o) => o.id === tipo);
  const encabezado = `${MARCA_APP}${titulo}».`;
  const cabecera = opcion?.textoPedido
    ? `${encabezado}\nTipo de app: ${opcion.textoPedido}`
    : encabezado;
  return detalle ? `${cabecera}\n\n${detalle}` : cabecera;
}

export function esPedidoApp(criterio: string): boolean {
  return criterio.startsWith(MARCA_APP) || criterio.startsWith(MARCA_APP_ESCRITORIO);
}

export function tipoAppATipoProyecto(tipo: TipoApp): TipoProyecto | undefined {
  switch (tipo) {
    case 'web':
      return 'sitio_web';
    case 'escritorio':
      return 'app_escritorio';
    case 'movil':
      return 'app_movil';
    case 'api':
      return 'api';
    case 'terminal':
      return 'otro';
    case 'auto':
      return undefined;
  }
}

export function plantillaATipoApp(plantilla: string): TipoApp {
  switch (plantilla) {
    case 'web-estatica':
    case 'web-servidor':
      return 'web';
    case 'escritorio':
      return 'escritorio';
    case 'android':
      return 'movil';
    case 'consola':
      return 'terminal';
    default:
      return 'auto';
  }
}

export function normalizarNombreCarpeta(nombre: string): string {
  const limpio = nombre
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 64)
    .replace(/-+$/, '');
  return limpio || 'mi-app';
}

function unirRuta(base: string, ...partes: string[]): string {
  const usaInvertida = base.includes('\\') && !base.includes('/');
  const sep = usaInvertida ? '\\' : '/';
  const raiz = base.replace(/[\\/]+$/, '');
  const segmentos = partes.map((p) => p.replace(/^[\\/]+|[\\/]+$/g, '')).filter(Boolean);
  return [raiz, ...segmentos].filter(Boolean).join(sep);
}

export function rutaBaseApps(home: string): string {
  return unirRuta(home, 'Quimera', 'Apps');
}

export function rutaCarpetaApp(home: string, nombre: string, sufijo = 1): string {
  const slug = normalizarNombreCarpeta(nombre);
  const carpeta = sufijo > 1 ? `${slug}-${sufijo}` : slug;
  return unirRuta(rutaBaseApps(home), carpeta);
}

export function rutaVisibleApp(rutaActual: string, home: string, nombre: string, personalizada: boolean): string {
  const limpia = rutaActual.trim();
  const baseHome = home.trim().replace(/[\\/]+$/, '');
  if (!personalizada && !limpia) {
    return `~/Quimera/Apps/${normalizarNombreCarpeta(nombre)}`;
  }
  if (limpia && baseHome && (limpia === baseHome || limpia.startsWith(`${baseHome}/`) || limpia.startsWith(`${baseHome}\\`))) {
    return `~${limpia.slice(baseHome.length)}`;
  }
  return limpia || `~/Quimera/Apps/${normalizarNombreCarpeta(nombre)}`;
}

export async function resolverCarpetaLibre(
  home: string,
  nombre: string,
  consultarEstado: (ruta: string) => Promise<EstadoCarpeta>,
  maxIntentos = 50,
): Promise<string> {
  for (let sufijo = 1; sufijo <= maxIntentos; sufijo += 1) {
    const candidata = rutaCarpetaApp(home, nombre, sufijo);
    const estado = await consultarEstado(candidata);
    if (estado === 'no_existe' || estado === 'vacia') {
      return candidata;
    }
  }
  return rutaCarpetaApp(home, nombre, maxIntentos + 1);
}
