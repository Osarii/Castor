import { expect, test } from 'bun:test';
import { ipCliente, leerObjetoJson, limitarIntentos } from './limites';

const url = 'https://api.example';

test('cuenta intentos desde el inicio y recupera espacio al vencer la ventana', () => {
  const admitir = limitarIntentos(2, 1000, 2);
  expect(admitir('uno', 0)).toBe(true);
  expect(admitir('uno', 0)).toBe(true);
  expect(admitir('uno', 0)).toBe(false);
  expect(admitir('dos', 100)).toBe(true);
  expect(admitir('tres', 999)).toBe(true);
  expect(admitir('tres', 1000)).toBe(true);
  expect(admitir('dos', 1000)).toBe(true);
  expect(admitir('dos', 1000)).toBe(false);
});

test('usa un grupo común para valores que no representan una IP', () => {
  expect(ipCliente(new Request(url, { headers: { 'x-forwarded-for': 'sin-ip' } }))).toBe('desconocida');
  expect(ipCliente(new Request(url, { headers: { 'x-forwarded-for': '192.0.2.1, 192.0.2.2' } }))).toBe('192.0.2.2');
  expect(ipCliente(new Request(url, { headers: { 'x-forwarded-for': '2001:DB8::1' } }))).toBe('2001:db8::1');
  expect(ipCliente(new Request(url, { headers: { 'x-real-ip': '192.0.2.1' } }))).toBe('desconocida');
  const admitir = limitarIntentos(1, 1000);
  for (const prefijo of ['192.0.2.1', '192.0.2.2']) {
    const ip = ipCliente(new Request(url, { headers: { 'x-forwarded-for': `${prefijo}, 192.0.2.3` } }));
    expect(admitir(ip, 0)).toBe(prefijo === '192.0.2.1');
  }
});

test('aplica el límite real de bytes sin depender de Content-Length', async () => {
  const bytes = new TextEncoder().encode('{"nombre":"José"}');
  const enviar = (largo?: string) => new Request(url, {
    method: 'POST',
    headers: largo === undefined ? {} : { 'Content-Length': largo },
    body: new ReadableStream({
      start(control) {
        control.enqueue(bytes.slice(0, bytes.length - 3));
        control.enqueue(bytes.slice(bytes.length - 3));
        control.close();
      },
    }),
  });
  expect(await leerObjetoJson(enviar(), bytes.length)).toEqual({ datos: { nombre: 'José' } });
  expect(await leerObjetoJson(enviar('1'), bytes.length - 1)).toEqual({ estado: 413 });
  expect(await leerObjetoJson(enviar('500'), bytes.length)).toEqual({ estado: 413 });
});

test('rechaza JSON inválido o que no sea un objeto', async () => {
  for (const body of ['[1]', 'null', '{', '42', new Uint8Array([0xff])]) {
    expect(await leerObjetoJson(new Request(url, { method: 'POST', body }), 32)).toEqual({ estado: 400 });
  }
});
