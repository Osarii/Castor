import { describe, expect, test } from 'bun:test';
import registro from './comandosEscritorio.json';
import { agruparPorSeccion, iconoComando, seccionMenu, teclasAtajo, type SeccionPaleta } from './paletaModelo';

describe('paleta de comandos', () => {
  test('separa atajos del registro en teclas de Mac', () => {
    expect(teclasAtajo('CmdOrCtrl+Alt+D', true)).toEqual(['⌘', '⌥', 'D']);
    expect(teclasAtajo('CmdOrCtrl+Shift+2', true)).toEqual(['⌘', '⇧', '2']);
    expect(teclasAtajo('CmdOrCtrl+,', true)).toEqual(['⌘', ',']);
    expect(teclasAtajo('CmdOrCtrl+Enter', true)).toEqual(['⌘', '↩']);
  });

  test('usa nombres legibles fuera de Mac y acepta atajos ya escritos', () => {
    expect(teclasAtajo('CmdOrCtrl+Alt+0', false)).toEqual(['Ctrl', 'Alt', '0']);
    expect(teclasAtajo('⌘⇧A', true)).toEqual(['⌘', '⇧', 'A']);
    expect(teclasAtajo('', true)).toEqual([]);
    expect(teclasAtajo(undefined, true)).toEqual([]);
  });

  test('cada comando del registro cae en una sección conocida', () => {
    for (const [menu] of registro) expect(['Esta fase', 'Ir a', 'Ver', 'Acciones']).toContain(seccionMenu(menu));
    expect(seccionMenu('Fase')).toBe('Esta fase');
    expect(seccionMenu('Ventana')).toBe('Ir a');
  });

  test('los comandos del registro tienen ícono propio', () => {
    const sinIcono = registro.filter(([, id]) => iconoComando(id) === 'panel' && !['fuentes', 'panel-inspector'].includes(id));
    expect(sinIcono.map(([, id]) => id)).toEqual(['buscar', 'buscar-vista']);
  });

  test('agrupa por sección conservando el orden dentro de cada una', () => {
    const lista: { id: string; seccion: SeccionPaleta }[] = [
      { id: 'a', seccion: 'Acciones' }, { id: 'b', seccion: 'Ir a' }, { id: 'c', seccion: 'Acciones' },
      { id: 'd', seccion: 'Más' }, { id: 'e', seccion: 'Esta fase' }, { id: 'f', seccion: 'Ir a' },
    ];
    expect(agruparPorSeccion(lista).map(o => o.id)).toEqual(['e', 'b', 'f', 'a', 'c', 'd']);
  });
});
