import { describe, expect, test } from 'bun:test';
import { CLAVE_AVANCE_PLAN, guardarAvance, leerAvance, olvidarAvance, type AvancePlan } from './avancePlanModelo';

function almacen() {
  const datos = new Map<string, string>();
  return { getItem: (k: string) => datos.get(k) ?? null, setItem: (k: string, v: string) => void datos.set(k, v) };
}

const avance: AvancePlan = {
  respuestasNegocio: { nombre_negocio: 'Vlog' }, pregunta: '', planificado: 'plan', planificadoStack: '[]',
  avisoDecisiones: '', error: 'No se pudieron instalar',
  fases: [{ id: '1', titulo: 'Base', area: 'otro', detalle: '', archivos: ['src/a.ts'] }],
};

describe('avance del plan', () => {
  test('se recupera para el mismo proyecto y pedido', () => {
    const a = almacen();
    guardarAvance('/repo', 'pedido', avance, a);
    expect(leerAvance('/repo', 'pedido', a)).toEqual(avance);
    expect(leerAvance('/otro', 'pedido', a)).toBeUndefined();
    expect(leerAvance('/repo', 'otro pedido', a)).toBeUndefined();
  });

  test('se olvida al descartar y se ignora si está dañado', () => {
    const a = almacen();
    guardarAvance('/repo', 'pedido', avance, a);
    olvidarAvance('/repo', 'pedido', a);
    expect(leerAvance('/repo', 'pedido', a)).toBeUndefined();
    a.setItem(CLAVE_AVANCE_PLAN, '{roto');
    expect(leerAvance('/repo', 'pedido', a)).toBeUndefined();
  });

  test('conserva como mucho cinco pedidos, los más recientes', () => {
    const a = almacen();
    for (let i = 0; i < 7; i++) guardarAvance('/repo', `p${i}`, avance, a);
    expect(leerAvance('/repo', 'p0', a)).toBeUndefined();
    expect(leerAvance('/repo', 'p6', a)).toEqual(avance);
  });
});
