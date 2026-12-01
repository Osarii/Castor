import { invoke } from '@tauri-apps/api/core';

export function apps<T = unknown>(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
  return invoke<T>('apps', { accion, datos });
}
