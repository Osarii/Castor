import { describe, expect, test } from 'bun:test';
import { crearServicioCuentasAgente, idCuentaCodexValido } from './cuentasCodex';
import type { invoke } from '@tauri-apps/api/core';

describe('cuentas de agentes sin Tauri', () => {
  test('respeta los seis comandos unificados y sus argumentos, sin invocar agentes', async () => {
    for (const proveedor of ['codex', 'claude', 'agy'] as const) {
      const llamadas: unknown[] = [];
      const cuenta = { id: 'trabajo', nombre: 'Trabajo', ruta: '/simulada/trabajo', sesion_iniciada: false, detalle: 'Sin sesión', predeterminada: false, elegida: false };
      const invocar: typeof invoke = async <T>(comando: string, args?: unknown) => {
        llamadas.push([comando, args]);
        if (comando === 'cuentas_agente_listar') return [cuenta] as T;
        if (comando === 'cuentas_agente_crear') return cuenta as T;
        if (comando === 'cuentas_agente_estado') return { sesion_iniciada: true, detalle: 'Sesión iniciada' } as T;
        return undefined as T;
      };
      const servicio = crearServicioCuentasAgente(proveedor, invocar);
      expect(await servicio.listar()).toEqual([cuenta]);
      expect(await servicio.crear(' Trabajo ')).toEqual(cuenta);
      await servicio.iniciarSesion('trabajo');
      expect((await servicio.estado('trabajo')).sesion_iniciada).toBe(true);
      await servicio.elegir('trabajo');
      await servicio.eliminar('trabajo');
      expect(llamadas).toEqual([
        ['cuentas_agente_listar', { proveedor }],
        ['cuentas_agente_crear', { proveedor, nombre: 'Trabajo' }],
        ['cuentas_agente_iniciar_sesion', { proveedor, id: 'trabajo' }],
        ['cuentas_agente_estado', { proveedor, id: 'trabajo' }],
        ['cuentas_agente_elegir', { proveedor, id: 'trabajo' }],
        ['cuentas_agente_eliminar', { proveedor, id: 'trabajo' }],
      ]);
    }
  });

  test('rechaza identificadores inseguros y nombres vacíos antes de llamar a Tauri', async () => {
    for (const proveedor of ['codex', 'claude', 'agy'] as const) {
      const servicio = crearServicioCuentasAgente(proveedor, async () => { throw new Error('No debe invocarse'); });
      for (const id of ['', '../codex', '/tmp/a', 'a/b', 'a\\b', 'a;open', '$(id)', 'A', 'a'.repeat(33)]) {
        expect(idCuentaCodexValido(id)).toBe(false);
        for (const accion of [servicio.estado, servicio.iniciarSesion, servicio.eliminar, servicio.elegir]) {
          await expect(accion(id)).rejects.toThrow('identificador');
        }
      }
      await expect(servicio.crear('  ')).rejects.toThrow('Escribe un nombre');
    }
    expect(idCuentaCodexValido('cuenta-2')).toBe(true);
    expect(idCuentaCodexValido('a'.repeat(32))).toBe(true);
  });

  test('propaga fallos del motor para que la vista pueda ofrecer recuperación', async () => {
    const servicio = crearServicioCuentasAgente('codex', async () => { throw new Error('La cuenta ya existe'); });
    await expect(servicio.crear('Trabajo')).rejects.toThrow('ya existe');
    await expect(servicio.listar()).rejects.toThrow();
  });
});
