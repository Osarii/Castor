import { expect, mock, test } from 'bun:test';

const invocaciones: Array<[string, Record<string, unknown>]> = [];
mock.module('@tauri-apps/api/core', () => ({
  invoke: async (command: string, args: Record<string, unknown>) => {
    invocaciones.push([command, args]);
    return { evidence: { run_id: args.runId, file_diffs: [] }, captures: [], before: null, after: null };
  },
}));

const { leerFase, adjuntarCapturaFase, servicioObjetivos } = await import('./objetivos');
const { crearObjetivoPorFases } = await import('./vistaFases');

test('crea el objetivo por fases con cuentas y política', async () => {
  invocaciones.length = 0;
  await crearObjetivoPorFases('Plan', '/repo', { tareas: [] }, {
    concurrenciaMaximaFases: 3,
    repartirCuentas: true,
    cuentasFases: { fase1: 'cuenta-a' },
    cuentasReparto: { codex: ['cuenta-a', 'cuenta-b'] },
  });
  expect(invocaciones).toEqual([['crear_objetivo_por_fases', {
    prompt: 'Plan', repo: '/repo', plantilla: { tareas: [] }, maxFasesPorCorrida: null,
    concurrenciaMaximaFases: 3, repartirCuentas: true,
    cuentasFases: { fase1: 'cuenta-a' }, cuentasReparto: { codex: ['cuenta-a', 'cuenta-b'] },
  }]]);
});

test('lee y adjunta una captura de fase con el contrato Tauri', async () => {
  invocaciones.length = 0;
  const vista = await leerFase('run-1', 'proyecto-1');
  expect(vista.evidence.run_id).toBe('run-1');
  await adjuntarCapturaFase('run-1', 'proyecto-1', 'captura-1', 'antes');
  expect(invocaciones).toEqual([
    ['fase_evidencia', { runId: 'run-1', projectId: 'proyecto-1' }],
    ['fase_evidencia', { runId: 'run-1', projectId: 'proyecto-1', captureId: 'captura-1', momento: 'antes' }],
  ]);
});

test('crear y previsualizar envían la cuenta opcional sin cambiar el valor por defecto', async () => {
  for (const cuenta of [undefined, 'trabajo']) {
    const datos = {
      solicitud_id: '12345678-1234-4234-8234-123456789abc', titulo: 'Prueba sin agentes',
      ...(cuenta ? { cuenta_codex: cuenta } : {}),
      politica: { modo: 'supervisado' as const, intentos_por_agente: 1, intentos_totales: 1, sustituciones: 0, estancamiento: 1 },
      tareas: [{ id: 'principal', criterio: 'Prueba', depende_de: [], variantes: [{ agente: 'codex', manifiesto: {
        schema: 'orchestor.mission/v1', objective: 'Prueba',
        project: { id: 'demo', repo: '/simulado', base_commit: 'a'.repeat(40) },
        authorized_files: ['src/**'], assignments: [{ agent: 'codex', write_scope: ['src/**'] }],
      } }] }],
    };
    invocaciones.length = 0;
    await servicioObjetivos.previsualizar(datos);
    await servicioObjetivos.crear(datos);
    const nuevos = { ...datos, permisos_confirmados: true, politica: { ...datos.politica, permisos: 'completo' } };
    expect(invocaciones).toEqual([
      ['objetivos', { accion: 'previsualizar', datos: nuevos }],
      ['objetivos', { accion: 'crear', datos: nuevos }],
    ]);
    if (cuenta) expect(datos.cuenta_codex).toBe(cuenta);
    else expect(datos).not.toHaveProperty('cuenta_codex');
  }
});

test('reejecutar una fase envía la confirmación explícita', async () => {
  invocaciones.length = 0;
  await servicioObjetivos.reejecutarFase('obj-1', 'fase1');
  expect(invocaciones).toEqual([['objetivos', { accion: 'reejecutar_fase', datos: { id: 'obj-1', tarea: 'fase1', confirmado: true } }]]);
});

test('reintentar desde cero y reanudar un checkpoint invocan acciones distintas', async () => {
  invocaciones.length = 0;
  await servicioObjetivos.reintentarFase('obj-1', 'fase1');
  await servicioObjetivos.reanudarFase('obj-1', 'fase1');
  await servicioObjetivos.reintentarFase('obj-1', 'fase1', false);
  const datos = { id: 'obj-1', tarea: 'fase1', confirmado: true };
  expect(invocaciones).toEqual([
    ['objetivos', { accion: 'reintentar_fase', datos }],
    ['objetivos', { accion: 'reanudar_fase', datos }],
    ['objetivos', { accion: 'reintentar_fase', datos: { ...datos, empezar_de_cero: true } }],
  ]);
});

test('ampliar alcance guarda confirmación sin ejecutar agentes', async () => {
  invocaciones.length = 0;
  await servicioObjetivos.ampliarAlcance('obj-1', 'principal');
  expect(invocaciones).toEqual([['objetivos', { accion: 'ampliar_alcance', datos: { id: 'obj-1', tarea: 'principal', confirmado: true } }]]);
});

test('guarda el ajuste y continúa por el camino de pausa o checkpoint', async () => {
  invocaciones.length = 0;
  const datos = { id: 'obj-1', tarea: 'fase1', confirmado: true };
  const texto = { texto: 'Procesa solo los primeros ocho partidos.' };
  const ajuste = { ...texto, alcance: ['datos/primer-lote/**'] };
  await servicioObjetivos.guardarAjusteYContinuar(datos.id, datos.tarea, texto, false);
  await servicioObjetivos.guardarAjusteYContinuar(datos.id, datos.tarea, ajuste, true);
  expect(invocaciones).toEqual([
    ['objetivos', { accion: 'continuar', datos: { ...datos, ajuste_proximo_intento: texto } }],
    ['objetivos', { accion: 'reintentar_fase', datos: { ...datos, ajuste_proximo_intento: ajuste } }],
  ]);
});
