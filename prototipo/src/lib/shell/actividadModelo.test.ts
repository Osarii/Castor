import { expect, test } from 'bun:test';
import { agruparActividad, extraerEventosActividad, ultimaVerificacion, verificacionesDesdeBitacora } from './actividadModelo';

test('filtra por tipo, agrupa por día y conserva el destino y los eventos sin fecha', () => {
  const tarea = { id: 't', titulo: 'Tarea', proyecto: { id: 'p', nombre: 'Proyecto' } };
  const datos = { t: [
    { tipo: 'creado', fecha: '2026-12-02T12:00:00' },
    { tipo: 'resultado_intento', fecha: '2026-12-03T09:00:00' },
    { tipo: 'aprobar_tarea', at: '2026-12-03T15:00:00' },
    { tipo: 'evento_nuevo' },
  ] };
  const grupos = agruparActividad([tarea], datos, 'todos');
  expect(grupos.map(g => g.eventos.map(e => e.titulo))).toEqual([
    ['Fase aprobada', 'Resultado de intento'], ['Tarea creada'], ['evento nuevo'],
  ]);
  expect(grupos[2].dia).toBe('Fecha sin registrar');
  expect(agruparActividad([tarea], datos, 'decisiones')[0].eventos[0].tarea).toBe(tarea);
});

test('la línea de tiempo conserva referencias y omite las copias del objetivo', () => {
  const [evento] = extraerEventosActividad([{ tipo: 'creado', secuencia: 42, documento: { tareas: [] } }]);
  expect(evento).toMatchObject({ tipo: 'creado', secuencia: 42 });
  expect(evento).not.toHaveProperty('documento');
});

test('la verificación exige integrar la rama y toma la hora del nuevo cierre tras reabrir', () => {
  const fecha = '2026-12-03T12:00:00Z';
  const verificada = { estado: 'verificada', rama_fase: 'rama' };
  const pendiente = { tipo: 'resultado_intento', documento: { tareas: [verificada] } };
  const integrada = { tipo: 'confirmar_integracion', fecha, documento: { tareas: [{ ...verificada, integrada_en: 'sha' }] } };
  expect(ultimaVerificacion([pendiente])).toBeNaN();
  expect(ultimaVerificacion([pendiente, integrada, { ...integrada, fecha: '2026-12-04T12:00:00Z' }])).toBe(Date.parse(fecha));
  expect(ultimaVerificacion([pendiente, integrada, pendiente])).toBeNaN();
  expect(ultimaVerificacion([pendiente, integrada, pendiente, { ...integrada, fecha: '2026-12-04T12:00:00Z' }])).toBe(Date.parse('2026-12-04T12:00:00Z'));
});

test('registra la verificación de una fase con el objetivo aún abierto, sin contar eventos repetidos', () => {
  const f = { id: 'fase-1', estado: 'verificada' };
  const pendiente = { id: 'fase-2', estado: 'en_curso' };
  const fecha = '2026-12-03T12:00:00Z';
  const eventos = [
    { tipo: 'resultado_intento', fecha, documento: { tareas: [f, pendiente] } },
    { tipo: 'intento_reservado', fecha: '2026-12-04T12:00:00Z', documento: { tareas: [f, pendiente] } },
  ];
  const cierre = verificacionesDesdeBitacora(eventos);
  expect(cierre.fases['fase-1']).toBe(Date.parse(fecha));
  expect(cierre.fases['fase-2']).toBeUndefined();
  expect(cierre.objetivo).toBeNaN();
});
