import { beforeEach, describe, expect, test } from 'bun:test';
import {
  actualizarMensajeChat,
  agregarMensajeChat,
  asegurarConversacion,
  chats,
  guardarContextoLocal,
  obtenerContextoLocal,
  recargarChatsDesdeAlmacen,
  seleccionarChatProyecto,
  ultimoMensajeDe,
} from './chats.svelte';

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

  test('guarda y recupera contexto local (repo, base_commit, test_command) por proyecto', () => {
    asegurarConversacion('proy-demo');
    guardarContextoLocal('proy-demo', {
      repo: '  /repos/demo  ',
      base_commit: '  ' + 'a'.repeat(40) + '  ',
      test_command: ' bun test ',
    });

    chats.contextos = {};
    recargarChatsDesdeAlmacen();

    const ctx = obtenerContextoLocal('proy-demo');
    expect(ctx.repo).toBe('/repos/demo');
    expect(ctx.base_commit).toBe('a'.repeat(40));
    expect(ctx.test_command).toBe('bun test');
  });
});
