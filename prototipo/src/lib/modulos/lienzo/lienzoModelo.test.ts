import { expect, test } from 'bun:test';
import {
  centroLienzo, curvaConexion, desplegarTarjetas, guardarPosiciones, leerPosiciones, rejillaProyectos, seguirPuntero, tarjetaFase, tarjetaProyecto, tipoConexion,
} from './lienzoModelo';

test('ordena 30 proyectos por fila y conserva la posición de los que se movieron', () => {
  const ids = Array.from({ length: 30 }, (_, i) => String(i));
  const guardadas = new Map([['1', { x: -50, y: 160 }]]);
  const rejilla = rejillaProyectos(ids, 720, guardadas);
  expect(rejilla.size).toBe(30);
  expect(rejilla.get('0')).toEqual({ x: 114, y: 54 });
  expect(rejilla.get('1')).toEqual(guardadas.get('1'));
  expect(rejilla.get('2')?.y).toBe(rejilla.get('0')?.y);
  expect(rejilla.get('3')?.y).toBeGreaterThan(rejilla.get('0')!.y);
  expect(rejillaProyectos(ids, 210, guardadas).get('2')?.x).toBe(114);
});

test('las ramas dejan libre el proyecto y evitan los bordes laterales incluso al desbordar abajo', () => {
  for (const vista of [{ ancho: 220, alto: 270 }, { ancho: 720, alto: 540 }, { ancho: 1000, alto: 720 }]) {
    const centro = centroLienzo(vista);
    const nodos = desplegarTarjetas(30, vista);
    expect(nodos).toHaveLength(30);
    expect(new Set(nodos.map(({ x, y }) => `${x}:${y}`)).size).toBe(30);
    for (const { x, y } of nodos) {
      expect(x - tarjetaFase.ancho / 2).toBeGreaterThanOrEqual(18);
      expect(x + tarjetaFase.ancho / 2).toBeLessThanOrEqual(vista.ancho - 18);
      expect(y - tarjetaFase.alto / 2).toBeGreaterThanOrEqual(18);
      expect(Math.abs(y - centro.y)).toBeGreaterThan((tarjetaFase.alto + tarjetaProyecto.alto) / 2);
    }
    expect(desplegarTarjetas(5, vista).slice(0, 3).every(p => p.y > 0)).toBe(true);
  }
});

test('recupera posiciones por ID e ignora entradas inválidas y almacenamiento inaccesible', () => {
  let contenido = '[]';
  const almacen = { getItem: () => contenido, setItem: (_: string, valor: string) => { contenido = valor; } };
  const posiciones = new Map([['__proto__', { x: 120, y: -40 }], ['b', { x: 180, y: 99 }]]);
  guardarPosiciones(posiciones, almacen);
  expect(leerPosiciones(almacen)).toEqual(posiciones);
  contenido = '[["a",{"x":0,"y":20}],["b",{"x":"99","y":0}],["c",null]]';
  expect([...leerPosiciones(almacen)]).toEqual([['a', { x: 0, y: 20 }]]);
  contenido = '{';
  expect(leerPosiciones(almacen).size).toBe(0);
  expect(() => guardarPosiciones(posiciones, { ...almacen, setItem() { throw Error('Sin almacenamiento'); } })).not.toThrow();
});

test('las conexiones reflejan el estado real y siguen la posición actual de origen', () => {
  const pendiente = { estado: 'pendiente', intentos: 0, revision_manual: false } as const;
  expect(tipoConexion(pendiente)).toBe('pendiente');
  expect(tipoConexion({ ...pendiente, revision_manual: true })).toBe('atencion');
  expect(tipoConexion({ ...pendiente, estado: 'esperando_aprobacion' })).toBe('atencion');
  expect(tipoConexion({ ...pendiente, estado: 'bloqueada' })).toBe('atencion');
  expect(tipoConexion({ ...pendiente, estado: 'fallida' })).toBe('error');
  expect(tipoConexion({ ...pendiente, estado: 'verificada' })).toBe('progreso');
  expect(tipoConexion({ ...pendiente, estado: 'en_curso' })).toBe('progreso');
  expect(curvaConexion({ x: 100, y: 150 }, { x: 180, y: 250 })).toBe('M 100 150 C 100 200 180 200 180 250');
  expect(curvaConexion({ x: 110, y: 160 }, { x: 180, y: 250 })).toBe('M 110 160 C 110 205 180 205 180 250');
});

test('el arrastre conserva el punto de agarre incluso con coordenadas negativas', () => {
  const origen = { x: 10, y: 50 }, inicio = { x: 440, y: 270 };
  expect(seguirPuntero(origen, inicio, inicio)).toEqual(origen);
  expect(seguirPuntero(origen, inicio, { x: 420, y: 300 })).toEqual({ x: -10, y: 80 });
});

test('el clic programático inspecciona un proyecto igual que un clic simple', async () => {
  const { alternaInspeccionProyecto } = await import('./lienzoModelo');
  expect(alternaInspeccionProyecto(0, false)).toBe(true);
  expect(alternaInspeccionProyecto(1, false)).toBe(true);
  expect(alternaInspeccionProyecto(2, false)).toBe(false);
  expect(alternaInspeccionProyecto(1, true)).toBe(false);
});
