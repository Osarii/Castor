import type { CuentaCuota, Proveedor } from '../cuotas/modelo';
import type { EstadoCupos } from './cupos';
import type { InformeSeguridad } from './seguridad';

export function hallazgosSeguridad(informe: InformeSeguridad) {
  const orden = { rompe: 0, revisar: 1, bien: 2 } as const;
  return [...informe.hallazgos].sort((a, b) => orden[a.nivel] - orden[b.nivel]);
}

export function cuentasPorProveedor(proveedor: Proveedor, cuentas: CuentaCuota[], estado: EstadoCupos) {
  return {
    cuentas: cuentas.filter(c => c.proveedor === proveedor).length,
    bloqueos: Object.values(estado.cuentas).filter(c => c.proveedor === proveedor && c.bloqueo !== null).length,
  };
}
