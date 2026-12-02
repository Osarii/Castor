import { describe, expect, test } from 'bun:test';
import { crearServicioCuentasCodex, crearServicioCuentasAgente, idCuentaCodexValido } from './cuentasCodex';
import type { invoke } from '@tauri-apps/api/core';

describe('cuentas de Codex sin Tauri', () => {
  test('respeta los seis comandos y sus argumentos, sin invocar agentes', async () => {
    const llamadas: unknown[] = [];
    const cuenta = { id: 'trabajo', nombre: 'Trabajo', ruta: '/simulada/trabajo', sesion_iniciada: false, detalle: 'Sin sesión', predeterminada: false, elegida: false };
    const invocar: typeof invoke = async <T>(comando: string, args?: unknown) => {
      llamadas.push([comando, args]);
      if (comando === 'cuentas_codex_listar') return [cuenta] as T;
      if (comando === 'cuentas_codex_crear') return cuenta as T;
      if (comando === 'cuentas_codex_estado') return { sesion_iniciada: true, detalle: 'Sesión iniciada' } as T;
      return undefined as T;
    };
    const servicio = crearServicioCuentasCodex(invocar);
    expect(await servicio.listar()).toEqual([cuenta]);
    expect(await servicio.crear(' Trabajo ')).toEqual(cuenta);
    await servicio.iniciarSesion('trabajo');
    expect((await servicio.estado('trabajo')).sesion_iniciada).toBe(true);
    await servicio.elegir('trabajo');
    await servicio.eliminar('trabajo');
    expect(llamadas).toEqual([
      ['cuentas_codex_listar', undefined],
      ['cuentas_codex_crear', { nombre: 'Trabajo' }],
      ['cuentas_codex_iniciar_sesion', { id: 'trabajo' }],
      ['cuentas_codex_estado', { id: 'trabajo' }],
      ['cuentas_codex_elegir', { id: 'trabajo' }],
      ['cuentas_codex_eliminar', { id: 'trabajo' }],
    ]);
  });

  test('rechaza identificadores inseguros y nombres vacíos antes de llamar a Tauri', async () => {
    const servicio = crearServicioCuentasCodex(async () => { throw new Error('No debe invocarse'); });
    for (const id of ['', '../codex', '/tmp/a', 'a/b', 'a\\b', 'a;open', '$(id)', 'A', 'a'.repeat(33)]) {
      expect(idCuentaCodexValido(id)).toBe(false);
      for (const accion of [servicio.estado, servicio.iniciarSesion, servicio.eliminar, servicio.elegir]) {
        await expect(accion(id)).rejects.toThrow('identificador');
      }
    }
    expect(idCuentaCodexValido('cuenta-2')).toBe(true);
    expect(idCuentaCodexValido('a'.repeat(32))).toBe(true);
    await expect(servicio.crear('  ')).rejects.toThrow('Escribe un nombre');
  });

  test('propaga fallos del motor para que la vista pueda ofrecer recuperación', async () => {
    const servicio = crearServicioCuentasCodex(async () => { throw new Error('La cuenta ya existe'); });
    await expect(servicio.crear('Trabajo')).rejects.toThrow('ya existe');
    await expect(servicio.listar()).rejects.toThrow();
  });
});

test('cuentas Claude y Agy rechazan IDs inválidos antes de invocar y envían IDs válidos', async () => {
  for (const proveedor of ['claude', 'agy'] as const) {
    const llamadas: unknown[] = [];
    const servicio = crearServicioCuentasAgente(proveedor, async <T>(comando: string, args?: unknown) => {
      llamadas.push([comando, args]);
      return undefined as T;
    });
    for (const accion of [servicio.iniciarSesion, servicio.estado, servicio.eliminar, servicio.elegir]) {
      for (const id of ['', 'A', '../cuenta', 'a'.repeat(33)]) {
        await expect(accion(id)).rejects.toThrow('ID de cuenta inválido');
      }
    }
    expect(llamadas).toEqual([]);
    await servicio.estado('cuenta-2');
    expect(llamadas).toEqual([['cuentas_agente_estado', { proveedor, id: 'cuenta-2' }]]);
  }
});
