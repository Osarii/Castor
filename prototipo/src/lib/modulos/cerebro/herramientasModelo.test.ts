import { expect, test } from 'bun:test';
import type { CuentaCuota } from '../cuotas/modelo';
import type { EstadoCupos } from './cupos';
import type { InformeSeguridad } from './seguridad';
import { cuentasPorProveedor, hallazgosSeguridad } from './herramientasModelo';

test('ordena los hallazgos por gravedad sin modificar el informe ni el orden de los empates', () => {
  const niveles = ['bien', 'revisar', 'rompe', 'revisar'] as const;
  const informe: InformeSeguridad = {
    base: 'sha', paquetes: [], hallazgos: niveles.map((nivel, i) => ({ nivel, mensaje: String(i), archivo: null, linea: null })),
  };
  expect(hallazgosSeguridad(informe).map(h => h.mensaje)).toEqual(['2', '1', '3', '0']);
  expect(informe.hallazgos.map(h => h.nivel)).toEqual([...niveles]);
  expect(hallazgosSeguridad({ ...informe, hallazgos: [] })).toEqual([]);
});

test('distingue las cuentas visibles de los bloqueos registrados por proveedor', () => {
  const cuentas: CuentaCuota[] = [{ id: '1', proveedor: 'codex', nombre: 'Cuenta' }];
  const estado: EstadoCupos = {
    version: 1, config: { recordar: true, diario: null, escalera: {} }, dia: 0, invocaciones: 0, reservado_centavos: 0,
    cuentas: {
      anterior: { proveedor: 'codex', bloqueo: { hasta: null, desde_ms: 0 }, pasos: {} },
      libre: { proveedor: 'codex', bloqueo: null, pasos: {} },
      otro: { proveedor: 'claude', bloqueo: { hasta: null, desde_ms: 0 }, pasos: {} },
    },
  };
  expect(cuentasPorProveedor('codex', cuentas, estado)).toEqual({ cuentas: 1, bloqueos: 1 });
  expect(cuentasPorProveedor('agy', cuentas, estado)).toEqual({ cuentas: 0, bloqueos: 0 });
});
