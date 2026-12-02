import { idCuentaCodexValido } from '$lib/util/cuentas';
export { idCuentaCodexValido } from '$lib/util/cuentas';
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

export type ProveedorCuenta = 'codex' | 'claude' | 'agy';

/** El invocador inyectable permite usar un doble en memoria sin Tauri ni Terminal. */
export function crearServicioCuentasAgente(proveedor: ProveedorCuenta, invocar: typeof invoke = invoke) {
  const llamar = <T>(comando: string, id: string): Promise<T> => {
    if (!idCuentaCodexValido(id)) {
      return Promise.reject(new Error('La cuenta debe tener un identificador de hasta 32 letras minúsculas, números o guiones.'));
    }
    return invocar<T>(comando, { proveedor, id });
  };
  return {
    listar: () => invocar<CuentaCodex[]>('cuentas_agente_listar', { proveedor }),
    crear(nombre: string): Promise<CuentaCodex> {
      if (!nombre.trim()) return Promise.reject(new Error('Escribe un nombre para la cuenta.'));
      return invocar<CuentaCodex>('cuentas_agente_crear', { proveedor, nombre: nombre.trim() });
    },
    iniciarSesion: (id: string) => llamar<void>('cuentas_agente_iniciar_sesion', id),
    estado: (id: string) => llamar<EstadoCuentaCodex>('cuentas_agente_estado', id),
    eliminar: (id: string) => llamar<void>('cuentas_agente_eliminar', id),
    elegir: (id: string) => llamar<void>('cuentas_agente_elegir', id),
  };
}

export type ServicioCuentasAgente = ReturnType<typeof crearServicioCuentasAgente>;
