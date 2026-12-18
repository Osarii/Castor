import { expect, test } from 'bun:test';
import type { TareaObjetivo } from '$lib/servicios/objetivos';
import { etiquetaAhorroRtk, faseAbiertaInicial, resumirFases, textoProgreso } from './resumenFases';

function fase(id: string, cambios: Partial<TareaObjetivo> = {}): TareaObjetivo {
  return {
    id, criterio: `Trabajo ${id}`, estado: 'pendiente', agentes: [], motivo: '',
    intentos: 0, intentos_agente: 0, intentos_totales: 0, depende_de: [],
    revision_manual: false, archivos_aceptacion: [], ...cambios,
  };
}

test('objetivo vacío', () => {
  expect(resumirFases({ tareas: [] })).toEqual({
    fases: [], verificadas: 0, enCurso: 0, revision: 0, bloqueadas: 0, accesos: [],
  });
});

test('cuenta fases concurrentes, no roles, y conserva orden y cuenta explícita', () => {
  const tareas = [
    fase('z', { estado: 'en_curso', agentes: ['codex', 'claude', 'codex'], cuenta: 'equipo' }),
    fase('a', { estado: 'en_curso', agentes: ['antigravity'] }),
  ];
  const resumen = resumirFases({ tareas });
  expect(resumen.enCurso).toBe(2);
  expect(resumen.revision + resumen.bloqueadas).toBe(0);
  expect(resumen.accesos.map(f => f.id)).toEqual(['z', 'a']);
  expect(resumen.fases[0].proveedores).toBe('Codex, Claude');
  expect(resumen.fases[1].proveedores).toBe('Antigravity (agy)');
  expect(resumen.fases.map(f => f.cuenta)).toEqual(['Cuenta: equipo', 'Cuenta no informada']);
  expect(tareas[0].agentes).toEqual(['codex', 'claude', 'codex']);
});

test('tolera datos sin agentes ni cuenta sin inferir aprobación', () => {
  const { agentes, ...sinAgentes } = fase('vacia', { criterio: '' });
  const resumen = resumirFases({ tareas: [sinAgentes as TareaObjetivo] });
  expect(resumen.fases[0]).toMatchObject({
    id: 'vacia', nombre: 'Fase 1', proveedores: 'No informados',
    cuenta: 'Cuenta no informada', categoria: null, estado: 'pendiente',
  });
  expect(resumen.accesos).toEqual([]);
});

test('una cuenta compartida no fusiona fases ni supone procesos activos', () => {
  const resumen = resumirFases({ tareas: [
    fase('uno', { estado: 'en_curso', cuenta: 'comun' }),
    fase('dos', { estado: 'en_curso', cuenta: 'comun' }),
  ] });
  expect(resumen.enCurso).toBe(2);
  expect(resumen.fases.map(f => f.cuenta)).toEqual(['Cuenta: comun', 'Cuenta: comun']);
});

test('separa revisión y bloqueos sin duplicar categorías', () => {
  const resumen = resumirFases({ tareas: [
    fase('verificada', { estado: 'verificada' }),
    fase('fallida', { estado: 'fallida' }),
    fase('bloqueada', { estado: 'bloqueada' }),
    fase('aprobacion', { estado: 'esperando_aprobacion' }),
    fase('parcial', { estado: 'parcial' }),
    fase('descartada', { estado: 'descartada' }),
    fase('pendiente'),
  ] });
  expect(resumen.verificadas).toBe(1);
  expect(resumen.revision).toBe(3);
  expect(resumen.bloqueadas).toBe(1);
  expect(resumen.accesos.map(f => f.id)).toEqual(['fallida', 'bloqueada', 'aprobacion', 'parcial']);
  expect(resumen.enCurso + resumen.revision + resumen.bloqueadas).toBe(resumen.accesos.length);
});

test('revisión manual exige evidencia explícita y dependencias verificadas', () => {
  const resumen = resumirFases({ tareas: [
    fase('base', { estado: 'verificada' }),
    fase('lista', { revision_manual: true, depende_de: ['base'] }),
    fase('espera', { revision_manual: true, depende_de: ['ausente'] }),
    fase('reintento', { revision_manual: true, intentos: 1 }),
    fase('automatica'),
  ] });
  expect(resumen.accesos.map(f => f.id)).toEqual(['lista']);
  expect(resumen.fases[1].estado).toBe('pendiente');
});

test('fase verificada pendiente de integración pide revisión una sola vez', () => {
  const resumen = resumirFases({ tareas: [
    fase('integrar', { estado: 'verificada', rama_fase: 'fase/a', motivo: 'CONFLICTO_INTEGRACION: revisar' }),
    fase('integrada', { estado: 'verificada', rama_fase: 'fase/b', integrada_en: 'abc' }),
  ] });
  expect(resumen.revision).toBe(1);
  expect(resumen.bloqueadas).toBe(0);
  expect(resumen.accesos.map(f => f.id)).toEqual(['integrar']);
});

test('actualizar el objetivo termina una fase y activa otra sin retener datos anteriores', () => {
  const tareas = [fase('primera', { estado: 'en_curso' }), fase('segunda')];
  const anterior = resumirFases({ tareas });
  const actual = resumirFases({ tareas: [
    { ...tareas[0], estado: 'verificada' }, { ...tareas[1], estado: 'en_curso' },
  ] });
  expect(anterior.accesos.map(f => f.id)).toEqual(['primera']);
  expect(actual.accesos.map(f => f.id)).toEqual(['segunda']);
  expect(actual.enCurso).toBe(1);
  expect(actual.verificadas).toBe(1);
});

test('progreso de una fase por revisar y de un plan vacío', () => {
  expect(textoProgreso(resumirFases({ tareas: [fase('a', { estado: 'esperando_aprobacion' })] }), 1))
    .toEqual(['0 de 1 verificadas', '1 por revisar']);
  expect(textoProgreso(resumirFases({ tareas: [] }), 0)).toEqual(['0 fases']);
});

test('progreso usa singular y plural y omite las categorías en cero', () => {
  const verificada = fase('a', { estado: 'verificada' });
  const activa = fase('b', { estado: 'en_curso' });
  const bloqueada = fase('c', { estado: 'bloqueada' });
  expect(textoProgreso(resumirFases({ tareas: [verificada] }), 1)).toEqual(['1 verificada']);
  expect(textoProgreso(resumirFases({ tareas: [verificada, activa, bloqueada] }), 3))
    .toEqual(['1 de 3 verificada', '1 fase en curso', '1 bloqueada']);
  const tareas = [
    verificada, activa, bloqueada, { ...verificada, id: 'd' }, { ...activa, id: 'e' }, { ...bloqueada, id: 'f' },
  ];
  expect(textoProgreso(resumirFases({ tareas }), tareas.length))
    .toEqual(['2 de 6 verificadas', '2 fases en curso', '2 bloqueadas']);
});

test('abre la primera fase que requiere atención en orden del plan', () => {
  const pendiente = fase('pendiente');
  const candidatas = [
    fase('revision', { estado: 'esperando_aprobacion' }),
    fase('bloqueada', { estado: 'bloqueada' }),
    fase('activa', { estado: 'en_curso' }),
  ];
  for (const primera of candidatas) {
    const tareas = [pendiente, primera, ...candidatas.filter(candidata => candidata !== primera)];
    expect(faseAbiertaInicial(resumirFases({ tareas }))).toBe(primera.id);
  }
});

test('deja el plan cerrado si está vacío o no requiere atención', () => {
  expect(faseAbiertaInicial(resumirFases({ tareas: [] }))).toBeNull();
  expect(faseAbiertaInicial(resumirFases({ tareas: [fase('pendiente')] }))).toBeNull();
});

test('muestra la cuenta heredada del proveedor actual sin perder la selección de fase', () => {
  const resumen = resumirFases({ cuenta_codex: 'codex-equipo', cuenta_claude: 'claude-equipo', tareas: [
    fase('heredada', { agentes: ['codex'] }),
    fase('propia', { agentes: ['codex'], cuenta: 'fase-equipo' }),
    fase('reemplazo', { agentes: ['codex', 'claude'], uso_intentos: [{ agente: 'claude' } as never] }),
  ] });
  expect(resumen.fases.map(f => f.cuenta)).toEqual(['Cuenta: codex-equipo', 'Cuenta: fase-equipo', 'Cuenta: claude-equipo']);
});

test('muestra los tokens ahorrados de intentos que usaron RTK', () => {
  expect(etiquetaAhorroRtk(undefined)).toBeUndefined();
  expect(etiquetaAhorroRtk(0)).toBeUndefined();
  expect(etiquetaAhorroRtk(42)).toBe('RTK ahorró ~42 tokens');
});
