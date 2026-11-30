import { invoke, isTauri } from '@tauri-apps/api/core';
import { crearCiclo } from './ciclo';

let inicio: Promise<number> | undefined;
let orden = 0;
export function limpiarVistasInternet() {
  if (isTauri()) {
    inicio = invoke<number>('internet_browser', { action: 'reset', data: {} });
    // El primer comando vuelve a propagar el fallo; evita un rechazo sin consumidor al arrancar.
    void inicio.catch(console.error);
  }
}

export interface PaginaInternet {
  url: string | null;
  tabs: { id: string; title: string; url: string; active: boolean }[];
}

export function crearNavegador() {
  const session = crypto.randomUUID();
  const sequence = ++orden;
  let abierta = false;
  const arranque = inicio;
  return crearCiclo<PaginaInternet>(async (action, data) => {
    if (!isTauri()) throw new Error('La navegación integrada está disponible en la aplicación de escritorio de Quimera.');
    const generation = await arranque;
    if (!abierta && action !== 'close') {
      await invoke('internet_browser', { action: 'open', data: { session, generation, sequence } });
      abierta = true;
    }
    return invoke<PaginaInternet>('internet_browser', { action, data: { ...data, session, generation } });
  });
}
