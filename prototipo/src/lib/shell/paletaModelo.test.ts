import { describe, expect, test } from 'bun:test';
import registro from './comandosEscritorio.json';
import { gruposNavegacion, opcionesGuardables, pestanaRecordada } from './navegacionModelo';
import { agruparPorSeccion, buscarPaleta, destinoComando, destinosUnicos, iconoComando, seccionMenu, sugerenciasPaleta,
  teclasAtajo, type EntradaPaleta, type SeccionPaleta } from './paletaModelo';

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

describe('destinos y resultados del Buscador', () => {
  const irA = 'Ir a' as const;
  const vistas = gruposNavegacion.flatMap(grupo => {
    const destino = grupo.id === 'proyectos' ? 'lista-proyectos' : pestanaRecordada(grupo.id, { herramientas: 'apps', automatizar: 'agentes' });
    return [
      { id: `g-${grupo.id}`, destino, titulo: grupo.titulo, seccion: irA },
      ...opcionesGuardables(grupo).map(o => ({
        id: `s-${o.id}`, destino: o.id, titulo: o.titulo, detalle: grupo.titulo, alias: o.alias ? [o.alias] : [],
        seccion: irA,
      })),
    ];
  });
  const comandos = registro.map(([menu, id, titulo, tecla]) => ({
    id: `escritorio-${id}`, destino: destinoComando(id), titulo, tecla: tecla || undefined, seccion: seccionMenu(menu),
  }));
  const unicas = destinosUnicos<EntradaPaleta>([...vistas, ...comandos]);
  const encontrar = (consulta: string) => buscarPaleta(unicas, consulta).flatMap(g => g.filas);

  for (const [consulta, alias, tecla] of [
    ['hoy', 'tablero', 'CmdOrCtrl+1'],
    ['apps', 'herramientas', undefined],
    ['agentes', 'automatizar', 'CmdOrCtrl+4'],
    ['notas', 'notas rápidas', undefined],
  ] as const) {
    test(`${consulta} aparece una vez y conserva sus alias y atajo`, () => {
      const coincidencias = encontrar(consulta).filter(o => o.destino === consulta);
      expect(coincidencias).toHaveLength(1);
      expect(coincidencias[0].tecla).toBe(tecla);
      expect(encontrar(alias).filter(o => o.destino === consulta)).toHaveLength(1);
    });
  }

  test('distingue destinos de nombre compartido y reúne las entradas que abren la misma vista', () => {
    expect(encontrar('agentes').map(o => o.destino)).toContain('ajustes-agentes');
    expect(encontrar('mostrar proyectos en lista').map(o => o.destino)).toEqual(['lista-proyectos']);
    expect(encontrar('proyectos').filter(o => o.destino === 'lista-proyectos').map(o => o.tecla)).toEqual(['CmdOrCtrl+3']);
  });

  test('elige el prefijo primero y luego agrupa los demás por tipo, ordenados por coincidencia', () => {
    const filas = [
      { id: 'a', titulo: 'Anotaciones', seccion: 'Tareas' as const },
      { id: 'b', titulo: 'Leer notas', seccion: 'Tareas' as const },
      { id: 'c', titulo: 'Notas de campo', seccion: 'Proyectos' as const },
      { id: 'd', titulo: 'Informe', detalle: 'Borrador con notas', seccion: 'Tareas' as const },
      { id: 'e', titulo: 'Alertas', seccion: irA },
      { id: 'f', titulo: 'Anotaciones de uso', seccion: irA },
    ];
    expect(buscarPaleta(filas, ' NÓTA ').map(g => [g.titulo, g.filas.map(o => o.id)])).toEqual([
      ['Mejor resultado', ['c']], ['Tareas', ['b', 'd', 'a']], ['Ir a', ['f']],
    ]);
    expect(buscarPaleta(filas, 'sin coincidencia')).toEqual([]);
  });

  test('conserva los resultados del catálogo que coinciden por descripción', () => {
    const skill = { id: 'skill', titulo: 'Mermaid', seccion: 'Skills' as const };
    const local = { id: 'proyecto', titulo: 'Diagramas', seccion: 'Proyectos' as const };
    expect(buscarPaleta<EntradaPaleta>([local], 'diagramas', [skill, skill]).map(g => g.filas.map(o => o.id))).toEqual([['proyecto'], ['skill']]);
  });

  test('limita y ordena las sugerencias, sin repetir una tarea reciente que necesita atención', () => {
    const filas = Array.from({ length: 12 }, (_, i) => ({ id: String(i), titulo: `Fila ${i}`, seccion: irA }));
    expect(sugerenciasPaleta(filas.slice(0, 3), filas.slice(0, 6), filas.slice(6, 9), filas.slice(8)).map(g => [
      g.titulo, g.filas.map(o => o.id),
    ])).toEqual([
      ['Te necesita', ['0', '1']], ['Recientes', ['2', '3', '4']], ['Acciones', ['6', '7']], ['Ir a', ['8', '9', '10', '11']],
    ]);
  });
});
