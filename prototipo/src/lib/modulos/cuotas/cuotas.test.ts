import { get } from 'svelte/store';
import { lecturasCuotas, ultimasCuotas } from './estado';
import { expect, test } from 'bun:test';
import { crearServicioCuotas } from './servicio';
import { fechaLectura, ventanas, type Lectura } from './modelo';
import type { invoke } from '@tauri-apps/api/core';

const lectura: Lectura = { proveedor: 'codex', cuenta: 'trabajo', recibidoEn: 1000, motivo: null,
  datos: { primary: { usedPercent: 20, windowDurationMins: 300, resetsAt: 123 }, secondary: { usedPercent: 100, windowDurationMins: 10080 } } };

test('restante real, cero, reinicio pasado y ventanas incompletas', () => {
  const [sesion, semana] = ventanas(lectura, 124000);
  expect(sesion.restante).toBe(80);
  expect(sesion.reinicioPasado).toBe(true);
  expect(semana.restante).toBe(0);
  expect(semana.reinicio).toBe('Sin dato');
  expect(ventanas(null).every(v => v.restante === null)).toBe(true);
  for (const invalido of [-1, 101, NaN, Infinity]) {
    expect(ventanas({ ...lectura, datos: { primary: { usedPercent: invalido, windowDurationMins: 300 } } })[0].restante).toBeNull();
  }
  expect(ventanas({ ...lectura, datos: { primary: { usedPercent: 20 } } })[0].restante).toBeNull();
  expect(ventanas({ ...lectura, datos: null, motivo: 'Sin identidad verificable' })[0].motivo).toBe('Cuota no disponible');
  expect(ventanas(null)[0].motivo).toBe('Sin consultar');
});

test('invoca la cuenta explícita y rechaza una respuesta cruzada', async () => {
  const llamadas: unknown[] = [];
  const servicio = crearServicioCuotas((async (comando, argumentos) => {
    llamadas.push([comando, argumentos]);
    return lectura;
  }) as typeof invoke);
  expect(await servicio.consultar('codex', 'trabajo')).toEqual(lectura);
  expect(get(ultimasCuotas).codex).toEqual(lectura);
  expect(llamadas).toEqual([['cuota_cuenta', { proveedor: 'codex', cuenta: 'trabajo' }]]);
  await expect(servicio.consultar('codex', 'otra')).rejects.toThrow('no corresponde');
  expect(get(lecturasCuotas)['codex:otra']).toBeUndefined();
  expect(get(ultimasCuotas).codex).toEqual(lectura);
  const antes = llamadas.length;
  await expect(servicio.consultar('codex', '../otra')).rejects.toThrow('inválido');
  expect(llamadas.length).toBe(antes);
});

test('conserva cada cuenta al reabrir y comparte la última lectura con la píldora', async () => {
  let respuesta = lectura;
  const servicio = crearServicioCuotas((async () => respuesta) as typeof invoke);
  await servicio.consultar('codex', 'trabajo');
  respuesta = { ...lectura, cuenta: 'personal', recibidoEn: 2000,
    datos: { primary: { usedPercent: 80, windowDurationMins: 10080 }, secondary: { usedPercent: 36, windowDurationMins: 300 } } };
  await servicio.consultar('codex', 'personal');
  const cuentas = get(lecturasCuotas);
  expect(cuentas['codex:trabajo']).toEqual(lectura);
  expect(cuentas['codex:personal']).toBe(get(ultimasCuotas).codex!);
  expect(ventanas(get(ultimasCuotas).codex)[0].usado).toBe(36);
  expect(ventanas(cuentas['codex:personal'])[0].usado).toBe(36);
  expect(fechaLectura(cuentas['codex:personal'])).toBe(fechaLectura(get(ultimasCuotas).codex));
  respuesta = { ...respuesta, datos: null, recibidoEn: null, motivo: 'No disponible' };
  await servicio.consultar('codex', 'personal');
  expect(ventanas(get(ultimasCuotas).codex)[0].usado).toBeNull();
  expect(get(lecturasCuotas)['codex:personal']).toBe(get(ultimasCuotas).codex!);
});

test('fecha recibida ausente, inválida o cero no se inventa', () => {
  expect(fechaLectura(null)).toBe('—');
  for (const recibidoEn of [null, -1, NaN, Infinity, 1e20]) {
    expect(fechaLectura({ ...lectura, recibidoEn })).toBe('—');
  }
  expect(fechaLectura({ ...lectura, recibidoEn: 0 })).toBe(new Date(0).toLocaleString('es-CR'));
});

test('la cuota en segundo plano reutiliza la lectura y se renueva al vencer', async () => {
  let ahora = 1000, llamadas = 0;
  const servicio = crearServicioCuotas((async () => ({ ...lectura, recibidoEn: ++llamadas })) as typeof invoke, () => ahora);
  await Promise.all([servicio.consultarEnSegundoPlano('codex', 'trabajo'), servicio.consultarEnSegundoPlano('codex', 'trabajo')]);
  ahora += 59_999;
  expect((await servicio.consultarEnSegundoPlano('codex', 'trabajo')).recibidoEn).toBe(1);
  ahora += 1;
  expect((await servicio.consultarEnSegundoPlano('codex', 'trabajo')).recibidoEn).toBe(2);
});
