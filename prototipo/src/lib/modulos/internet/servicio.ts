import { invoke, isTauri } from '@tauri-apps/api/core';
import { crearCiclo } from './ciclo';

let inicio: Promise<number> | undefined;
let orden = 0;
function limpiarVistasInternet() {
  if (isTauri()) {
    const promesa = invoke<number>('internet_browser', { action: 'reset', data: {} });
    inicio = promesa;
    // El primer comando vuelve a propagar el fallo; si falla, limpia la caché para no bloquear toda la sesión.
    void promesa.catch((err) => {
      if (inicio === promesa) inicio = undefined;
      console.error(err);
    });
  }
}

export interface PaginaInternet {
  url: string | null;
  tabs: { id: string; title: string; url: string; active: boolean }[];
}

export function crearNavegador() {
  if (!inicio) limpiarVistasInternet();
  const session = crypto.randomUUID();
  const sequence = ++orden;
  let abierta = false;
  let arranque = inicio;
  return crearCiclo<PaginaInternet>(async (action, data) => {
    if (!isTauri()) throw new Error('La navegación integrada está disponible en la aplicación de escritorio de Quimera.');
    let generation: number | undefined;
    if (arranque) {
      try {
        generation = await arranque;
      } catch (err) {
        arranque = undefined;
        throw err;
      }
    }
    if (!abierta && action !== 'close') {
      await invoke('internet_browser', { action: 'open', data: { session, generation, sequence } });
      abierta = true;
    }
    return invoke<PaginaInternet>('internet_browser', { action, data: { ...data, session, generation } });
  });
}
