import { isTauri } from '@tauri-apps/api/core';

/** Indica si la aplicación se ejecuta dentro del contenedor Tauri. */
export function enTauri(): boolean {
  return isTauri() || (typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window);
}
