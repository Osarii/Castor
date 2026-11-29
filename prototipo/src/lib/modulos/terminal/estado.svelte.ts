import { MAX_TERMINALES, type SolicitudTerminal } from './modelo';
export const terminalesUI = $state({ solicitudes: [] as SolicitudTerminal[] });
export function solicitar(datos: Omit<SolicitudTerminal, 'clave'>) {
  if (terminalesUI.solicitudes.length >= MAX_TERMINALES) throw new Error('Máximo de cuatro terminales. Cierra una para abrir otra.');
  terminalesUI.solicitudes.push({ ...datos, clave: crypto.randomUUID() });
}
