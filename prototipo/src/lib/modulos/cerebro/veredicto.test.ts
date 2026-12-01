import { describe, expect, test } from 'bun:test';
import { agruparHallazgos, aprobacionVeredicto, titulosVeredicto, type Veredicto } from './veredicto';

describe('veredicto previo a integrar', () => {
  test('presenta el nivel del motor sin recalcularlo y agrupa por origen', () => {
    expect(titulosVeredicto).toEqual({ bien: 'Puedes traerlo', revisar: 'Revisa esto antes', rompe: 'No lo traigas' });
    const h = (origen: string, nivel: 'bien' | 'revisar' | 'rompe') => ({ origen, nivel, mensaje: 'Revisar cambio', archivo: null, linea: null });
    const hallazgos = [h('cerebro.impacto', 'revisar'), h('apps.consola', 'rompe'), h('cerebro.impacto', 'bien')];
    expect(agruparHallazgos(hallazgos)).toEqual([
      { origen: 'cerebro.impacto', hallazgos: [hallazgos[0], hallazgos[2]] },
      { origen: 'apps.consola', hallazgos: [hallazgos[1]] },
    ]);
    expect(agruparHallazgos([])).toEqual([]);
  });
  test('rompe requiere una aceptación distinta; la aprobación conserva la huella', () => {
    const i: Veredicto = { nivel: 'rompe', hallazgos: [], no_ejecutadas: [], base: 'a', candidato: 'b', destino: 'c', rama_destino: 'refs/heads/main', huella: 'vista' };
    expect(() => aprobacionVeredicto(i, false)).toThrow('por separado');
    expect(aprobacionVeredicto(i, true)).toEqual({ confirmado: true, aceptar_rompe: true, huella: 'vista' });
    expect(aprobacionVeredicto({ ...i, nivel: 'revisar' }, true).aceptar_rompe).toBe(false);
    expect(aprobacionVeredicto({ ...i, nivel: 'bien' }, false).confirmado).toBe(true);
  });
});
