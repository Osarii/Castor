import { expect, test } from 'bun:test';
import { abrirEnNavegadorIntegrado, navegarRecorrido, rutaNavegable, seccionesResumen, textoCierre, textoPaso, type CierreProyecto } from './recorridoModelo';

test('navega el recorrido y conserva los límites', () => {
  expect(navegarRecorrido(0, 8, -1)).toEqual({ actual: 0, anterior: false, siguiente: true, indicador: '1 de 8' });
  expect(navegarRecorrido(1, 8, 1).indicador).toBe('3 de 8');
  expect(navegarRecorrido(7, 8, 1)).toEqual({ actual: 7, anterior: true, siguiente: false, indicador: '8 de 8' });
  expect(navegarRecorrido(0, 0).indicador).toBe('');
});

test('muestra progreso, cuota y resultados sin confundir fallido con omitido', () => {
  const cierre: CierreProyecto = { estado: 'recorrido', paso: 3, total: 8, web: true, pasos: [], resumen: null, error: null, espera: null };
  expect(textoCierre(cierre)).toBe('Recorriendo la web: paso 3 de 8');
  expect(textoCierre({ ...cierre, estado: 'espera_cuota', espera: 'Esperando cuota de Claude' })).toContain('Esperando cuota');
  expect(textoCierre(null)).toBe('Preparando el resumen…');
  expect(['funciono', 'fallido', 'no_ejecutado'].map(s => textoPaso(s as Parameters<typeof textoPaso>[0])))
    .toEqual(['Funcionó', 'Fallido', 'No ejecutado']);
  expect(seccionesResumen('# Proyecto\n\n## Cómo correrlo\n\nbun run dev')).toEqual([{ titulo: 'Cómo correrlo', cuerpo: 'bun run dev' }]);
});

test('«Abrir la web» y «Abrir este paso» navegan al navegador integrado en modo Diseño', async () => {
  expect(rutaNavegable('/')).toBe(true);
  expect(rutaNavegable('/ajustes?tab=red')).toBe(true);
  expect(rutaNavegable('//externo.example')).toBe(false);
  expect(rutaNavegable('https://externo.example')).toBe(false);

  const llamadasPreparar: Array<[string, number | undefined]> = [];
  const destinosDiseno: Array<[string, string]> = [];
  let visorCerrado = 0;

  const preparar = async (id: string, paso?: number) => {
    llamadasPreparar.push([id, paso]);
    return paso === undefined ? 'http://127.0.0.1:4123/' : `http://127.0.0.1:4123/paso-${paso}`;
  };
  const abrirDiseno = (proyectoId: string, url: string) => {
    destinosDiseno.push([proyectoId, url]);
  };

  await abrirEnNavegadorIntegrado('obj-1', 'proy-1', {
    preparar,
    abrirDiseno,
    cerrarVisor: () => { visorCerrado += 1; },
  });
  await abrirEnNavegadorIntegrado('obj-1', 'proy-1', {
    paso: 2,
    preparar,
    abrirDiseno,
    cerrarVisor: () => { visorCerrado += 1; },
  });

  expect(llamadasPreparar).toEqual([['obj-1', undefined], ['obj-1', 2]]);
  expect(destinosDiseno).toEqual([
    ['proy-1', 'http://127.0.0.1:4123/'],
    ['proy-1', 'http://127.0.0.1:4123/paso-2'],
  ]);
  expect(visorCerrado).toBe(2);
});
