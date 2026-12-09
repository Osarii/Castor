import { expect, test } from 'bun:test';
import {
  CLAVE_HISTORIAL_PEDIDOS,
  MAX_HISTORIAL_PEDIDOS,
  MAX_LARGO_PEDIDO,
  agregarPedidoAHistorial,
  buscarSugerenciaHistorial,
  claveDescarte,
  fantasmaRestante,
  fantasmaVisible,
  leerHistorialPedidos,
  registrarPedidoHistorial,
} from './campoSugerenciaModelo';

function crearAlmacenMemoria() {
  const datos = new Map<string, string>();
  return {
    getItem(clave: string) {
      return datos.get(clave) ?? null;
    },
    setItem(clave: string, valor: string) {
      datos.set(clave, valor);
    },
    removeItem(clave: string) {
      datos.delete(clave);
    },
  };
}

test('fantasmaRestante reduce el fantasma al escribir encima y lo limpia al divergir', () => {
  expect(fantasmaRestante('Crear', 'Crear', ' una app de notas')).toBe(' una app de notas');
  expect(fantasmaRestante('Crear una', 'Crear', ' una app de notas')).toBe(' app de notas');
  expect(fantasmaRestante('Crear una app de notas', 'Crear', ' una app de notas')).toBe('');
  expect(fantasmaRestante('Crear otro', 'Crear', ' una app de notas')).toBe('');
  expect(fantasmaRestante('Crea', 'Crear', ' una app de notas')).toBe('');
  expect(fantasmaRestante('Crear', 'Crear', undefined)).toBe('');
});

test('claveDescarte y fantasmaVisible respetan foco, IME, cursor, solo lectura y Esc', () => {
  const base = {
    fantasma: ' de finanzas',
    enfocado: true,
    deshabilitado: false,
    soloLectura: false,
    componiendo: false,
    cursorAlFinal: true,
    descartado: '',
    texto: 'Panel',
  };
  expect(fantasmaVisible(base)).toBe(' de finanzas');
  expect(fantasmaVisible({ ...base, enfocado: false })).toBe('');
  expect(fantasmaVisible({ ...base, deshabilitado: true })).toBe('');
  expect(fantasmaVisible({ ...base, soloLectura: true })).toBe('');
  expect(fantasmaVisible({ ...base, componiendo: true })).toBe('');
  expect(fantasmaVisible({ ...base, cursorAlFinal: false })).toBe('');

  const descarte = claveDescarte('Panel', ' de finanzas');
  expect(fantasmaVisible({ ...base, descartado: descarte })).toBe('');
  expect(fantasmaVisible({ ...base, texto: 'Panel ', fantasma: 'de finanzas', descartado: descarte })).toBe('de finanzas');
});

test('buscarSugerenciaHistorial exige al menos 4 caracteres y no distingue mayúsculas', () => {
  const historial = [
    'Crear una aplicación de inventario con SQLite',
    'Panel de métricas para campañas mensuales',
  ];
  expect(buscarSugerenciaHistorial('', historial)).toBeUndefined();
  expect(buscarSugerenciaHistorial('Cre', historial)).toBeUndefined();
  expect(buscarSugerenciaHistorial('    ', historial)).toBeUndefined();
  expect(buscarSugerenciaHistorial('crea', historial)).toBe('r una aplicación de inventario con SQLite');
  expect(buscarSugerenciaHistorial('PANEL DE ', historial)).toBe('métricas para campañas mensuales');
  expect(buscarSugerenciaHistorial('Crear una aplicación de inventario con SQLite', historial)).toBeUndefined();
  expect(buscarSugerenciaHistorial('Otro texto', historial)).toBeUndefined();
});

test('el historial guarda máximo 20 pedidos sin duplicados y recortados a 2000 caracteres', () => {
  const largo = 'a'.repeat(MAX_LARGO_PEDIDO + 250);
  const conLargo = agregarPedidoAHistorial([], `  ${largo}  `);
  expect(conLargo).toHaveLength(1);
  expect(conLargo[0]).toHaveLength(MAX_LARGO_PEDIDO);

  let lista: string[] = [];
  for (let i = 1; i <= MAX_HISTORIAL_PEDIDOS + 5; i += 1) {
    lista = agregarPedidoAHistorial(lista, `Pedido número ${i}`);
  }
  expect(lista).toHaveLength(MAX_HISTORIAL_PEDIDOS);
  expect(lista[0]).toBe('Pedido número 25');
  expect(lista[lista.length - 1]).toBe('Pedido número 6');

  const sinDuplicado = agregarPedidoAHistorial(lista, 'pedido número 20');
  expect(sinDuplicado).toHaveLength(MAX_HISTORIAL_PEDIDOS);
  expect(sinDuplicado[0]).toBe('pedido número 20');
  expect(sinDuplicado.filter((item) => item.toLocaleLowerCase() === 'pedido número 20')).toHaveLength(1);
});

test('leerHistorialPedidos y registrarPedidoHistorial persisten bajo quimera:historial-pedidos', () => {
  const almacen = crearAlmacenMemoria();
  expect(leerHistorialPedidos(almacen)).toEqual([]);

  registrarPedidoHistorial('Crear gestor de tareas locales', almacen);
  registrarPedidoHistorial('Panel de ventas con reportes CSV', almacen);

  expect(almacen.getItem(CLAVE_HISTORIAL_PEDIDOS)).not.toBeNull();
  expect(leerHistorialPedidos(almacen)).toEqual([
    'Panel de ventas con reportes CSV',
    'Crear gestor de tareas locales',
  ]);

  almacen.setItem(CLAVE_HISTORIAL_PEDIDOS, '{corrupto');
  expect(leerHistorialPedidos(almacen)).toEqual([]);
});
