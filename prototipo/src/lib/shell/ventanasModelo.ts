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
