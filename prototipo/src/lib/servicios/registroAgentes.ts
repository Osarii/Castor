import { invoke } from '@tauri-apps/api/core';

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

export const consultarRegistro = () => invoke<EstadoAgente[]>('agentes_registro');
