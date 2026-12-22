import { invoke } from '@tauri-apps/api/core';

export interface TelefonoVinculado { id: string; nombre: string; vinculado_en: number; visto_en: number }
export interface EstadoIphone {
  direccion: string | null;
  abierta: boolean;
  error: string | null;
  segundos_codigo: number | null;
  solicitud: { id: string; nombre: string; comprobacion: string } | null;
  telefonos: TelefonoVinculado[];
}

/** Puerta privada de la app de iPhone. El invocador inyectable permite probarla sin Tauri. */
export function crearServicioIphone(invocar: typeof invoke = invoke) {
  return {
    estado: () => invocar<EstadoIphone>('telefono_estado'),
    codigo: () => invocar<string>('telefono_codigo'),
    olvidarCodigo: () => invocar<void>('telefono_olvidar_codigo'),
    responder: (id: string, aprobar: boolean) => invocar<void>('telefono_responder', { id, aprobar }),
    quitar: (id: string) => invocar<void>('telefono_quitar', { id }),
  };
}
export const servicioIphone = crearServicioIphone();
