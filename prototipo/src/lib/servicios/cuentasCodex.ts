import { invoke } from '@tauri-apps/api/core';

export interface EstadoCuentaCodex {
  sesion_iniciada: boolean;
  estado_sesion?: 'sesion_activa' | 'sin_sesion' | 'no_comprobable' | 'no_instalado' | 'error_de_ejecucion';
  detalle: string;
}

export interface CuentaCodex extends EstadoCuentaCodex {
  id: string;
  nombre: string;
  ruta: string;
  predeterminada: boolean;
  elegida: boolean;
}

export function idCuentaCodexValido(id: unknown): id is string {
  return typeof id === 'string' && /^[a-z0-9-]{1,32}$/.test(id);
}

/** El invocador inyectable permite usar un doble en memoria sin Tauri ni Terminal. */
export function crearServicioCuentasCodex(invocar: typeof invoke = invoke) {
  function conId<T>(comando: string, id: string): Promise<T> {
    if (!idCuentaCodexValido(id)) {
      return Promise.reject(new Error('La cuenta debe tener un identificador de hasta 32 letras minúsculas, números o guiones.'));
    }
    return invocar<T>(comando, { id });
  }

  return {
    listar: () => invocar<CuentaCodex[]>('cuentas_codex_listar'),
    crear(nombre: string): Promise<CuentaCodex> {
      if (!nombre.trim()) return Promise.reject(new Error('Escribe un nombre para la cuenta.'));
      return invocar<CuentaCodex>('cuentas_codex_crear', { nombre: nombre.trim() });
    },
    iniciarSesion: (id: string) => conId<void>('cuentas_codex_iniciar_sesion', id),
    estado: (id: string) => conId<EstadoCuentaCodex>('cuentas_codex_estado', id),
    eliminar: (id: string) => conId<void>('cuentas_codex_eliminar', id),
    elegir: (id: string) => conId<void>('cuentas_codex_elegir', id),
  };
}

export const servicioCuentasCodex = crearServicioCuentasCodex();
export type ServicioCuentasCodex = ReturnType<typeof crearServicioCuentasCodex>;

export type ProveedorCuenta = 'claude' | 'agy';
export function crearServicioCuentasAgente(proveedor: ProveedorCuenta, invocar: typeof invoke = invoke) {
  const validar = (id: string) => { if (!idCuentaCodexValido(id)) return Promise.reject(new Error('ID de cuenta inválido.')); return id; };
  const llamar = <T>(comando: string, id: string) => invocar<T>(comando, { proveedor, id: validar(id) });
  return {
    listar: () => invocar<CuentaCodex[]>('cuentas_agente_listar', { proveedor }),
    crear: (nombre: string) => invocar<CuentaCodex>('cuentas_agente_crear', { proveedor, nombre: nombre.trim() }),
    iniciarSesion: (id: string) => llamar<void>('cuentas_agente_iniciar_sesion', id),
    estado: (id: string) => llamar<EstadoCuentaCodex>('cuentas_agente_estado', id),
    eliminar: (id: string) => llamar<void>('cuentas_agente_eliminar', id),
    elegir: (id: string) => llamar<void>('cuentas_agente_elegir', id),
  };
}
export type ServicioCuentasAgente = ReturnType<typeof crearServicioCuentasAgente>;
