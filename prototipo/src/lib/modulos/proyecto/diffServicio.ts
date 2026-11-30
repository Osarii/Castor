import { leerFase } from '$lib/servicios/objetivos';
import type { DiffArchivoFase } from '$lib/servicios/objetivos';
import type { paginaDiff } from './diffModelo';

export async function leerCambiosCorrida(id: string, proyecto: string) {
  try {
    return { archivos: (await leerFase(id, proyecto)).evidence.file_diffs ?? [], sinEvidencia: false };
  } catch (error) {
    if (String(error).includes('os error 2')) return { archivos: [] as DiffArchivoFase[], sinEvidencia: true };
    throw error;
  }
}

type PaginaDiff = ReturnType<typeof paginaDiff>;
export type LectorDiff = (patch: string, limite: number) => Promise<PaginaDiff>;

// Un worker compartido por pestaña; no existe hasta abrir el primer archivo.
export function crearLectorDiff(crearWorker = () => new Worker(new URL('./diff.worker.ts', import.meta.url), { type: 'module' })) {
  let worker: Worker | undefined;
  let cerrado = false;
  let secuencia = 0;
  const pendientes = new Map<number, { resolve: (pagina: PaginaDiff) => void; reject: (error: Error) => void }>();
  function detener(motivo: string) {
    worker?.terminate(); worker = undefined;
    for (const pendiente of pendientes.values()) pendiente.reject(new Error(motivo));
    pendientes.clear();
  }
  const leer: LectorDiff = (patch, limite) => {
    if (cerrado) return Promise.reject(new Error('La pestaña de cambios se cerró.'));
    return new Promise((resolve, reject) => {
      if (!worker) {
        worker = crearWorker();
        worker.onmessage = ({ data }: MessageEvent<PaginaDiff & { id: number }>) => {
          pendientes.get(data.id)?.resolve({ lineas: data.lineas, total: data.total });
          pendientes.delete(data.id);
        };
        worker.onerror = () => detener('No se pudo analizar el diff. Cierra y abre el archivo para reintentar.');
      }
      const id = ++secuencia;
      pendientes.set(id, { resolve, reject });
      try { worker.postMessage({ id, patch, limite }); }
      catch { detener('No se pudo enviar el diff para analizar.'); }
    });
  };
  return { leer, cerrar: () => { cerrado = true; detener('La pestaña de cambios se cerró.'); } };
}
