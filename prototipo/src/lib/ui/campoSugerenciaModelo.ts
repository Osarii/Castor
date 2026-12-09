export const CLAVE_HISTORIAL_PEDIDOS = 'quimera:historial-pedidos';
export const MAX_HISTORIAL_PEDIDOS = 20;
export const MAX_LARGO_PEDIDO = 2000;
export const MIN_CARACTERES_SUGERENCIA = 4;

export interface EstadoVisibilidadFantasma {
  fantasma: string;
  enfocado: boolean;
  deshabilitado: boolean;
  soloLectura: boolean;
  componiendo: boolean;
  cursorAlFinal: boolean;
  descartado: string;
  texto: string;
}

type AlmacenTexto = Pick<Storage, 'getItem' | 'setItem' | 'removeItem'>;

/**
 * Calcula la porción restante del texto fantasma según el texto actual,
 * el texto ancla al recibir la sugerencia y la sugerencia propuesta.
 */
export function fantasmaRestante(
  texto: string,
  ancla: string,
  sugerencia: string | undefined,
): string {
  if (!sugerencia) return '';
  if (!texto.startsWith(ancla)) return '';
  const avance = texto.slice(ancla.length);
  if (!avance) return sugerencia;
  return sugerencia.startsWith(avance) ? sugerencia.slice(avance.length) : '';
}

/** Clave estable para recordar el descarte con Esc sobre un texto concreto. */
export function claveDescarte(texto: string, fantasma: string): string {
  return fantasma ? `${texto}\0${fantasma}` : '';
}

/** Devuelve el texto fantasma solo cuando cumple todas las condiciones de visibilidad. */
export function fantasmaVisible(estado: EstadoVisibilidadFantasma): string {
  if (
    !estado.fantasma ||
    !estado.enfocado ||
    estado.deshabilitado ||
    estado.soloLectura ||
    estado.componiendo ||
    !estado.cursorAlFinal
  ) {
    return '';
  }
  if (estado.descartado && estado.descartado === claveDescarte(estado.texto, estado.fantasma)) {
    return '';
  }
  return estado.fantasma;
}

/** Normaliza y recorta un pedido antes de guardarlo en el historial local. */
export function normalizarPedidoHistorial(texto: string): string {
  return texto.trim().slice(0, MAX_LARGO_PEDIDO);
}

/** Inserta un pedido al inicio del historial, sin duplicados y con tope de 20 elementos. */
export function agregarPedidoAHistorial(
  historial: readonly string[],
  pedido: string,
): string[] {
  const limpio = normalizarPedidoHistorial(pedido);
  if (!limpio) return normalizarListaHistorial(historial);
  const clave = limpio.toLocaleLowerCase();
  const previos = normalizarListaHistorial(historial).filter(
    (item) => item.toLocaleLowerCase() !== clave,
  );
  return [limpio, ...previos].slice(0, MAX_HISTORIAL_PEDIDOS);
}

/** Limpia una lista arbitraria de pedidos: recorta, quita vacíos/duplicados y respeta el límite. */
export function normalizarListaHistorial(lista: readonly unknown[]): string[] {
  const vistas = new Set<string>();
  const salida: string[] = [];
  for (const entrada of lista) {
    if (typeof entrada !== 'string') continue;
    const limpio = normalizarPedidoHistorial(entrada);
    if (!limpio) continue;
    const clave = limpio.toLocaleLowerCase();
    if (vistas.has(clave)) continue;
    vistas.add(clave);
    salida.push(limpio);
    if (salida.length >= MAX_HISTORIAL_PEDIDOS) break;
  }
  return salida;
}

/**
 * Busca el resto del primer pedido previo que comienza con lo escrito
 * (mínimo 4 caracteres, sin distinguir mayúsculas).
 */
export function buscarSugerenciaHistorial(
  texto: string,
  historial: readonly string[],
): string | undefined {
  if (texto.length < MIN_CARACTERES_SUGERENCIA || texto.trim().length < MIN_CARACTERES_SUGERENCIA) {
    return undefined;
  }
  const buscado = texto.toLocaleLowerCase();
  for (const entrada of historial) {
    if (entrada.length <= texto.length) continue;
    if (entrada.slice(0, texto.length).toLocaleLowerCase() === buscado) {
      return entrada.slice(texto.length);
    }
  }
  return undefined;
}

function obtenerAlmacen(almacen?: AlmacenTexto | null): AlmacenTexto | null {
  if (almacen !== undefined) return almacen;
  try {
    return typeof localStorage === 'undefined' ? null : localStorage;
  } catch {
    return null;
  }
}

export function leerHistorialPedidos(almacen?: AlmacenTexto | null): string[] {
  try {
    const storage = obtenerAlmacen(almacen);
    if (!storage) return [];
    const crudo = storage.getItem(CLAVE_HISTORIAL_PEDIDOS);
    if (!crudo) return [];
    const datos: unknown = JSON.parse(crudo);
    return Array.isArray(datos) ? normalizarListaHistorial(datos) : [];
  } catch {
    return [];
  }
}

export function registrarPedidoHistorial(
  pedido: string,
  almacen?: AlmacenTexto | null,
): string[] {
  const actual = leerHistorialPedidos(almacen);
  const siguiente = agregarPedidoAHistorial(actual, pedido);
  try {
    obtenerAlmacen(almacen)?.setItem(CLAVE_HISTORIAL_PEDIDOS, JSON.stringify(siguiente));
  } catch {
    // Ignorar errores de cuota o almacenamiento no disponible.
  }
  return siguiente;
}
