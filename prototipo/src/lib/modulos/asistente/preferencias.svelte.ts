import { leerPreferencias } from './orbe';
const clave = 'quimera-panda-v1';
function cargar() {
  try { return leerPreferencias(localStorage.getItem(clave)); } catch { return leerPreferencias(null); }
}
export const panda = $state({ ...cargar(), guardado: true });
export function guardarPanda(cambio: Partial<ReturnType<typeof leerPreferencias>>) {
  Object.assign(panda, cambio);
  try { localStorage.setItem(clave, JSON.stringify({ reacciones: panda.reacciones, oculto: panda.oculto })); panda.guardado = true; }
  catch { panda.guardado = false; }
}
