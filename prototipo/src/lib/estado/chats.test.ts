import { beforeEach, describe, expect, test } from 'bun:test';
// @ts-expect-error Svelte no publica tipos de su API interna.
import { proxy } from 'svelte/internal/client';

{
  const s = ((val: unknown) => val) as unknown as {
    (val: unknown): unknown;
    snapshot: (val: unknown) => unknown;
  };
  s.snapshot = (val: unknown) => val;
  Object.defineProperty(globalThis, '$state', { configurable: true, writable: true, value: s });
}

const {
  MAX_MENSAJES_POR_PROYECTO,
  actualizarMensajeChat,
  agregarMensajeChat,
  asegurarConversacion,
  chats,
  guardarContextoLocal,
  obtenerContextoLocal,
  recargarChatsDesdeAlmacen,
  seleccionarChatProyecto,
  ultimoMensajeDe,
} = await import('./chats.svelte');

class MemoriaStorage implements Storage {
  private datos = new Map<string, string>();
  get length() {
    return this.datos.size;
  }
  clear() {
    this.datos.clear();
  }
  getItem(key: string) {
    return this.datos.get(key) ?? null;
  }
  key(index: number) {
    return Array.from(this.datos.keys())[index] ?? null;
  }
  removeItem(key: string) {
    this.datos.delete(key);
  }
  setItem(key: string, value: string) {
    this.datos.set(key, value);
  }
}

describe('estado de chats por proyecto', () => {
  beforeEach(() => {
    const store = new MemoriaStorage();
    (globalThis as unknown as { localStorage: Storage }).localStorage = store;
    chats.porProyecto = {};
    chats.contextos = {};
    chats.activoProyectoId = null;
  });

  test('serializa el estado reactivo sin perder texto ni acciones pendientes', () => {
    chats.porProyecto = proxy({});
    chats.contextos = proxy({});
    const accion = { intencion: 'cancelar' as const, objetivoId: 'objetivo', estado: 'pendiente' as const };
    const texto = 'Texto con tildes, "comillas" y\nsalto de línea';
    agregarMensajeChat('reactivo', { rol: 'usuario', texto, accionPendiente: accion });
    guardarContextoLocal('reactivo', { repo: '/repo', base_commit: 'abc', archivos_codigo: ['a.ts'], archivos_pruebas: ['a.test.ts'] });
    chats.porProyecto = {}; chats.contextos = {};
    recargarChatsDesdeAlmacen();
    expect(chats.porProyecto.reactivo.mensajes[0]).toMatchObject({ texto, accionPendiente: accion });
    expect(obtenerContextoLocal('reactivo').archivos_codigo).toEqual(['a.ts']);
  });

  test('crea conversación por proyecto, persiste mensajes y los recupera al recargar', () => {
    seleccionarChatProyecto('proy-ferreteria');
    expect(chats.activoProyectoId).toBe('proy-ferreteria');

    const msg = agregarMensajeChat('proy-ferreteria', {
      rol: 'usuario',
      texto: 'crm para tienda de empanadas',
    });

    expect(ultimoMensajeDe('proy-ferreteria')?.texto).toBe('crm para tienda de empanadas');

    actualizarMensajeChat('proy-ferreteria', msg.id, {
      planEnviado: true,
      planObjetivoCreadoId: 'obj-42',
    });

    // Simular reinicio de la app recargando desde localStorage
    chats.porProyecto = {};
    recargarChatsDesdeAlmacen();

    const recuperado = chats.porProyecto['proy-ferreteria'];
    expect(recuperado).toBeDefined();
    expect(recuperado.mensajes).toHaveLength(1);
    expect(recuperado.mensajes[0].planEnviado).toBe(true);
    expect(recuperado.objetivoActivoId).toBe('obj-42');
  });

  test('guarda y recupera contexto local con rutas de alcance por proyecto', () => {
    asegurarConversacion('proy-demo');
    guardarContextoLocal('proy-demo', {
      repo: '  /repos/demo  ',
      base_commit: '  ' + 'a'.repeat(40) + '  ',
      archivos_codigo: ['  src/crm/index.ts ', ''],
      archivos_pruebas: [' tests/crm.test.ts  '],
      carpeta_docs: ' docs/fases ',
      test_command: ' bun test ',
    });

    chats.contextos = {};
    recargarChatsDesdeAlmacen();

    const ctx = obtenerContextoLocal('proy-demo');
    expect(ctx.repo).toBe('/repos/demo');
    expect(ctx.base_commit).toBe('a'.repeat(40));
    expect(ctx.archivos_codigo).toEqual(['src/crm/index.ts']);
    expect(ctx.archivos_pruebas).toEqual(['tests/crm.test.ts']);
    expect(ctx.carpeta_docs).toBe('docs/fases');
    expect(ctx.test_command).toBe('bun test');
  });

  test('guarda cada proyecto en su propia clave y poda el historial al límite', () => {
    agregarMensajeChat('proy-a', { rol: 'usuario', texto: 'hola A' });
    const claveA = localStorage.getItem('castor:chats:v2:proy-a');
    expect(claveA).toContain('hola A');

    for (let i = 0; i < MAX_MENSAJES_POR_PROYECTO + 15; i += 1) {
      agregarMensajeChat('proy-b', { rol: 'usuario', texto: `msg-${i}` });
    }
    expect(chats.porProyecto['proy-b'].mensajes).toHaveLength(MAX_MENSAJES_POR_PROYECTO);
    expect(chats.porProyecto['proy-b'].mensajes[0].texto).toBe('msg-15');
    expect(localStorage.getItem('castor:chats:v2:proy-a')).toBe(claveA);

    chats.porProyecto = {};
    recargarChatsDesdeAlmacen();
    expect(chats.porProyecto['proy-b'].mensajes).toHaveLength(MAX_MENSAJES_POR_PROYECTO);
    expect(chats.porProyecto['proy-a'].mensajes[0].texto).toBe('hola A');
  });

  test('mantiene compatibilidad leyendo conversaciones legadas de castor:chats:v1', () => {
    localStorage.setItem(
      'castor:chats:v1',
      JSON.stringify({
        legado: {
          proyectoId: 'legado',
          creadoEn: '2026-01-01T00:00:00.000Z',
          actualizadoEn: '2026-01-01T00:00:00.000Z',
          mensajes: [{ id: 'm1', rol: 'usuario', texto: 'antes', creadoEn: '2026-01-01T00:00:00.000Z' }],
        },
      }),
    );
    chats.porProyecto = {};
    recargarChatsDesdeAlmacen();
    expect(chats.porProyecto.legado.mensajes[0].texto).toBe('antes');
  });
});

test('los borradores de tareas del mismo proyecto usan claves independientes', async () => {
  const { claveBorrador } = await import('./chats.svelte');
  expect(claveBorrador('p','a')).not.toBe(claveBorrador('p','b'));
  expect(claveBorrador('p','a')).not.toBe(claveBorrador('q','a'));
  expect(claveBorrador('p',null)).toBe('p');
});
