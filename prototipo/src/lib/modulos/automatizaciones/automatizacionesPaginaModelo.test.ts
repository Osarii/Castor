import { expect, test } from 'bun:test';
import { borradorRecordatorio, mostrarPlantillas, plantillasRecordatorio, totalEjecuciones } from './automatizacionesPaginaModelo';

test('suma el historial registrado en todas las programaciones', () => {
  expect(totalEjecuciones([])).toBe(0);
  expect(totalEjecuciones([{ historial: [1, 2] }, { historial: [] }, { historial: [3] }])).toBe(3);
});

test('las plantillas solo aparecen con una colección vacía y legible', () => {
  expect(mostrarPlantillas(false, false, false, 0)).toBe(true);
  expect(mostrarPlantillas(true, false, false, 0)).toBe(false);
  expect(mostrarPlantillas(false, true, false, 0)).toBe(false);
  expect(mostrarPlantillas(false, false, true, 0)).toBe(false);
  expect(mostrarPlantillas(false, false, false, 1)).toBe(false);
});

test('las plantillas precargan el siguiente horario válido en UTC', () => {
  const viernes = new Date('2026-12-11T21:00:00Z');
  expect(borradorRecordatorio(plantillasRecordatorio[1], viernes)).toMatchObject({ frecuencia: 'semanal', fecha: '2026-12-18', hora: '21:00' });
  expect(borradorRecordatorio(plantillasRecordatorio[0], viernes)).toMatchObject({ frecuencia: 'diaria', fecha: '2026-12-12', hora: '15:00' });
  expect(borradorRecordatorio(plantillasRecordatorio[2], new Date('2026-12-31T00:00:00Z')))
    .toMatchObject({ frecuencia: 'una', fecha: '2027-01-01', hora: '15:00' });
});
