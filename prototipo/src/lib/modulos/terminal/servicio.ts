import { invoke } from '@tauri-apps/api/core';
import { gestoHumano, type SolicitudTerminal, type TerminalAbierta } from './modelo';

export async function abrirTerminalHumana(evento: Event, datos: Omit<SolicitudTerminal, 'clave'>) {
  if (!gestoHumano(evento)) return;
  const [{ solicitar }, { abrirPanel }] = await Promise.all([import('./estado.svelte'), import('$lib/shell/escritorio.svelte')]);
  solicitar(datos);
  abrirPanel('terminal');
}
export const abrir = (solicitud: SolicitudTerminal) => invoke<TerminalAbierta>('terminal_abrir', { repo: solicitud.repo ?? null, proveedor: solicitud.proveedor ?? null, cuenta: solicitud.cuenta ?? null });
export const cerrar = (id: string) => invoke<void>('terminal_cerrar', { id });
export const leer = (id: string) => invoke<{ bytes: number[]; fin: boolean }>('terminal_leer', { id });
export const escribir = (id: string, texto: string) => invoke<void>('terminal_escribir', { id, texto });
export const redimensionar = (id: string, cols: number, rows: number) => invoke<void>('terminal_redimensionar', { id, cols, rows });
