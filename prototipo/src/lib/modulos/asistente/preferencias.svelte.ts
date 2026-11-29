import { leerPreferencias } from './paseo';
const clave = 'quimera-panda-v1';
function cargar() {
  try { return leerPreferencias(localStorage.getItem(clave)); } catch { return leerPreferencias(null); }
}
export const panda = $state({ ...cargar(), guardado: true, sinEspacio: false, disponible: false, abierto: false });
export function guardarPanda(cambio: Partial<ReturnType<typeof leerPreferencias>>) {
  Object.assign(panda, cambio);
  try { localStorage.setItem(clave, JSON.stringify({ pasear: panda.pasear, reacciones: panda.reacciones, oculto: panda.oculto, x: panda.x })); panda.guardado = true; }
  catch { panda.guardado = false; }
}
