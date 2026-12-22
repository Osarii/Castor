import { expect, test } from 'bun:test';
import { authFde } from '$lib/estado/authEscritorio.svelte';
import { memoriaHoy } from './memoriaHoy';

test('recuerda la última lectura y no la muestra a otra cuenta', () => {
  const previo = authFde.usuario;
  const usuario = (id: string) => ({ id }) as typeof authFde.usuario;
  try {
    const memoria = memoriaHoy<number>();
    authFde.usuario = usuario('a');
    expect(memoria.leer()).toBeUndefined();
    memoria.guardar(1);
    memoria.guardar(2);
    expect(memoria.leer()).toBe(2);
    authFde.usuario = usuario('b');
    expect(memoria.leer()).toBeUndefined();
  } finally { authFde.usuario = previo; }
});
