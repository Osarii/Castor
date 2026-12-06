import { siguienteTerminal, tituloTerminal, type IdTerminal, type SolicitudTerminal, type TerminalAbierta } from './modelo';
export type SesionUI = { clave: IdTerminal; solicitud?: SolicitudTerminal; titulo: string; estado: string; abierta?: TerminalAbierta };
export const terminalesUI = $state({ solicitudes: [] as SesionUI[], activa: undefined as IdTerminal | undefined });
export function solicitar(datos?: Omit<SolicitudTerminal, 'clave'>) {
  const clave = siguienteTerminal(terminalesUI.solicitudes.map(s => s.clave));
  const solicitud = datos ? { ...datos, clave } : undefined;
  terminalesUI.solicitudes.push({ clave, solicitud, titulo: tituloTerminal(solicitud), estado: solicitud ? 'Abriendo' : 'Sin iniciar' });
  return clave;
}
