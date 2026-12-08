import type { Lectura, Proveedor } from '../cuotas/modelo';
import type { PresupuestoGasto } from './gasto';
export type ConfigCupos = { recordar: boolean; diario: number | null; escalera: Partial<Record<Proveedor, string[]>>; gasto?: PresupuestoGasto };
export type BloqueoCupo = { hasta: number | null; desde_ms: number };
export type EstadoCupos = {
  version: 1; config: ConfigCupos; dia: number; invocaciones: number; reservado_centavos: number;
  cuentas: Record<string, { proveedor: Proveedor; bloqueo: BloqueoCupo | null; pasos: Record<string, number> }>;
};
export type CuentaCupos = { clave: string; estado: EstadoCupos; lectura: Lectura | null };
export function configurarCupos(recordar: boolean, usarTope: boolean, tope: number | undefined, usarEscalera: boolean, modelos: Record<Proveedor, string>): ConfigCupos {
  if (usarTope && (!Number.isSafeInteger(tope) || !tope || tope < 1 || tope > 1_000_000)) throw new Error('El tope debe estar entre 1 y 1000000.');
  const escalera: ConfigCupos['escalera'] = {};
  if (usarEscalera) {
    for (const p of ['codex', 'claude', 'agy'] as const) {
      const lista = modelos[p].split(',').map(m => m.trim()).filter(Boolean);
      if (!lista.length) continue;
      if (lista.length < 2 || lista.length > 8 || new Set(lista).size !== lista.length || lista.some(m => m.length > 128 || m.startsWith('-') || !/^[\w./:-]+$/.test(m))) {
        throw new Error('Cada escalera necesita entre 2 y 8 modelos distintos, separados por comas.');
      }
      escalera[p] = lista;
    }
    if (!Object.keys(escalera).length) throw new Error('Indica los modelos de al menos un proveedor.');
  }
  return { recordar, diario: usarTope ? tope! : null, escalera };
}
export function estadoBloqueo(b: BloqueoCupo | null | undefined, ahora = Date.now()) {
  if (!b) return 'Sin bloqueo registrado. No garantiza que quede cuota.';
  if (b.hasta === null) return 'Sin cuota y sin fecha de reinicio. Se necesita confirmar disponibilidad.';
  if (b.hasta * 1000 <= ahora) return 'Llegó el reinicio informado. El próximo turno autorizado puede volver a intentarlo.';
  return `Sin cuota hasta ${new Date(b.hasta * 1000).toLocaleString('es-CR')}.`;
}
