import type { Element, Rect } from './service';
import { changedStyles } from './visualStyles';

const NOMBRES: Record<string, string> = {
  a: 'Enlace', button: 'Botón', img: 'Imagen', picture: 'Imagen', svg: 'Dibujo', path: 'Dibujo', canvas: 'Lienzo', video: 'Video', p: 'Texto', span: 'Texto',
  strong: 'Texto', em: 'Texto', small: 'Texto', label: 'Etiqueta', li: 'Elemento de lista', ul: 'Lista', ol: 'Lista', nav: 'Menú', header: 'Encabezado',
  footer: 'Pie de página', main: 'Contenido', section: 'Sección', article: 'Tarjeta', aside: 'Panel', form: 'Formulario', table: 'Tabla', td: 'Celda', th: 'Celda', body: 'Página',
};
/** Nombre que entiende cualquiera; el selector queda para Detalles. */
export function nombreElemento(e: Pick<Element, 'tag'>): string {
  return NOMBRES[e.tag] ?? (/^h[1-6]$/.test(e.tag) ? 'Título' : 'Bloque');
}

export function textoPropio(e: Element | null): string | null {
  const propio = (e?.details as { own_text?: unknown } | undefined)?.own_text;
  return typeof propio === 'string' && propio ? propio : null;
}

export interface Muestra {
  estilos: Record<string, { regla: string | null; iguales: number; calculado: string }>;
  texto: string | null;
  invalido?: string;
  rect?: Rect;
}
export interface Edicion { selector: string; texto?: string; estilos: Record<string, string> }

export function armarEdicion(e: Element, texto: string, estilos: Record<string, string>): Edicion | null {
  const cambios = Object.fromEntries(changedStyles(e.computed, estilos).map(([n, v]) => [n, v.trim()]));
  const actual = textoPropio(e), nuevo = texto.trim();
  const cambiaTexto = actual !== null && nuevo !== '' && nuevo !== actual;
  if (!cambiaTexto && !Object.keys(cambios).length) return null;
  return { selector: e.selector, estilos: cambios, ...(cambiaTexto ? { texto: nuevo } : {}) };
}

/** Lo que se escribe en el código: cada estilo con la regla donde vive. */
export function paraGuardar(edicion: Edicion, muestra: Muestra) {
  return {
    ...(edicion.texto === undefined ? {} : { texto: edicion.texto }),
    estilos: Object.fromEntries(Object.entries(edicion.estilos).map(([n, valor]) => [n, { valor, regla: muestra.estilos[n]?.regla ?? null }])),
  };
}

/** Un estilo compartido cambia todos sus iguales: se avisa antes de guardar. */
export function avisoIguales(muestra: Muestra | null): string {
  const otros = Math.max(0, ...Object.values(muestra?.estilos ?? {}).map(e => e.iguales)) - 1;
  return otros < 1 ? '' : otros === 1 ? 'También cambia otro igual en esta página.' : `También cambian otros ${otros} iguales en esta página.`;
}

export function quedoAplicada(e: Element, edicion: Edicion, muestra: Muestra): boolean {
  if (edicion.texto !== undefined && textoPropio(e) !== edicion.texto) return false;
  return Object.keys(edicion.estilos).every(n => e.computed[n] === undefined || e.computed[n] === muestra.estilos[n]?.calculado);
}

export function pedidoAlAgente(edicion: Edicion): string {
  return [
    edicion.texto === undefined ? '' : `Cambiá el texto a «${edicion.texto}».`,
    ...Object.entries(edicion.estilos).map(([n, v]) => `Poné ${n} en ${v}.`),
  ].filter(Boolean).join('\n');
}

export function errorAgente(error: unknown): string {
  const texto = String(error).replace(/^Error:\s*/, '');
  return /RUN_ALREADY_ACTIVE|PROJECT_LOCKED/.test(texto) ? 'Quimera está trabajando en una fase de este proyecto. Pedilo cuando termine, o cambiá textos y estilos directo.' : texto;
}
