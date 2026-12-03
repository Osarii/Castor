import { expect, test } from 'bun:test';
import { crearGestorNotificaciones, validarNotificacion, type Notificacion } from './modelo';

function gestor() {
  let lista: Notificacion[] = [];
  return { leer: () => lista, api: crearGestorNotificaciones(() => lista, nueva => lista = nueva) };
}

test('admite las cuatro variantes, cierre manual y vaciado', () => {
  const g = gestor();
  const ids = (['exito', 'error', 'advertencia', 'informacion'] as const).map(tipo => g.api.notificar(tipo, `aviso ${tipo}`, 0));
  expect(g.leer().map(n => n.tipo)).toEqual(['exito', 'error', 'advertencia', 'informacion']);
  g.api.cerrar(ids[1]);
  expect(g.leer().some(n => n.id === ids[1])).toBe(false);
  g.api.limpiar();
  expect(g.leer()).toHaveLength(0);
});

test('cierra automáticamente y valida contenido y duración', async () => {
  const g = gestor();
  const id = g.api.notificar('informacion', 'se cierra pronto', 5);
  expect(g.leer().some(n => n.id === id)).toBe(true);
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(g.leer().some(n => n.id === id)).toBe(false);
  expect(() => validarNotificacion('otra', 'texto', 100)).toThrow();
  expect(() => validarNotificacion('error', '', 100)).toThrow();
  expect(() => validarNotificacion('error', 'texto', -1)).toThrow();
});

test('los componentes nuevos declaran variantes, estados, aria-live y movimiento reducido', async () => {
  const boton = await Bun.file(new URL('../botones/BotonNuevo.svelte', import.meta.url)).text();
  const centro = await Bun.file(new URL('./CentroNotificaciones.svelte', import.meta.url)).text();
  for (const variante of ['primario', 'secundario', 'peligro', 'fantasma']) expect(boton).toContain(`'${variante}'`);
  expect(boton).toContain('disabled={disabled || cargando}');
  expect(boton).toContain(':focus-visible');
  expect(centro).toContain('aria-live=');
  expect(centro).toContain('in:fly=');
  expect(centro).toContain('out:fade=');
  expect(centro).toContain('movimientoReducido()');
});
