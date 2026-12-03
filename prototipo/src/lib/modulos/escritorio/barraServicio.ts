import { CLAVE_BARRA, leerBarraAbierta } from './barraModelo';

export function cargarBarra(clave = CLAVE_BARRA): boolean {
  try { return leerBarraAbierta(localStorage.getItem(clave)); }
  catch { return leerBarraAbierta(null); }
}

export function guardarBarra(abierta: boolean, clave = CLAVE_BARRA): void {
  try { localStorage.setItem(clave, abierta ? 'abierta' : 'cerrada'); }
  catch { /* La elección sigue vigente durante esta sesión. */ }
}
