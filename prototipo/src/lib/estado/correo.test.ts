import { expect, test } from 'bun:test';
import type { User } from '@supabase/supabase-js';
import { datosCorreo, errorCorreo, estadoCorreo, tomarAvisoCorreo, urlConfirmacionCorreo } from './correo';

test('estados del correo provienen de Auth y distinguen GitHub de un cambio confirmado', () => {
  const u = datosCorreo({ email:'git@ejemplo.com', new_email:'nuevo@ejemplo.com', email_confirmed_at:'2026-11-29',
    identities:[{ provider:'github', identity_data:{ email:'git@ejemplo.com', user_name:'persona' } }] } as unknown as User);
  expect(u.github).toBe('persona');
  expect(u.correo).toBe('git@ejemplo.com');
  expect(estadoCorreo(u)).toContain('pendiente');
  expect(estadoCorreo({ ...u, correoPendiente:'' })).toBe('Correo de GitHub · confirmado');
  expect(estadoCorreo({ ...u, correoPendiente:'', correo:'nuevo@ejemplo.com' })).toBe('Correo confirmado');
  expect(estadoCorreo({ correo:'' })).toBe('Sin correo vinculado');
  expect(estadoCorreo({ correo:'x@ejemplo.com' })).toBe('Correo sin confirmar');
  expect(datosCorreo({} as User).correoPendiente).toBe('');
});

test('permite omitir la página de confirmación para enviar con el retorno de Auth', () => {
  expect(urlConfirmacionCorreo('')).toBeUndefined();
  expect(urlConfirmacionCorreo('   ')).toBeUndefined();
});

test('si se configura un destino, exige HTTPS sin credenciales ni tokens', () => {
  expect(urlConfirmacionCorreo('https://correo.ejemplo.com/correo-confirmado.html')).toBe('https://correo.ejemplo.com/correo-confirmado.html');
  for (const url of ['no es una URL', 'http://localhost:3000', 'https://localhost/x', 'https://127.0.0.1/x', 'https://[::1]/x', 'javascript:alert(1)', 'https://u:p@ejemplo.com', 'https://ejemplo.com/?token=x', 'https://ejemplo.com/#token']) {
    expect(() => urlConfirmacionCorreo(url)).toThrow('no es válida');
  }
});

test('explica límites, destinatarios restringidos y errores sin exponer respuestas del servidor', () => {
  expect(errorCorreo({ status:429 })).toContain('límite');
  expect(errorCorreo({ code:'over_email_send_rate_limit' })).toContain('límite');
  expect(errorCorreo({ code:'email_address_not_authorized' })).toContain('SMTP');
  expect(errorCorreo({ code:'email_exists' })).toContain('otra cuenta');
  expect(errorCorreo({ status:500 })).toContain('conexión');
});

test('aviso una vez por cuenta e instalación, incluso si falla el almacenamiento', () => {
  const valores = new Map<string,string>();
  const almacenamiento = { getItem:(k:string) => valores.get(k) ?? null, setItem:(k:string,v:string) => { valores.set(k,v); } };
  expect(tomarAvisoCorreo('uno', almacenamiento)).toBe(true);
  expect(tomarAvisoCorreo('uno', almacenamiento)).toBe(false);
  valores.set('quimera-aviso-correo-v1:previo','1');
  expect(tomarAvisoCorreo('previo', almacenamiento)).toBe(false);
  const bloqueado = { getItem:() => { throw new Error('Bloqueado'); }, setItem:() => {} };
  expect(tomarAvisoCorreo('sin-storage', bloqueado)).toBe(true);
  expect(tomarAvisoCorreo('sin-storage', bloqueado)).toBe(false);
});
