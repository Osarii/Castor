import { expect, test } from 'bun:test';
import { resumirAutomatizacion } from './automatizacionesVistaModelo';
import type { Ejecucion } from './modelo';

test('muestra la última entrada y una solicitud abierta aun con el horario pausado', () => {
  const abierta: Ejecucion = { id: 'a', prevista: 1, registrada: 1, detalle: 'Pendiente', estado: 'pendiente' };
  const ultima: Ejecucion = { ...abierta, id: 'b', registrada: 2, estado: 'cerrada' };
  expect(resumirAutomatizacion({ historial: [ultima, abierta], pausada: true, proxima: 3 }))
    .toEqual({ ultima, estado: 'Pendiente de aprobación', proxima: null });
});

test('distingue una programación vigente de una que terminó', () => {
  expect(resumirAutomatizacion({ historial: [], pausada: false, proxima: 3 }))
    .toEqual({ ultima: null, estado: 'Programada', proxima: 3 });
  expect(resumirAutomatizacion({ historial: [], pausada: false, proxima: null }).estado)
    .toBe('Sin próxima ejecución');
});
