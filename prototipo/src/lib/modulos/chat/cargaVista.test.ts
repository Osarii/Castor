import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';
// El mismo contrato de propiedades que ejecuta el componente compilado, sin DOM.
// @ts-expect-error Svelte no publica tipos de su API interna.
import { prop } from 'svelte/internal/client';
import { cargarVistaChat } from './cargaVista';

Object.defineProperty(globalThis, '$state', {
  configurable: true,
  writable: true,
  value: Object.assign((valor: unknown) => valor, { snapshot: (valor: unknown) => valor }),
});
const { asegurarBorrador, chats } = await import('$lib/estado/chats.svelte');

test('el primer chat no enlaza undefined y conserva los borradores por tarea', () => {
  chats.borradores = {};
  const enlazar = (clave: string) => prop({
    get borrador() { return chats.borradores[clave]; },
    set borrador(valor: string) { chats.borradores[clave] = valor; },
  }, 'borrador', 2 | 4 | 8, '');
  expect(() => enlazar('sin-inicializar')).toThrow('props_invalid_value');
  const a = asegurarBorrador('proyecto', 'tarea-a');
  expect(() => enlazar(a)).not.toThrow();
  expect(enlazar(a)()).toBe('');
  chats.borradores[a] = 'Mi mensaje sin enviar';
  expect(asegurarBorrador('proyecto', 'tarea-a')).toBe(a);
  expect(enlazar(a)()).toBe('Mi mensaje sin enviar');
  expect(chats.borradores[asegurarBorrador('proyecto', 'tarea-b')]).toBe('');
});

test('la importación resuelve, propaga el error y admite otro intento', async () => {
  const modulo: Awaited<ReturnType<typeof cargarVistaChat>> = { default: () => ({}) };
  expect(await cargarVistaChat(async () => modulo)).toBe(modulo);
  await expect(cargarVistaChat(async () => { throw new Error('No se pudo cargar el módulo'); })).rejects.toThrow('módulo');
  expect(await cargarVistaChat(async () => modulo)).toBe(modulo);
});

test('una importación sin resolver termina con error y no acepta una respuesta tardía', async () => {
  let resolver!: (modulo: Awaited<ReturnType<typeof cargarVistaChat>>) => void;
  const pendiente = new Promise<Awaited<ReturnType<typeof cargarVistaChat>>>((resolve) => resolver = resolve);
  await expect(cargarVistaChat(() => pendiente, 5)).rejects.toThrow('tardó demasiado');
  resolver({ default: () => ({}) });
});

test('la vista inicializa antes del enlace y captura errores de montaje con Reintentar', async () => {
  const vista = await Bun.file(new URL('./VistaChat.svelte', import.meta.url)).text();
  expect(vista).toContain("untrack(() => asegurarBorrador(nav.proyecto ?? '', nav.tarea))");
  const chat = await Bun.file(new URL('./ChatTarea.svelte', import.meta.url)).text();
  expect(chat).toContain('<div role="status">');
  expect(chat).toContain('class="esqueleto" aria-hidden="true"');
  expect(chat).toContain('<svelte:boundary>');
  expect(chat).toContain('{#snippet failed(error, reset)}');
  expect(chat).toContain('onclick={reset}>Reintentar');
  expect(chat).toContain('onclick={() => carga = cargarVistaChat()}>Reintentar');
  expect(() => compile(chat, { generate: 'client' })).not.toThrow();
});

test('Siguiente paso solo se oculta en Chat cuando se monta la tarjeta de aprobación', async () => {
  const contenido = await Bun.file(new URL('../../shell/ContenidoVentana.svelte', import.meta.url)).text();
  const tarjeta = await Bun.file(new URL('../../shell/TarjetaAprobacion.svelte', import.meta.url)).text();
  expect(tarjeta).toContain('class="aprobacion"');
  expect(contenido).toContain(`class:chat={nav.pestana === 'chat'}`);
  const { css } = compile(contenido, { generate: 'client' });
  expect(css?.code).toMatch(/\.app-content[^\s]*:has\(\.aprobacion\)\s*\+\s*\.app-next\.chat[^\s]*\s*\{\s*display:\s*none/);
});
