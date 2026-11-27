import { beforeEach, describe, expect, test } from 'bun:test';

if (typeof (globalThis as Record<string, unknown>).$state === 'undefined') {
  const s = ((val: unknown) => val) as unknown as {
    (val: unknown): unknown;
    snapshot: (val: unknown) => unknown;
  };
  s.snapshot = (val: unknown) => val;
  (globalThis as Record<string, unknown>).$state = s;
}

const {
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
});

test('los borradores de tareas del mismo proyecto usan claves independientes', async () => {
  const { claveBorrador } = await import('./chats.svelte');
  expect(claveBorrador('p','a')).not.toBe(claveBorrador('p','b'));
  expect(claveBorrador('p','a')).not.toBe(claveBorrador('q','a'));
  expect(claveBorrador('p',null)).toBe('p');
});
