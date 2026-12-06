import { ventanas, type CuentaCuota, type Lectura } from './modelo';

export const periodosCuota = ['Sesión', 'Semana'] as const;
export type PeriodoCuota = typeof periodosCuota[number];

export function resumirCuotas(cuentas: CuentaCuota[], lecturas: Record<string, Lectura>, periodo: PeriodoCuota, ahora = Date.now()) {
  const filas = cuentas.map(cuenta => {
    const id = `${cuenta.proveedor}:${cuenta.id}`;
    const lectura = lecturas[id];
    const ventana = ventanas(lectura, ahora).find(v => v.nombre === periodo)!;
    return { id, cuenta, lectura, ventana };
  });
  return {
    filas,
    proveedores: new Set(cuentas.map(cuenta => cuenta.proveedor)).size,
    conDatos: filas.filter(fila => fila.ventana.usado !== null || fila.ventana.tokensLocales !== null).length,
  };
}
