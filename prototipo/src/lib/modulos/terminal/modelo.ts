export type ProveedorTerminal = 'codex' | 'claude' | 'agy';
export type SolicitudTerminal = { clave: string; repo?: string; proveedor?: ProveedorTerminal; cuenta?: string; nombreCuenta?: string };
export type TerminalAbierta = { id: string; titulo: string; carpeta: string; cli: string | null };

/** Los eventos sintéticos del asistente/puente nunca autorizan entrada ni apertura. */
export function gestoHumano(evento: Pick<Event, 'isTrusted'>): boolean { return evento.isTrusted === true; }
export function entradaPermitida(enGesto: boolean, texto: string, composicion: string): boolean {
  return enGesto || (!!composicion && texto === composicion && !texto.includes('\x1b'));
}
export const MAX_TERMINALES = 4;
