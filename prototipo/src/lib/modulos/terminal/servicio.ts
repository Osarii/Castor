import { Channel, invoke } from '@tauri-apps/api/core';
import { gestoHumano, type SolicitudTerminal, type TerminalAbierta } from './modelo';

export interface SalidaTerminal {
  datos: string;
  fin: boolean;
}

export async function abrirTerminalHumana(evento: Event, datos: Omit<SolicitudTerminal, 'clave'>) {
  if (!gestoHumano(evento)) return;
  const { abrirTerminal } = await import('$lib/shell/accionesSeccion');
  abrirTerminal(datos);
}
export const abrir = (solicitud: SolicitudTerminal, alSalida: (salida: SalidaTerminal) => void) => {
  const canal = new Channel<SalidaTerminal>();
  canal.onmessage = alSalida;
  return invoke<TerminalAbierta>('terminal_abrir', {
    repo: solicitud.repo ?? null,
    proveedor: solicitud.proveedor ?? null,
    cuenta: solicitud.cuenta ?? null,
    iniciarSesion: solicitud.iniciarSesion === true,
    canal,
  });
};
export const cerrar = (id: string) => invoke<void>('terminal_cerrar', { id });
export const escribir = (id: string, texto: string) => invoke<void>('terminal_escribir', { id, texto });
export const redimensionar = (id: string, cols: number, rows: number) => invoke<void>('terminal_redimensionar', { id, cols, rows });
