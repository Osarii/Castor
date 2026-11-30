import { siguienteTerminal, tituloTerminal, type SolicitudTerminal } from './modelo';
export type SesionUI = { clave: string; solicitud?: SolicitudTerminal; titulo: string; estado: string };
export const terminalesUI = $state({ solicitudes: [] as SesionUI[] });
export function solicitar(datos?: Omit<SolicitudTerminal, 'clave'>) {
  const clave = siguienteTerminal(terminalesUI.solicitudes.map(s => s.clave));
  const solicitud = datos ? { ...datos, clave } : undefined;
  terminalesUI.solicitudes.push({ clave, solicitud, titulo: tituloTerminal(solicitud), estado: solicitud ? 'Abriendo' : 'Sin iniciar' });
  return clave;
}
