import { expect, test } from 'bun:test';
import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { estabilizarHitos, limitarHitos, marcasVisibles, RegistroActividad, LIMITE_HITOS, LIMITE_MARCAS } from './actividadVisibleModelo';
import { agruparTrazaHumana, type HitoTraza } from './trazaHumanaModelo';
import { AcumuladorTraza } from './trazaModelo';

const archivo = (id: number, cuerpo = '+uno', ruta = 'a.ts'): PasoActividadRust => ({
  id: String(id), tipo: 'archivo', titulo: 'Reparación ' + id, ts: id * 1000,
  ruta, cuerpo_tipo: 'diff', cuerpo, fallo: false, en_curso: false,
});
const hito = (id: number, parentId?: string): HitoTraza => ({
  id: String(id), parentId, label: 'Cambio', start: id, end: id, kind: 'io', status: 'ok',
  archivos: [], registros: [], marcas: [],
});

test('agrupa parches completos idénticos entre reparaciones y conserva las ocurrencias', () => {
  const modelo = new RegistroActividad();
  const pasos = [archivo(1), archivo(2), archivo(3, '+dos'), archivo(4, '+uno', 'b.ts')];
  modelo.agregar(pasos.slice(0, 1));
  const previo = modelo.pagina().grupos[0];
  modelo.agregar(pasos.slice(1));
  const pagina = modelo.pagina();
  expect(pagina.total).toBe(3);
  expect(pagina.grupos[0].eventos).toEqual(pasos.slice(0, 2));
  expect(previo.eventos).toHaveLength(1);
  expect(pagina.grupos.flatMap(grupo => grupo.eventos).length).toBe(4);
});

test('no confunde parches con el mismo prefijo, fallos, rutas ni salidas de agentes', () => {
  const modelo = new RegistroActividad();
  modelo.agregar([archivo(1, 'x'.repeat(3000) + '+a'), archivo(2, 'x'.repeat(3000) + '+b'),
    { ...archivo(3), fallo: true }, archivo(4), { ...archivo(5), tipo: 'salida' }, { ...archivo(6), tipo: 'salida' }]);
  expect(modelo.pagina().total).toBe(6);
});

test('1 000 registros se paginan de 60 en 60 y se recuperan todos sin omisiones', () => {
  const modelo = new RegistroActividad();
  const pasos = Array.from({ length: 1000 }, (_, i) => archivo(i, '+' + i));
  for (const paso of pasos) modelo.agregar([paso]);
  let fin: number | undefined;
  const recuperados: PasoActividadRust[] = [];
  do {
    const pagina = modelo.pagina(fin);
    expect(pagina.grupos.length).toBeLessThanOrEqual(60);
    recuperados.unshift(...pagina.grupos.flatMap(grupo => grupo.eventos));
    fin = pagina.desde;
  } while (fin);
  expect(recuperados).toEqual(pasos);
  expect(new RegistroActividad().pagina()).toEqual({ grupos: [], desde: 0, hasta: 0, total: 0 });
});

test('el límite conserva padres y acota las marcas sin recortar las duraciones del modelo', () => {
  const padre = hito(0);
  const hijos = Array.from({ length: 1000 }, (_, i) => hito(i + 1, padre.id));
  const visibles = limitarHitos([padre, ...hijos]);
  expect(visibles).toHaveLength(LIMITE_HITOS + 1);
  expect(visibles[0]).toBe(padre);
  expect(visibles.at(-1)).toBe(hijos.at(-1));
  const grupo = { ...padre, marcas: hijos };
  expect(marcasVisibles(grupo)).toEqual(hijos.slice(-LIMITE_MARCAS));
  expect(grupo.marcas).toHaveLength(1000);
  expect(marcasVisibles(padre)).toEqual([padre]);
  expect(limitarHitos([])).toEqual([]);
});

test('conserva referencias de filas intactas y actualiza solo la fila modificada', () => {
  const anteriores = [hito(1), hito(2)];
  const nuevos = anteriores.map(fila => ({ ...fila, archivos: [], registros: [], marcas: [] }));
  nuevos[1].label = 'Cambió';
  const estables = estabilizarHitos(anteriores, nuevos);
  expect(estables[0]).toBe(anteriores[0]);
  expect(estables[1]).toBe(nuevos[1]);
});

test('1 000 eventos incrementales conservan la agrupación y las marcas recientes', () => {
  const modelo = new AcumuladorTraza();
  for (let i = 0; i < 1000; i++) modelo.agregar([{ ...archivo(i, '+' + i, i + '.ts'), titulo: 'codex · implementador' }]);
  const hitos = agruparTrazaHumana(modelo.instantanea(), true);
  const ediciones = hitos.find(hito => hito.id.endsWith(':edicion'))!;
  expect(ediciones.archivos).toHaveLength(1000);
  expect(ediciones.marcas).toHaveLength(1000);
  expect(marcasVisibles(ediciones)).toHaveLength(LIMITE_MARCAS);
});
