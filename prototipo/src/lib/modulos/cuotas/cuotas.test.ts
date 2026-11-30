import { get } from 'svelte/store';
import { ultimasCuotas } from './estado';
import { expect, test } from 'bun:test';
import { crearServicioCuotas } from './servicio';
import { ventanas, type Lectura } from './modelo';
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
  expect(ventanas({ ...lectura, datos: null, motivo: 'Sin identidad verificable' })[0].motivo).toBe('Sin identidad verificable');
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
  const antes = llamadas.length;
  await expect(servicio.consultar('codex', '../otra')).rejects.toThrow('inválido');
  expect(llamadas.length).toBe(antes);
});

test('ninguna consulta de cuotas se programa en el dock', async () => {
  const dock = await Bun.file(new URL('../../shell/UsoIa.svelte', import.meta.url)).text();
  expect(dock).not.toMatch(/setInterval|setTimeout|invoke|onMount|visibilitychange/);
  expect(dock).toContain("abrirPanel('cuotas')");
  expect(dock).toContain('class="titulo-isla">IA');
  expect(dock).toContain('class="anillo"');
  expect(dock).toContain('Math.round(valor)');
  expect(dock).toMatch(/\.resumen\{[^}]*flex-wrap:wrap/);
  expect(dock).not.toMatch(/\.resumen[^}]*display:none/);
});
