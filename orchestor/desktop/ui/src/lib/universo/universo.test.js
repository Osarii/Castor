import { describe, expect, test } from 'bun:test';
import { adaptarRun, adaptarUniverso, estado, estadoEvento } from './adapter.js';
import { inicio, navegar, nivelActual } from './navigation.js';
import { textoSeguro } from './terminal.js';
import { adaptadorEjemplo } from './example.js';
import { nombreCorto } from './nombres.js';

test('nombre visible compacto sin perder el prompt original', () => {
  expect(nombreCorto('Implementa un lienzo para los agentes. Conservá la evidencia completa.')).toBe('un lienzo para los agentes');
  expect(nombreCorto('123e4567-e89b-12d3-a456-426614174000', 'Misión')).toBe('Misión');
});

const resumen = { id: 'run', proyecto_id: 'weir', supervisor: 'claude', auditor: 'claude', implementadores: ['codex'], veredicto: 'VERIFIED' };

describe('contrato del universo', () => {
  test('conserva proyectos vacíos y descubre proyectos de la evidencia', () => {
    const u = adaptarUniverso([{ id: 'vacio', nombre: 'Vacío' }], [{ ...resumen, veredicto: 'RUNNING' }]);
    expect(u.ejemplo).toBe(false);
    expect(u.galaxias.map(g => [g.id, g.runs.length, g.activa])).toEqual([['vacio', 0, false], ['weir', 1, true]]);
  });
  test('no inventa modelo, extensiones ni salida sin recibos', () => {
    const r = adaptarRun(resumen);
    expect(r.agentes.map(a => a.id)).toEqual(['claude-0', 'codex-1', 'claude-2']);
    expect(r.agentes.every(a => a.modelo === null && a.esfuerzo === null && a.tokens === null && a.lunas.length === 0 && a.salida === '')).toBe(true);
  });
  test('separa la evidencia de orquestación y auditoría del mismo proveedor', () => {
    const r = adaptarRun(resumen, {
      recibos: [
        { agente: 'claude', rol: 'supervisor', fase: 'planning', exit_code: 0, tokens: { total_tokens: 10 }, cola_salida: 'plan' },
        { agente: 'claude', rol: 'auditor', fase: 'audit', exit_code: 1, tokens: { total_tokens: 20 }, cola_salida: 'auditoría' },
      ],
      eventos: [{ id: 7, tipo: 'provider_started', agente: 'codex', rol: 'implementer', en: '2026-11-10', resumen: 'Implementando' }],
      ciclos: [{ candidato: { archivos: [{ agent: 'codex', path: 'src/a.rs' }, { agent: 'codex', path: 'src/a.rs' }] } }],
    });
    expect(r.agentes[0].tokens).toBe(10);
    expect(r.agentes[0].salida).not.toContain('auditoría');
    expect(r.agentes[2].tokens).toBe(20);
    expect(r.agentes[2].estado).toBe('fallido');
    expect(r.agentes[1].estado).toBe('activo');
    expect(r.agentes[1].salida).toContain('Implementando');
    expect(r.agentes[1].archivos).toEqual(['src/a.rs']);
    expect(r.fases[0]).toMatchObject({ id: '7', numero: 1, rol: 'implementer', estado: 'activo' });
  });
  test('clasifica los eventos reales sin aprobar implícitamente una misión', () => {
    expect(estadoEvento({ tipo: 'preflight_passed' })).toBe('verificado');
    expect(estadoEvento({ tipo: 'supervisor_plan_approved' })).toBe('verificado');
    expect(estadoEvento({ tipo: 'mission_finished' }, 'fallido')).toBe('fallido');
    expect(estadoEvento({ tipo: 'repair_started' })).toBe('reparando');
    expect(estadoEvento({ tipo: 'provider_failed' })).toBe('fallido');
    expect(estado('DESCONOCIDO')).toBe('pendiente');
    expect(estado('constructor')).toBe('pendiente');
    expect(estado('REPAIR')).toBe('reparando');
    expect(estado('CANCELLED')).toBe('cancelado');
    expect(estadoEvento({ tipo: 'mission_cancelled' })).toBe('cancelado');
    expect(estadoEvento({ tipo: 'scope_blocked' })).toBe('bloqueado');
  });
  test('acota el historial terminal que recibe xterm', () => {
    const r = adaptarRun(resumen, { recibos: [{ agente: 'codex', rol: 'implementer', cola_salida: 'x'.repeat(200_000), exit_code: 0 }] });
    expect(r.agentes[1].salida.length).toBe(128_000);
  });
});

test('navegación semántica: cuatro niveles y regreso sin selección obsoleta', () => {
  expect(navegar(inicio(), 'agente', 'a')).toEqual(inicio());
  const g = navegar(inicio(), 'galaxia', 'weir');
  const r = navegar(g, 'sistema', 'run');
  const a = navegar(r, 'agente', 'codex');
  expect([inicio(), g, r, a].map(nivelActual)).toEqual(['universo', 'galaxia', 'sistema', 'agente']);
  expect(navegar(a, 'galaxia', 'otro')).toEqual({ galaxia: 'otro', run: null, agente: null });
  expect(navegar(a, 'universo')).toEqual(inicio());
});

test('terminal: elimina controles ANSI, hipervínculos y secuencias de escritura', () => {
  expect(textoSeguro('\x1b[31mError\x1b[0m\n\x1b]8;;https://example.com\x07enlace\x1b]8;;\x07\x00')).toBe('Error\nenlace');
  expect(textoSeguro('\x9b31m\x9dtexto')).toBe('31mtexto');
});

test('200 galaxias de desarrollo mantienen identidades y ejemplos explícitos', async () => {
  const locationAnterior = globalThis.location;
  globalThis.location = { search: '?ejemplo&stress=200' };
  try {
    const u = await adaptadorEjemplo.universo();
    expect(u.ejemplo).toBe(true);
    expect(u.galaxias).toHaveLength(200);
    expect(new Set(u.galaxias.map(g => g.id)).size).toBe(200);
    expect(u.galaxias.every(g => g.runs.every(r => r.proyectoId === g.id))).toBe(true);
    expect((await adaptadorEjemplo.run('FS3')).estado).toBe('verificado');
    expect((await adaptadorEjemplo.run('FS4')).estado).toBe('fallido');
    expect((await adaptadorEjemplo.run('FS3')).agentes.flatMap(a => a.lunas).every(l => l.ejemplo)).toBe(true);
    await expect(adaptadorEjemplo.run('inexistente')).rejects.toThrow();
  } finally {
    if (locationAnterior === undefined) delete globalThis.location;
    else globalThis.location = locationAnterior;
  }
});
