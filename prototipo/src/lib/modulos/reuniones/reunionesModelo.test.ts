import { expect, test } from 'bun:test';
import sesion from '../../servicios/tauri/__fixtures__/sesion.json';
import { mapearDetalleReunion, ultimaMarca } from './reunionesModelo';

test('el detalle conserva los turnos, hallazgos y vínculo de la sesión recibida', () => {
  const detalle = mapearDetalleReunion({ sesion, estado: 'aceptada', proyecto_id: 'proyecto-vinculado' });
  expect(detalle.proyectoId).toBe('proyecto-vinculado');
  expect(detalle.puntos).toBe(sesion.requisitos.items);
  expect(detalle.turnos).toHaveLength(sesion.transcripcion.turnos.length);
  expect(detalle.marca).toBeUndefined();
});

test('usa la mayor marca transcrita y deja sin dato una llamada sin tiempos', () => {
  expect(ultimaMarca([{ t: '' }, { t: 'transcripción' }])).toBeUndefined();
  expect(ultimaMarca([{ t: '01:02:03' }, { t: '04:00' }, { t: '58:09' }])).toBe('01:02:03');
  expect(ultimaMarca([{ t: '14:55,20' }, { t: '14:55.3' }])).toBe('14:55.3');
});
