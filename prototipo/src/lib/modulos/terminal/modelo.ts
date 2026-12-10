export type ProveedorTerminal = 'codex' | 'claude' | 'agy' | 'personalizado';
export type SolicitudTerminal = { clave: string; repo?: string; proyectoId?: string; proveedor?: ProveedorTerminal; cuenta?: string; nombreCuenta?: string; comando?: string; iniciarSesion?: boolean };
export type TerminalAbierta = { id: string; titulo: string; carpeta: string; cli: string | null };

/** Los eventos sintéticos del asistente/puente nunca autorizan entrada ni apertura. */
export function gestoHumano(evento: Pick<Event, 'isTrusted'>): boolean { return evento.isTrusted === true; }
export function entradaPermitida(enGesto: boolean, texto: string, composicion: string): boolean {
  return enGesto || (!!composicion && texto === composicion && !texto.includes('\x1b'));
}
export const MAX_TERMINALES = 4;

export type IdTerminal = 'terminal' | `terminal-${string}`;
export function esTerminal(id: string): id is IdTerminal {
  return id === 'terminal' || id.startsWith('terminal-');
}
export function siguienteTerminal(ids: readonly string[]): IdTerminal {
  if (ids.filter(esTerminal).length >= MAX_TERMINALES) throw new Error('Máximo de cuatro terminales. Cierra una para abrir otra.');
  return ids.includes('terminal') ? `terminal-${crypto.randomUUID()}` : 'terminal';
}
export function tituloTerminal(s?: SolicitudTerminal): string {
  if (!s) return 'Nueva terminal';
  if (s.proveedor === 'personalizado') return 'Agente personalizado';
  return s.proveedor ? `${{ codex: 'Codex', claude: 'Claude', agy: 'Gravity' }[s.proveedor]} · ${s.nombreCuenta ?? s.cuenta ?? 'Perfil'}` : 'Terminal del proyecto';
}
