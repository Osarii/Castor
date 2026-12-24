import { expect, test } from 'bun:test';
import type { ObjetivoPersistente, TareaObjetivo } from './contrato';
import { accionPrincipalVisible, accionesPrincipales, decidirAccionesFase, extractoConsigna, reservaContinuarFase } from './accionesFaseModelo';
import { resumirFases } from './resumenFases';

const fase: TareaObjetivo = {
  id: 'fase', criterio: 'Preparar los cambios', estado: 'pendiente', motivo: '',
  intentos: 0, intentos_agente: 0, intentos_totales: 0, agentes: [], depende_de: [],
  revision_manual: false, archivos_aceptacion: [],
};
const objetivo: ObjetivoPersistente = {
  id: 'objetivo', titulo: 'Trabajo', estado: 'pausado', creado_en: '', avisos: [],
  pausado: true, cancelado: false, vencido: false, revision_plan: 0, invocaciones_reservadas: 0, tareas: [fase],
  politica: { modo: 'supervisado', intentos_por_agente: 2, intentos_totales: 4, sustituciones: 1, estancamiento: 3 },
};

function decidir(cambios: Partial<TareaObjetivo>, cambiosObjetivo: Partial<ObjetivoPersistente> = {}) {
  const tarea = { ...fase, ...cambios };
  return decidirAccionesFase({ ...objetivo, tareas: [tarea], ...cambiosObjetivo }, tarea);
}

test('la barra absorbe Continuar para su fase y deja disponibles las acciones de revisión', () => {
  const espera = decidir({ estado: 'esperando_aprobacion' }).principal;
  const bloqueada = decidir({ estado: 'bloqueada' }).principal;
  const activa = decidir({ estado: 'en_curso', mision: 'run' }).principal;
  expect(accionPrincipalVisible(espera, true)).toBeNull();
  expect(accionPrincipalVisible(espera, false)).toBe('continuar');
  expect(accionPrincipalVisible(bloqueada, true)).toBe('revisarRecuperacion');
  expect(accionPrincipalVisible(activa, false)).toBe('actividad');
});

test('ofrece continuar con revisión manual inicial o espera explícita', () => {
  expect(decidir({ estado: 'esperando_aprobacion', diagnostico: 'pruebas' })).toMatchObject({
    principal: 'continuar', motivo: expect.stringContaining('pruebas fallidas'), mas: ['descartar'], deshabilitada: false,
  });
  expect(decidir({ revision_manual: true })).toMatchObject({
    principal: 'continuar', motivo: expect.stringContaining('primer intento'), mas: ['dividir', 'descartar'],
  });
  expect(accionesPrincipales.continuar.consecuencia).toBe('Esto puede iniciar agentes y usar cuota.');
  expect(decidir({ revision_manual: true, intentos: 1 }).principal).toBeNull();
  expect(reservaContinuarFase({ ...fase, estado: 'esperando_aprobacion', motivo: 'BLOQUEO: reparación' })).toBe(true);
});

test('una fase pendiente sin autorización explícita queda a la espera de despacho o de la base Git', () => {
  expect(decidir({})).toMatchObject({
    principal: null, motivo: expect.stringContaining('despacho automático'), mas: ['dividir', 'descartar'],
  });
  expect(decidir({ depende_de: ['anterior'] })).toMatchObject({
    principal: 'confirmarBase', confirmarBase: true, motivo: expect.stringContaining('base Git integrada'),
  });
  expect(decidir({ depende_de: ['anterior'], base_integrada: 'a'.repeat(40), division_aplicada: true })).toMatchObject({
    principal: null, confirmarBase: false, mas: ['descartar'],
  });
});

test('conserva el límite de intentos y las condiciones de cancelación y vencimiento', () => {
  const espera = { estado: 'esperando_aprobacion' } as const;
  expect(decidir({ ...espera, intentos: 4 })).toMatchObject({
    principal: 'continuar', deshabilitada: true, motivo: expect.stringContaining('Límite total'),
  });
  expect(decidir(espera, { vencido: true })).toMatchObject({
    principal: 'continuar', deshabilitada: true, motivo: expect.stringContaining('venció'),
  });
  expect(decidir(espera, { cancelado: true })).toMatchObject({
    deshabilitada: true, motivo: 'La tarea fue cancelada.',
  });
});

test('muestra la causa y la recuperación para ambos estados de bloqueo', () => {
  expect(decidir({ estado: 'bloqueada', motivo: 'Proceso interrumpido' }, { pausado: false })).toMatchObject({
    principal: 'revisarRecuperacion', motivo: expect.stringContaining('Pausa la tarea'), informe: 'Proceso interrumpido', mas: [],
  });
  expect(decidir({ estado: 'esperando_aprobacion', motivo: 'BLOQUEO: falta base', depende_de: ['anterior'] })).toMatchObject({
    principal: 'revisarRecuperacion', motivo: expect.stringContaining('causa registrada'),
    informe: 'BLOQUEO: falta base', confirmarBase: true, mas: ['descartar'],
  });
});

test('la fase activa ofrece actividad con una corrida y cancelación en el plegable', () => {
  expect(decidir({ estado: 'en_curso', mision: 'run-1' })).toMatchObject({
    principal: 'actividad', motivo: 'Sin paso activo informado por el motor.', mas: ['cancelar'],
  });
  expect(decidir({ estado: 'en_curso' })).toMatchObject({
    principal: null, motivo: expect.stringContaining('Esperando que el motor asigne una corrida'), mas: ['cancelar'],
  });
});

test('respeta la revisión de integración, el conflicto y la reversión', () => {
  const verificada = { estado: 'verificada', rama_fase: 'castor/fase/a' } as const;
  expect(decidir(verificada)).toMatchObject({
    principal: 'revisarIntegracion', motivo: expect.stringContaining('pendiente de integrar'), mas: ['revertir'], porIntegrar: true,
  });
  expect(decidir({ ...verificada, motivo: 'CONFLICTO_INTEGRACION: la base cambió' })).toMatchObject({
    principal: 'revisarIntegracion', mas: ['revertir', 'reejecutar'],
  });
  expect(decidir({ ...verificada, integrada_en: 'abc' })).toMatchObject({
    principal: null, motivo: 'La fase está verificada e integrada.', mas: ['revertir'],
  });
  expect(decidir({ estado: 'verificada' }, { pausado: false })).toMatchObject({
    principal: null, motivo: expect.stringContaining('verificada con pruebas'), mas: [],
  });
});

test('parcial y fallida muestran último informe y solo recuperan si hay checkpoint', () => {
  const checkpoint = { run_id: 'run-1' };
  expect(decidir({ estado: 'parcial', checkpoint, motivo: 'Auditoría incompleta' })).toMatchObject({
    principal: 'recuperar', motivo: expect.stringContaining('sin verificar'), informe: 'Auditoría incompleta', mas: [],
  });
  expect(decidir({ estado: 'fallida', checkpoint, motivo: 'Pruebas fallidas' })).toMatchObject({
    principal: 'recuperar', motivo: expect.stringContaining('Intentos agotados'), informe: 'Pruebas fallidas', mas: ['descartar'],
  });
  expect(accionesPrincipales.recuperar.consecuencia).toContain('sin iniciar agentes');
  const fallida = { ...fase, estado: 'fallida' } as const;
  expect(resumirFases({ tareas: [fallida] }).revision).toBe(1);
  expect(decidir(fallida).principal).toBeNull();
  expect(decidir({ estado: 'parcial' }).principal).toBeNull();
});

test('todos los modos muestran la espera de la fase y el destino real de integración', () => {
  const primera = { ...fase, id: 'fase-1', estado: 'verificada', rama_fase: 'castor/fase/corrida' } as const;
  const segunda = { ...fase, id: 'fase-2', revision_manual: true, depende_de: [primera.id] };
  const completo = { ...objetivo, tareas: [primera, segunda], politica: {
    ...objetivo.politica, modo: 'autonomo_controlado', permisos: 'completo',
  } } satisfies ObjetivoPersistente;
  expect(decidirAccionesFase(completo, segunda)).toMatchObject({
    principal: null, confirmarBase: false, integrarDependencia: null, motivo: 'Esperando a la fase 1.',
  });
  expect(decidirAccionesFase(completo, { ...primera, rama_fase: null, integrada_en: 'abc1234def', rama_integracion: 'main' }).motivo)
    .toBe('Integrada en main (abc1234)');
  const cambios = 'INTEGRACION_CAMBIOS_LOCALES: El repositorio tiene cambios sin confirmar.';
  expect(decidirAccionesFase(completo, { ...primera, motivo: cambios })).toMatchObject({
    principal: null, porIntegrar: true, motivo: 'El repositorio tiene cambios sin confirmar.',
  });
  for (const permisos of ['medio', 'estricto'] as const) {
    const otro = { ...completo, politica: { ...objetivo.politica, permisos } };
    expect(decidirAccionesFase(otro, segunda)).toMatchObject({
      principal: null, confirmarBase: false, integrarDependencia: null, motivo: 'Esperando a la fase 1.',
    });
  }
});

test('las fases descartadas o canceladas conservan el historial', () => {
  expect(decidir({ estado: 'descartada' })).toMatchObject({
    principal: null, motivo: expect.stringContaining('historial se conserva'), mas: [],
  });
  expect(decidir({ estado: 'descartada', motivo: 'Fase cancelada por el operador' })).toMatchObject({
    principal: null, motivo: expect.stringContaining('fue cancelada'), mas: [],
  });
});

test('ampliar alcance requiere pausa, permisos heredados y una fase elegible', () => {
  const variantes = [{ agente: 'codex', manifiesto: { authorized_files: ['src/a.ts'] } }];
  expect(decidir({ variantes }).mas).toEqual(['dividir', 'descartar', 'ampliar']);
  expect(decidir({ variantes }, { pausado: false }).mas).toEqual(['descartar']);
  expect(decidir({ variantes }, { politica: { ...objetivo.politica, permisos: 'estricto' } }).mas).not.toContain('ampliar');
  expect(decidir({ variantes, checkpoint: { run_id: 'run-1' } }).mas).not.toContain('ampliar');
  expect(decidir({ variantes }, { tareas: [{ ...fase, estado: 'en_curso' }] }).mas).not.toContain('ampliar');
});

test('la consigna completa se ofrece solo cuando el extracto recorta contenido', () => {
  expect(extractoConsigna('  Cambiar\n   el título…  ')).toEqual({ extracto: 'Cambiar el título…', completa: '' });
  const consigna = 'Una consigna larga con datos de la fase. '.repeat(6).trim();
  expect(extractoConsigna(consigna)).toEqual({ extracto: expect.stringMatching(/…$/), completa: consigna });
  expect(extractoConsigna(consigna).extracto.length).toBeLessThan(consigna.length);
});

test('un choque de lo retomado en un plan automático deja reejecutar la fase', () => {
  const automatico = { politica: { ...objetivo.politica, modo: 'autonomo_controlado', permisos: 'completo' } } as const;
  const verificada = { estado: 'verificada', rama_fase: 'castor/fase/a' } as const;
  expect(decidir({ ...verificada, motivo: 'CONFLICTO_INTEGRACION: conflicto en app.txt' }, automatico).mas).toContain('reejecutar');
  expect(decidir(verificada, automatico).mas).not.toContain('reejecutar');
});
