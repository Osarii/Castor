import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';

export function apps<T = unknown>(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
  return invoke<T>('apps', { accion, datos });
}

export async function seleccionarCarpeta(titulo: string): Promise<string | null> {
  const ruta = await open({ directory: true, multiple: false, title: titulo });
  return typeof ruta === 'string' ? ruta : null;
}
