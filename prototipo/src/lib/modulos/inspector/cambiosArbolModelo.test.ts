import { expect, test } from 'bun:test';
import { arbolCambios, marcaCambio } from './cambiosArbolModelo';

test('el árbol conserva rutas Borradas y separa generados y archivos nuevos', () => {
  const filas = [{ ruta: 'src/vistas/nueva.png', estado: '??', aviso: null },
    { ruta: 'src/anterior.ts', estado: ' D', aviso: null }, { ruta: 'bun.lock', estado: 'M ', aviso: null }];
  const { principales, generados } = arbolCambios(filas);
  const src = principales.carpetas.get('src')!;
  expect(src.archivos).toEqual([filas[1]]);
  expect(src.carpetas.get('vistas')?.archivos).toEqual([filas[0]]);
  expect(generados.archivos).toEqual([filas[2]]);
  expect(filas.map(fila => marcaCambio(fila.estado))).toEqual(['Nuevo', 'Borrado', 'Modificado']);
});
