// Modelo puro de cuentas por fase: sin Tauri ni secretos, solo identificadores.
import { idCuentaCodexValido, type CuentaCodex } from '$lib/servicios/cuentasCodex';

export type ProveedorFase = 'codex' | 'claude' | 'agy';
export type CuentasPorProveedor = Record<ProveedorFase, CuentaCodex[]>;

export const NOMBRE_PROVEEDOR: Record<ProveedorFase, string> = { codex: 'Codex', claude: 'Claude Code', agy: 'Gravity' };

export function proveedorDeAgente(agente: string): ProveedorFase | null {
  if (agente === 'codex' || agente === 'claude') return agente;
  return agente === 'agy' || agente === 'antigravity' ? 'agy' : null;
}

/** Solo las cuentas del proveedor pedido, con sesión iniciada primero y sin ids inválidos. */
export function cuentasElegibles(proveedor: ProveedorFase, todas: Partial<CuentasPorProveedor>): CuentaCodex[] {
  const lista = (todas[proveedor] ?? []).filter((c) => idCuentaCodexValido(c.id));
  return [...lista.filter((c) => c.sesion_iniciada), ...lista.filter((c) => !c.sesion_iniciada)];
}

/** Mapa fase→cuenta para enviar al backend: descarta vacías, inválidas y fases ajenas al plan. */
export function cuentasFasesParaEnvio(seleccion: Record<string, string>, idsFases: string[]): Record<string, string> {
  const salida: Record<string, string> = {};
  for (const id of idsFases) {
    const cuenta = seleccion[id];
    if (cuenta && idCuentaCodexValido(cuenta)) salida[id] = cuenta;
  }
  return salida;
}

/** Cuentas con sesión iniciada para el reparto; solo se envía un proveedor con 2 o más. */
export function cuentasParaReparto(todas: Partial<CuentasPorProveedor>): Partial<Record<ProveedorFase, string[]>> {
  const salida: Partial<Record<ProveedorFase, string[]>> = {};
  for (const p of ['codex', 'claude', 'agy'] as ProveedorFase[]) {
    const ids = (todas[p] ?? []).filter((c) => c.sesion_iniciada && idCuentaCodexValido(c.id)).map((c) => c.id);
    if (ids.length >= 2) salida[p] = ids;
  }
  return salida;
}
