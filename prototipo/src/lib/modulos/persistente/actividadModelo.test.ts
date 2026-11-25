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
  resumenActividadLocal,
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

  test('convierte pasos salida y fin emitidos por el motor en macOS', () => {
    const salida = convertirPasoActividad({
      id: '0',
      tipo: 'salida',
      titulo: 'codex · implementer',
      fallo: false,
      en_curso: true,
      cuerpo_tipo: 'texto',
      cuerpo: 'Ejecutando pruebas unitarias\nsegunda línea',
    });
    expect(salida.tipo).toBe('salida');
    expect(salida.subtitulo).toBe('Ejecutando pruebas unitarias');
    expect(salida.fallo).toBe(false);

    const finError = convertirPasoActividad({
      id: '1',
      tipo: 'fin',
      titulo: 'codex · implementer',
      fallo: false,
      en_curso: false,
      codigo_salida: 1,
    });
    expect(finError.tipo).toBe('fin');
    expect(finError.fallo).toBe(true);
    expect(finError.subtitulo).toBe('código 1');
  });

  test('fusiona pasos por id sin duplicar', () => {
    const a = [{ id: '1', tipo: 'salida', titulo: 'a', enCurso: true }];
    const b = [
      { id: '1', tipo: 'salida', titulo: 'a', enCurso: false },
      { id: '2', tipo: 'fin', titulo: 'b', enCurso: false },
    ];
    const res = fusionarPasosActividad(a, b);
    expect(res).toHaveLength(2);
    expect(res[0].enCurso).toBe(false);
    expect(res[1].id).toBe('2');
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

  test('calcula diff local de prompt y resumen legible', () => {
    const diff = diffLineasLocal('uno\ndos', 'uno\ntres');
    expect(diff.map((l) => l.tipo)).toEqual(['igual', 'quitada', 'agregada']);
    expect(
      resumenActividadLocal([
        { id: '1', tipo: 'salida', titulo: 'codex' },
        { id: '2', tipo: 'exec', titulo: 'bun test' },
      ]),
    ).toBe('1 comando · 1 línea de salida');
  });
});
