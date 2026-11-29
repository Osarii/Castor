export type Rectangulo = { x: number; y: number; ancho: number; alto: number };
export type Limites = { ancho: number; alto: number };
export function limitarVentana(rect: Rectangulo, area: Limites): Rectangulo {
  const ancho = Math.min(Math.max(320, rect.ancho), Math.max(0, area.ancho));
  const alto = Math.min(Math.max(240, rect.alto), Math.max(0, area.alto));
  return { ancho, alto, x: Math.max(0, Math.min(rect.x, area.ancho - ancho)), y: Math.max(0, Math.min(rect.y, area.alto - alto)) };
}
export function colocarVentana(area: Limites, indice: number, principal = false): Rectangulo {
  return limitarVentana({
    x: principal ? 0 : Math.max(0, area.ancho - 510 - indice * 26),
    y: principal ? 0 : 26 + indice * 32,
    ancho: principal ? area.ancho * .94 : 510,
    alto: principal ? area.alto * .93 : area.alto * .83,
  }, area);
}

const CLAVE = 'quimera:ventanas:v1';
export function leerVentana(id: string): Rectangulo | null {
  try {
    const valor = JSON.parse(localStorage.getItem(CLAVE) ?? '{}')[id];
    return valor && ['x', 'y', 'ancho', 'alto'].every((k) => Number.isFinite(valor[k])) && valor.ancho >= 320 && valor.alto >= 240 ? valor : null;
  } catch { return null; }
}
export function guardarVentana(id: string, rect: Rectangulo) {
  try {
    const datos = JSON.parse(localStorage.getItem(CLAVE) ?? '{}');
    localStorage.setItem(CLAVE, JSON.stringify({ ...datos, [id]: rect }));
  } catch { /* La posición sigue disponible durante esta sesión. */ }
}
export function olvidarVentanas() {
  try { localStorage.removeItem(CLAVE); } catch { /* La organización actual sigue funcionando. */ }
}

export const MAX_TRABAJO = 4;
// Si en dos columnas no caben a lo alto, se usan tres cuando el ancho alcanza.
function columnasMosaico(area: Limites, cantidad: number): number {
  const filas = Math.ceil(cantidad / 2);
  const faltaAlto = area.alto < filas * 240 + (filas - 1) * 12;
  return cantidad > 4 && faltaAlto && area.ancho >= 3 * 320 + 2 * 12 ? 3 : Math.min(cantidad, 2);
}
export function cabeMosaico(area: Limites, cantidad: number): boolean {
  const columnas = columnasMosaico(area, cantidad);
  const filas = Math.ceil(cantidad / columnas);
  return cantidad <= 1 || (area.ancho >= columnas * 320 + (columnas - 1) * 12 && area.alto >= filas * 240 + (filas - 1) * 12);
}
export function mosaico(area: Limites, cantidad: number, indice: number): Rectangulo {
  cantidad = Math.max(1, cantidad);
  const columnas = columnasMosaico(area, cantidad);
  const filas = Math.ceil(cantidad / columnas);
  // El marco oculta las demás ventanas cuando solo cabe la enfocada.
  if (!cabeMosaico(area, cantidad)) return { x:0, y:0, ancho:area.ancho, alto:area.alto };
  const fila = Math.floor(indice / columnas);
  const enFila = Math.min(columnas, cantidad - fila * columnas);
  const ancho = (area.ancho - (enFila - 1) * 12) / enFila;
  const alto = (area.alto - (filas - 1) * 12) / filas;
  return { x:(indice % columnas) * (ancho + 12), y:fila * (alto + 12), ancho, alto };
}
export function repartirVentana(rect: Rectangulo, area: Limites, cantidad: number, indice: number, organizacion: number, ajusteManual: number | null): Rectangulo {
  return ajusteManual === organizacion && rect.ancho > 0
    ? limitarVentana(rect, area)
    : mosaico(area, cantidad, indice);
}
const CLAVE_TRABAJO = 'quimera:trabajo:v1';
export type DestinoVentana = { id: string; proyecto: string | null; tarea: string | null; pestana: string; minimizada: boolean };
export function leerTrabajo(): DestinoVentana[] {
  try {
    const datos: unknown = JSON.parse(localStorage.getItem(CLAVE_TRABAJO) ?? '[]');
    if (!Array.isArray(datos)) return [];
    const ids = new Set<string>(), tareas = new Set<string>();
    return datos.filter((v): v is DestinoVentana => {
      if (!v || typeof v !== 'object' || typeof v.id !== 'string' ||
          !/^(principal|trabajo-[\w-]+)$/.test(v.id) || ids.has(v.id) ||
          !(v.proyecto === null || typeof v.proyecto === 'string') ||
          !(v.tarea === null || typeof v.tarea === 'string') || (v.tarea && !v.proyecto) ||
          !['chat','fases','diff','diseno','resumen','lienzo','codigo'].includes(v.pestana) || typeof v.minimizada !== 'boolean') return false;
      const clave = `${v.proyecto}:${v.tarea}`;
      if (v.tarea && tareas.has(clave)) return false;
      ids.add(v.id); if (v.tarea) tareas.add(clave);
      return true;
    }).slice(0, MAX_TRABAJO);
  } catch { return []; }
}
export function guardarTrabajo(ventanas: DestinoVentana[]) {
  try { localStorage.setItem(CLAVE_TRABAJO, JSON.stringify(ventanas)); } catch { /* Se conserva la sesión sin almacenamiento. */ }
}

export function olvidarVentana(id: string) {
  try {
    const datos = JSON.parse(localStorage.getItem(CLAVE) ?? '{}');
    delete datos[id]; localStorage.setItem(CLAVE, JSON.stringify(datos));
  } catch { /* Una posición antigua no impide cerrar la ventana. */ }
}
