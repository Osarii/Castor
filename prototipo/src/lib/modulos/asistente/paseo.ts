export type Punto = { x: number; y: number };
export type Rect = { x: number; y: number; width: number; height: number };
export type Postura = 'sentado' | 'dormido' | 'saludando' | 'caminando' | 'senalando';
export const TAM = 80;
export const posturas: Postura[] = ['sentado', 'dormido', 'sentado', 'saludando'];
export function choca(a: Rect, b: Rect) {
  return a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
}
export function libre(p: Punto, limites: Rect, obstaculos: Rect[]) {
  return p.x >= limites.x && p.y >= limites.y && p.x + TAM <= limites.x + limites.width && p.y + TAM <= limites.y + limites.height &&
    !obstaculos.some(o => choca({ ...p, width: TAM, height: TAM }, o));
}
export function recorrido(a: Punto, b: Punto, limites: Rect, obstaculos: Rect[]): Punto[] | null {
  if (!libre(a, limites, obstaculos) || !libre(b, limites, obstaculos)) return null;
  const rutas = [[b], [{ x: b.x, y: a.y }, b], [{ x: a.x, y: b.y }, b],
    ...[limites.y, limites.y + limites.height - TAM, ...obstaculos.flatMap(o => [o.y - TAM - 1, o.y + o.height + 1])]
      .map(y => [{ x: a.x, y }, { x: b.x, y }, b]),
    ...[limites.x, limites.x + limites.width - TAM, ...obstaculos.flatMap(o => [o.x - TAM - 1, o.x + o.width + 1])]
      .map(x => [{ x, y: a.y }, { x, y: b.y }, b])];
  // shortcut: rutas de hasta tres tramos, ampliar solo si hay destinos inaccesibles en uso real.
  return rutas.find(ruta => {
    if (!ruta.every(p => libre(p, limites, obstaculos))) return false;
    let anterior = a;
    return ruta.every(p => {
      const barrido = { x: Math.min(anterior.x, p.x), y: Math.min(anterior.y, p.y), width: Math.abs(anterior.x - p.x) + TAM, height: Math.abs(anterior.y - p.y) + TAM };
      anterior = p;
      return !obstaculos.some(o => choca(barrido, o));
    });
  }) ?? null;
}
/** Solo posiciones del suelo; los extremos de obstáculos evitan búsquedas por píxel. */
export function suelo(x: number, limites: Rect, obstaculos: Rect[]): Punto | null {
  const min = limites.x, max = limites.x + limites.width - TAM;
  const candidatos = [Math.max(min, Math.min(max, x)), min, max, ...obstaculos.flatMap(o => [o.x - TAM - 4, o.x + o.width + 4])];
  return candidatos.map(x => ({ x, y: limites.y + limites.height - TAM })).filter(p => libre(p, limites, obstaculos)).sort((a, b) => Math.abs(a.x - x) - Math.abs(b.x - x))[0] ?? null;
}
export function puedeMover(c: { visible: boolean; foco: boolean; oculto: boolean; reducido: boolean; escribiendo: boolean; modal: boolean; abierto: boolean; arrastrando: boolean; pasear: boolean }) {
  return c.visible && c.foco && !c.oculto && !c.reducido && !c.escribiendo && !c.modal && !c.abierto && !c.arrastrando && c.pasear;
}
export function globo(p: Punto, ancho: number, alto: number, limites: Rect): Punto {
  return { x: Math.max(limites.x, Math.min(p.x + TAM / 2 - ancho / 2, limites.x + limites.width - ancho)),
    y: Math.max(limites.y, Math.min(p.y - alto - 10, limites.y + limites.height - alto)) };
}
export function siguientePostura(paso: number): Postura { return posturas[paso % posturas.length]; }
export function junto(r: Rect, origen: Punto, limites: Rect, obstaculos: Rect[]): Punto | undefined {
  return [{ x: r.x + r.width + 8, y: r.y + r.height - TAM }, { x: r.x - TAM - 8, y: r.y + r.height - TAM }, { x: r.x, y: r.y - TAM - 8 }]
    .map(p => ({ x: Math.max(limites.x, Math.min(limites.x + limites.width - TAM, p.x)), y: Math.max(limites.y, Math.min(limites.y + limites.height - TAM, p.y)) }))
    .find(p => libre(p, limites, obstaculos) && recorrido(origen, p, limites, obstaculos));
}
export function leerPreferencias(texto: string | null) {
  let v: Record<string, unknown> = {};
  try { const dato = JSON.parse(texto ?? '{}'); if (dato && typeof dato === 'object') v = dato; } catch {}
  return { pasear: v.pasear !== false, reacciones: v.reacciones !== false, oculto: v.oculto === true,
    x: typeof v.x === 'number' && Number.isFinite(v.x) ? Math.max(0, v.x) : 280 };
}
/** La cancelación se comprueba también después del último await. */
export async function caminarAplicar<T>(acciones: readonly T[], caminar: (a: T) => Promise<boolean>, vigente: () => boolean, aplicar: (a: T) => void) {
  for (const a of acciones) {
    if (!vigente() || !await caminar(a) || !vigente()) return false;
    aplicar(a);
  }
  return true;
}
export type Hecho = { id: string; proyecto: string; titulo: string; estado: string };
export function reaccionAnterior(anteriores: Map<string, string>, hechos: Hecho[]): Hecho | undefined {
  let nuevo: Hecho | undefined;
  for (const h of hechos) {
    if (anteriores.get(h.id) !== h.estado && ['necesita', 'verificada', 'fallida', 'completada'].includes(h.estado)) nuevo ??= h;
    anteriores.set(h.id, h.estado);
  }
  const ids = new Set(hechos.map(h => h.id));
  for (const id of anteriores.keys()) if (!ids.has(id)) anteriores.delete(id);
  return nuevo;
}
