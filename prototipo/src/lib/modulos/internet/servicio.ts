import { invoke, isTauri } from '@tauri-apps/api/core';

export interface PaginaInternet {
  url: string | null;
  tabs: { id: string; title: string; url: string; active: boolean }[];
}

export function crearNavegador() {
  const session = crypto.randomUUID();
  let cola = Promise.resolve();
  let abierta = false;
  let cerrada = false;
  function enviar(action: string, data: Record<string, unknown> = {}): Promise<PaginaInternet> {
    const resultado = cola.then(async () => {
      if (!isTauri()) throw new Error('La navegación integrada está disponible en la aplicación de escritorio de Quimera.');
      if (cerrada && action !== 'close') throw new Error('Navegador cerrado');
      if (!abierta && action !== 'close') {
        await invoke('internet_browser', { action: 'open', data: { session } });
        abierta = true;
      }
      return invoke<PaginaInternet>('internet_browser', { action, data: { ...data, session } });
    });
    cola = resultado.then(() => {}, () => {});
    return resultado;
  }
  return {
    enviar,
    cerrar() { cerrada = true; return enviar('close'); },
  };
}
