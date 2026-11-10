import { adaptadorReal } from './adapter.js';
// Una sola selección; los ejemplos nunca entran en una compilación de producción normal.
export async function obtenerAdaptador() {
  return import.meta.env.DEV && new URLSearchParams(location.search).has('ejemplo')
    ? (await import('./example.js')).adaptadorEjemplo : adaptadorReal;
}
