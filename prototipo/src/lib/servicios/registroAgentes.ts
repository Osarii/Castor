import { invoke } from '@tauri-apps/api/core';
import { conPlazo } from '$lib/util/conPlazo';
import { sinSolapar } from '$lib/util/sondeo';
import { cacheTemporal } from '$lib/util/cacheTemporal';
import type { EstadoLlave } from '$lib/shell/armazonModelo';

export interface EstadoAgente {
  id: string;
  nombre: string;
  instalado: boolean;
  estado_sesion: string;
  lee: boolean;
  escribe: boolean;
  sandbox: boolean;
  recibos: boolean;
  planifica: boolean;
  api: boolean;
}

export type InstalacionAgente = { ruta: string; version: string | null };
export type LlaveAgente = { proveedor: string; estado: EstadoLlave; ultimos: string; modo: 'suscripcion' | 'api_key' | 'automatico' };

const VIGENCIA_INVENTARIO = 60_000;
export function crearServicioRegistro(invocar: typeof invoke = invoke, ahora = Date.now) {
  const detectar = cacheTemporal(() => invocar<EstadoAgente[]>('agentes_registro'), VIGENCIA_INVENTARIO, ahora);
  const leerLlaves = sinSolapar(() => invocar<LlaveAgente[]>('api_keys_listar'));
  return {
    consultarRegistro: (renovar = false) => conPlazo(detectar(undefined, renovar), 'El registro de agentes no respondió.'),
    consultarInstalacion: cacheTemporal((id: string) =>
      invocar<InstalacionAgente | null>('agente_instalacion', { id }), VIGENCIA_INVENTARIO, ahora),
    consultarModelosAgente: cacheTemporal((id: string) =>
      invocar<string[]>('modelos_planificador_api', { agente: id }), VIGENCIA_INVENTARIO, ahora),
    consultarAccesosAgentes: () => conPlazo(leerLlaves(), 'El llavero no respondió.'),
  };
}

export const { consultarRegistro, consultarInstalacion, consultarModelosAgente, consultarAccesosAgentes } = crearServicioRegistro();
