import { expect, test } from 'bun:test';
import { resumirCuotas } from './cuotasVistaModelo';
import type { CuentaCuota, Lectura } from './modelo';

test('cuenta coberturas por ventana sin mezclar perfiles o porcentajes', () => {
  const cuentas: CuentaCuota[] = [
    { proveedor: 'codex', id: 'a', nombre: 'A' },
    { proveedor: 'codex', id: 'b', nombre: 'B' },
    { proveedor: 'claude', id: 'a', nombre: 'C' },
  ];
  const lecturas: Record<string, Lectura> = {
    'codex:a': { proveedor: 'codex', cuenta: 'a', recibidoEn: 10, motivo: null, datos: { primary: { usedPercent: 0, windowDurationMins: 300 } } },
  };
  const sesion = resumirCuotas(cuentas, lecturas, 'Sesión', 10);
  expect(sesion.proveedores).toBe(2);
  expect(sesion.conDatos).toBe(1);
  expect(sesion.filas.map(f => f.ventana.usado)).toEqual([0, null, null]);
  expect(resumirCuotas(cuentas, lecturas, 'Semana', 10).conDatos).toBe(0);
});
