import type { VideoGuardado } from './modelo';

export const DB_VIDEO = 'quimera-fondo-video-v1';
const STORE = 'videos';
const KEY = 'actual';

function abrir(factory: IDBFactory = indexedDB): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const solicitud = factory.open(DB_VIDEO, 1);
    solicitud.onupgradeneeded = () => { if (!solicitud.result.objectStoreNames.contains(STORE)) solicitud.result.createObjectStore(STORE); };
    solicitud.onsuccess = () => resolve(solicitud.result);
    solicitud.onerror = () => reject(new Error('No se pudo abrir el almacenamiento local de videos.'));
  });
}

async function operar<T>(modo: IDBTransactionMode, accion: (store: IDBObjectStore) => IDBRequest<T>, factory?: IDBFactory): Promise<T> {
  const db = await abrir(factory);
  return new Promise((resolve, reject) => {
    const tx = db.transaction(STORE, modo);
    const request = accion(tx.objectStore(STORE));
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(new Error('No se pudo guardar el video localmente.'));
    tx.oncomplete = () => db.close();
    tx.onerror = () => { db.close(); reject(new Error('La operación del video no se pudo completar.')); };
    tx.onabort = () => { db.close(); reject(new Error('La operación del video se canceló.')); };
  });
}

export function guardarVideo(video: VideoGuardado, factory?: IDBFactory) { return operar('readwrite', store => store.put(video, KEY), factory); }
export function leerVideo(factory?: IDBFactory) { return operar<VideoGuardado | undefined>('readonly', store => store.get(KEY), factory); }
export function borrarVideo(factory?: IDBFactory) { return operar<undefined>('readwrite', store => store.delete(KEY), factory); }
