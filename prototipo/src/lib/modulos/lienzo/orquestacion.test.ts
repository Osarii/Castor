import { describe, expect, test } from 'bun:test';
import { agentesDe, corridasDeProyecto, historialDe, ARISTAS, type Evidencia } from './orquestacion';

const base: Evidencia = {
  run_id: 'r1', project_id: 'proy-s1', mode: 'mission', status: 'VERIFIED', objective: 'Hacer dos módulos',
  changed_files: ['src/a.rs', 'src/b.rs'], provider_invocations: 4, audit_verdict: 'PASS', error: null,
  extra: { isolation: 'seatbelt', reason: 'OK', cycles: 1 },
  receipts: [
    { agent: 'claude', role: 'supervisor', executable: 'claude', exit_code: 0, termination: 'CONFIRMED' },
    { agent: 'codex', role: 'implementer', executable: 'codex', exit_code: 0, termination: 'CONFIRMED' },
    { agent: 'antigravity', role: 'implementer', executable: 'agy', exit_code: 0, termination: 'CONFIRMED' },
    { agent: 'claude', role: 'auditor', executable: 'claude', exit_code: 0, termination: 'CONFIRMED' },
  ],
};

describe('orquestación', () => {
  test('sin corridas: todos sin datos y sin recibos', () => {
    const ags = agentesDe(undefined);
    expect(ags).toHaveLength(6);
    expect(ags.every((a) => a.etiqueta.texto === 'sin corridas' && a.recibos.length === 0)).toBe(true);
  });

  test('corrida verificada: etiquetas derivadas de la evidencia', () => {
    const e = Object.fromEntries(agentesDe(base).map((a) => [a.id, a.etiqueta.texto]));
    expect(e).toMatchObject({ orquesta: 'plan listo', codex: 'hecho', agy: 'hecho', audita: 'aprobó', sandbox: 'pruebas OK', candidato: 'verificado' });
  });

  test('salida distinta de cero marca falla; más de un ciclo marca reparando', () => {
    const roto = { ...base, status: 'FAILED', receipts: base.receipts.map((r) => (r.agent === 'codex' ? { ...r, exit_code: 2 } : r)) };
    expect(agentesDe(roto).find((a) => a.id === 'codex')!.etiqueta.tono).toBe('error');
    const rep = { ...base, extra: { cycles: 2 } };
    expect(agentesDe(rep).find((a) => a.id === 'agy')!.etiqueta.texto).toBe('reparando');
  });

  test('corridas del proyecto por id o sesión', () => {
    const otra = { ...base, run_id: 'r2', project_id: 'otro' };
    expect(corridasDeProyecto([base, otra], { id: 'proy-s1' }).map((e) => e.run_id)).toEqual(['r1']);
    expect(corridasDeProyecto([base, otra], { id: 'x', sesion_id: 'otro' }).map((e) => e.run_id)).toEqual(['r2']);
    expect(corridasDeProyecto([], { id: 'x' })).toEqual([]);
  });

  test('historial por agente trae sus invocaciones reales', () => {
    const h = historialDe('codex', [base]);
    expect(h).toHaveLength(1);
    expect(h[0].invocaciones[0]).toMatchObject({ rol: 'Implementación', salida: 0, ok: true });
    expect(h[0].archivos).toEqual(['src/a.rs', 'src/b.rs']);
    expect(historialDe('audita', [base])[0].veredicto).toBe('PASS');
    expect(historialDe('codex', [])).toEqual([]);
  });

  test('las aristas conectan nodos existentes en orden', () => {
    expect(ARISTAS.map((a) => a.paso)).toEqual([1, 2, 3, 4, 5, 6, 7]);
  });
});
