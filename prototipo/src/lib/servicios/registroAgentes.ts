import { invoke } from '@tauri-apps/api/core';
import { conPlazo } from '$lib/util/conPlazo';
import { sinSolapar } from '$lib/util/sondeo';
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

const consultar = sinSolapar(() => invoke<EstadoAgente[]>('agentes_registro'));
export const consultarRegistro = () => conPlazo(consultar(), 'El registro de agentes no respondió.');

export type LlaveAgente = { proveedor: string; estado: EstadoLlave; ultimos: string; modo: 'suscripcion' | 'api_key' | 'automatico' };
const consultarLlaves = sinSolapar(() => invoke<LlaveAgente[]>('api_keys_listar'));
export const consultarAccesosAgentes = () => conPlazo(consultarLlaves(), 'El llavero no respondió.');
