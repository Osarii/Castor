import { expect, test } from 'bun:test';
import { crearCiclo } from './ciclo';

test('agrupa una ráfaga de posiciones y conserva la última ocultación', async () => {
  const llamadas: unknown[] = [];
  let terminar!: () => void;
  const ciclo = crearCiclo(async (accion, datos) => {
    llamadas.push([accion, datos]);
    if (accion === 'navigate') await new Promise<void>(r => terminar = r);
  });
  const navegacion = ciclo.enviar('navigate');
  await Promise.resolve();
  for (let x = 0; x < 100; x++) void ciclo.colocar({ visible: true, x });
  const ocultar = ciclo.colocar({ visible: false });
  terminar();
  await navegacion; await ocultar;
  expect(llamadas).toEqual([['navigate', {}], ['layout', { visible: false }]]);
});

test('una actualización durante el IPC deja solo una posición pendiente', async () => {
  const llamadas: unknown[] = [];
  let terminar!: () => void;
  const ciclo = crearCiclo(async (_, datos) => {
    llamadas.push(datos);
    if (llamadas.length === 1) await new Promise<void>(r => terminar = r);
  });
  const primera = ciclo.colocar({ x: 1 });
  await Promise.resolve();
  void ciclo.colocar({ x: 2 });
  const ultima = ciclo.colocar({ x: 3 });
  terminar(); await primera; await ultima;
  expect(llamadas).toEqual([{ x: 1 }, { x: 3 }]);
});

test('cerrar descarta geometría y acciones pendientes sin reabrir la sesión', async () => {
  const llamadas: string[] = [];
  const ciclo = crearCiclo(async accion => { llamadas.push(accion); });
  const navegar = ciclo.enviar('navigate');
  const rechazo = navegar.catch(e => e);
  const posicion = ciclo.colocar({ visible: true });
  await ciclo.cerrar(); await posicion;
  expect((await rechazo).message).toBe('Navegador cerrado');
  expect(llamadas).toEqual(['close']);
});

test('un fallo no bloquea la ocultación siguiente', async () => {
  const ciclo = crearCiclo(async (_, datos) => {
    if (datos.visible) throw new Error('fallo nativo');
    return 'oculta';
  });
  await expect(ciclo.colocar({ visible: true })).rejects.toThrow('fallo nativo');
  await ciclo.colocar({ visible: false });
  expect(await ciclo.enviar('poll')).toBe('oculta');
});
