import { invoke } from '@tauri-apps/api/core';

export function cerebro<T = unknown>(accion: string, datos: Record<string, unknown> = {}): Promise<T> {
  return invoke<T>('cerebro', { accion, datos });
}
