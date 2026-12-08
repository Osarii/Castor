import { expect, test } from 'bun:test';
import { capturarTransiciones, transicionesCaptura } from './capturaFase';
import type { ObjetivoPersistente, TareaObjetivo } from './objetivos';

const tarea = (estado: TareaObjetivo['estado'], mision = 'run-1') => ({ id: 'fase-2', estado, mision, historial_misiones: [mision] }) as TareaObjetivo;
const objetivo = (t: TareaObjetivo) => ({ tareas: [t] }) as ObjetivoPersistente;

test('detecta solo entradas a ejecución y verificada, ignora parcial', () => {
  expect(transicionesCaptura(objetivo(tarea('pendiente')), objetivo(tarea('en_curso')))[0]).toMatchObject({ runId: 'run-1', momento: 'antes' });
  expect(transicionesCaptura(objetivo(tarea('en_curso')), objetivo(tarea('verificada')))[0]?.momento).toBe('despues');
  expect(transicionesCaptura(objetivo(tarea('en_curso')), objetivo(tarea('parcial')))).toEqual([]);
  expect(transicionesCaptura(objetivo(tarea('verificada', 'run-viejo')), objetivo({ ...tarea('verificada', 'run-nuevo'), historial_misiones: ['run-viejo', 'run-nuevo'] } as TareaObjetivo))[0]).toMatchObject({ runId: 'run-nuevo', momento: 'despues' });
});

test('omite sin sesión con aviso y no falla la fase', async () => {
  const avisos = await capturarTransiciones([{ tarea: 'fase-2', runId: 'run-1', momento: 'antes' }], null, new Set());
  expect(avisos[0]).toContain('omitida');
});

test('deja la captura automática de fases planificadas al motor', () => {
  const fase = { ...tarea('en_curso'), plan_fase: { id: 'fase-2' } } as TareaObjetivo;
  expect(transicionesCaptura(objetivo(tarea('pendiente')), objetivo(fase))).toEqual([]);
});

test('no repite momentos ya completados', async () => {
  const completadas = new Set(['run-1:antes']);
  expect(await capturarTransiciones([{ tarea: 'fase-2', runId: 'run-1', momento: 'antes' }], null, completadas)).toEqual([]);
});

test('devuelve aviso si captura/adición falla', async () => {
  const avisos = await capturarTransiciones([{ tarea: 'fase-2', runId: 'run-1', momento: 'antes' }], {
    projectId: 'proyecto', page: { session_id: 'sesion' } as never, urlVistaPrevia: 'http://localhost',
  }, new Set());
  // La llamada sin Tauri lanza y debe convertirse en aviso.
  expect(avisos[0]).toContain('falló');
});
