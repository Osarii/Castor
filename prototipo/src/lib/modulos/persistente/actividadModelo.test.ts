import { describe, expect, test } from 'bun:test';
import { convertirPasoActividad } from '$lib/servicios/vistaFases';
import {
  MAX_FALLOS_SONDEO,
  calcularChurnLocal,
  diffLineasLocal,
  extraerArchivosCambiados,
  extraerLineasDiffDeTexto,
  fusionarPasosActividad,
  obtenerDiffDeRuta,
  registrarFalloSondeo,
} from './actividadModelo';

describe('actividad en vivo: sondeo y conversión', () => {
  test('detiene el sondeo al alcanzar MAX_FALLOS_SONDEO consecutivos', () => {
    let fallos = 0;
    for (let i = 1; i < MAX_FALLOS_SONDEO; i += 1) {
      const res = registrarFalloSondeo(fallos);
      expect(res.detener).toBe(false);
      fallos = res.fallosConsecutivos;
    }
    const final = registrarFalloSondeo(fallos);
    expect(final.fallosConsecutivos).toBe(MAX_FALLOS_SONDEO);
    expect(final.detener).toBe(true);
  });

  test('convierte y fusiona diffs por id sin duplicar', () => {
    const diff = convertirPasoActividad({
      id: '1', tipo: 'archivo', titulo: 'codex · ejecutor', ruta: 'src/app.ts',
      fallo: false, en_curso: true, cuerpo_tipo: 'diff', cuerpo: '+uno',
    });
    const res = fusionarPasosActividad([diff], [{ ...diff, cuerpo: '+dos' }, { ...diff, id: '2' }]);
    expect(res).toEqual([
      { id: '1', tipo: 'archivo', ruta: 'src/app.ts', cuerpoTipo: 'diff', cuerpo: '+dos' },
      { ...diff, id: '2' },
    ]);
  });

  test('extrae archivos cambiados, churn y diff por ruta desde pasos en vivo', () => {
    const pasos = [
      {
        id: 'p1',
        tipo: 'edit',
        titulo: 'Editar módulo',
        ruta: 'src/app.ts',
        cuerpoTipo: 'diff' as const,
        cuerpo: '@@ -1,2 +1,3 @@\n linea igual\n-vieja\n+nueva 1\n+nueva 2',
      },
      {
        id: 'p2',
        tipo: 'salida',
        titulo: 'codex · implementer',
        cuerpo: 'ok',
      },
    ];
    const archivos = extraerArchivosCambiados(pasos);
    expect(archivos).toHaveLength(1);
    expect(archivos[0].ruta).toBe('src/app.ts');
    expect(archivos[0].agregadas).toBe(2);
    expect(archivos[0].borradas).toBe(1);
    expect(archivos[0].churn).toEqual(calcularChurnLocal(2, 1));

    const diff = obtenerDiffDeRuta(pasos, 'src/app.ts');
    expect(diff.map((l) => l.tipo)).toEqual(['igual', 'quitada', 'agregada', 'agregada']);
    expect(extraerLineasDiffDeTexto('+uno\n-dos')).toHaveLength(2);
  });

  test('calcula diff local de prompt', () => {
    const diff = diffLineasLocal('uno\ndos', 'uno\ntres');
    expect(diff.map((l) => l.tipo)).toEqual(['igual', 'quitada', 'agregada']);
  });
});
