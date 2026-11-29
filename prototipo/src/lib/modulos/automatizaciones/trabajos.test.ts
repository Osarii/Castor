import { expect, test } from 'bun:test';
import type { ObjetivoPersistente } from '$lib/servicios/objetivos';
import { prepararTrabajo, ejecutarTrabajo } from './trabajos';

function origen(): ObjetivoPersistente {
  return {
    id: 'origen', titulo: 'Revisión recurrente', estado: 'verificado', cuenta_codex: 'principal', cuenta_claude: 'revision',
    politica: { modo: 'supervisado', intentos_por_agente: 1, intentos_totales: 2, sustituciones: 0, estancamiento: 1,
      max_invocaciones: 3, max_fases_por_corrida: 1, ventanas_utc: [{ dias: [1], inicio: 600, fin: 900 }], vence_en: '2030-01-01T00:00:00Z' },
    tareas: [{ id: 'revision', criterio: 'Revisar el proyecto', depende_de: [], estado: 'verificada', intentos: 2,
      intentos_agente: 1, intentos_totales: 2, agentes: ['codex'], motivo: 'Verificada', mision: 'corrida-anterior',
      revision_manual: true, archivos_aceptacion: ['prueba.ts'], prueba_aceptacion: 'bun test prueba.ts', cuenta: 'principal',
      variantes: [{ agente: 'codex', manifiesto: { project: { repo: '/proyecto', base_commit: 'base-configurada' }, budget: { max_tokens: 100 } } }] }],
    avisos: [], creado_en: '2026-01-01T00:00:00Z', pausado: true, cancelado: false, vencido: false,
    invocaciones_reservadas: 3, revision_plan: 2,
  };
}

test('cada recurrencia crea un objetivo distinto, aun cuando el original terminó', () => {
  const o = origen(), primera = prepararTrabajo(o, 'solicitud-1'), segunda = prepararTrabajo(o, 'solicitud-2');
  expect(primera.solicitud_id).not.toBe(segunda.solicitud_id);
  expect(primera.tareas).toHaveLength(1);
  expect(primera.tareas[0]).not.toHaveProperty('estado');
  expect(primera.tareas[0]).not.toHaveProperty('intentos');
  expect(primera).not.toHaveProperty('invocaciones_reservadas');
  expect(primera.tareas[0]).not.toHaveProperty('mision');
});

test('conserva cuentas, presupuesto, horarios, aceptación, permisos y revisiones manuales', () => {
  const o = origen(), entrada = prepararTrabajo(o, 'nueva');
  expect(entrada.politica).toEqual(o.politica);
  expect(entrada.cuenta_codex).toBe('principal'); expect(entrada.cuenta_claude).toBe('revision');
  expect(entrada.tareas[0].cuenta).toBe('principal');
  expect(entrada.tareas[0].prueba_aceptacion).toBe('bun test prueba.ts');
  expect(entrada.tareas[0].archivos_aceptacion).toEqual(['prueba.ts']);
  expect(entrada.tareas[0].revision_manual).toBe(true);
  expect(entrada.tareas[0].variantes).toEqual(o.tareas[0].variantes!);
});

test('preparar una ejecución no modifica el objetivo original ni comparte su contrato mutable', () => {
  const o = origen(), antes = structuredClone(o), entrada = prepararTrabajo(o, 'nueva');
  entrada.politica.max_invocaciones = 1;
  entrada.tareas[0].variantes[0].manifiesto.project = {};
  expect(o).toEqual(antes);
});

test('objetivo cancelado y fase sin contrato fallan antes de crear o gastar cuota', () => {
  const o = origen(); o.cancelado = true; expect(() => prepararTrabajo(o, 'nueva')).toThrow('cancelado');
  o.cancelado = false; o.tareas[0].variantes = []; expect(() => prepararTrabajo(o, 'nueva')).toThrow('contrato reutilizable');
});

test('aprobar un trabajo crea una ejecución nueva y autoriza solo la primera fase manual', async () => {
  const o = origen(), pasos: string[] = [];
  await ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o],
    crear: async entrada => { expect(entrada.solicitud_id).toBe('nueva'); pasos.push('crear'); return { ...o, id: 'nueva' }; },
    aprobarTarea: async (id, tarea, fuente) => { expect([id, tarea, fuente]).toEqual(['nueva', 'revision', 'boton:automatizaciones']); pasos.push('aprobar'); return o; },
    continuar: async () => { throw new Error('No debe continuar dos veces'); },
  });
  expect(pasos).toEqual(['crear', 'aprobar']);
});

test('sin revisión manual se usa continuar con confirmación explícita y nunca el ID original', async () => {
  const o = origen(); o.tareas[0].revision_manual = false;
  let llamadas = 0;
  await ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o], crear: async () => ({ ...o, id: 'nueva' }),
    aprobarTarea: async () => { throw new Error('No hay revisión manual'); },
    continuar: async (id, confirmado) => { expect([id, confirmado]).toEqual(['nueva', true]); llamadas++; return o; },
  });
  expect(llamadas).toBe(1);
});

test('si falla crear no se despacha ni aprueba nada', async () => {
  const o = origen(); let envios = 0;
  await expect(ejecutarTrabajo(o.id, 'nueva', {
    listar: async () => [o], crear: async () => { throw new Error('Contrato obsoleto'); },
    aprobarTarea: async () => { envios++; return o; }, continuar: async () => { envios++; return o; },
  })).rejects.toThrow('Contrato obsoleto');
  expect(envios).toBe(0);
});
