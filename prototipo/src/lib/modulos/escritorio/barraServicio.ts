import { CLAVE_BARRA, leerBarraAbierta } from './barraModelo';

export function cargarBarra(): boolean {
  try { return leerBarraAbierta(localStorage.getItem(CLAVE_BARRA)); }
  catch { return true; }
}

export function guardarBarra(abierta: boolean): void {
  try { localStorage.setItem(CLAVE_BARRA, abierta ? 'abierta' : 'cerrada'); }
  catch { /* La elección sigue vigente durante esta sesión. */ }
}
