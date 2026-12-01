import type { ImagenGuardada, Pixeles } from './fondoImagenModelo';

export function pantallaFisica(): Pixeles {
  const dpr = window.devicePixelRatio || 1;
  return { ancho: Math.ceil(Math.max(screen.width, innerWidth) * dpr), alto: Math.ceil(Math.max(screen.height, innerHeight) * dpr) };
}

export async function operarImagen(modo: IDBTransactionMode, accion: (store: IDBObjectStore) => IDBRequest) {
  const db = await new Promise<IDBDatabase>((resolve, reject) => {
    const req = indexedDB.open('quimera-fondos', 1);
    req.onupgradeneeded = () => req.result.createObjectStore('imagen');
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
  try {
    return await new Promise<unknown>((resolve, reject) => {
      const tx = db.transaction('imagen', modo);
      const req = accion(tx.objectStore('imagen'));
      let resultado: unknown;
      req.onsuccess = () => { resultado = req.result; };
      tx.oncomplete = () => resolve(resultado);
      tx.onerror = () => reject(tx.error);
      tx.onabort = () => reject(tx.error);
    });
  } finally { db.close(); }
}

/** Lectura y escritura en la misma transacción: nunca reemplazar una elección nueva. */
export async function migrarImagen(registro: ImagenGuardada) {
  const { prepararImagen } = await import('./fondoImagenPreparacion');
  const preparada = await prepararImagen(registro.imagen, registro.fija);
  let guardada = false;
  await operarImagen('readwrite', store => {
    const req = store.get('actual');
    req.addEventListener('success', () => {
      const actual = req.result as ImagenGuardada | undefined;
      if (!actual || actual.preparada || actual.imagen.size !== registro.imagen.size || actual.imagen.type !== registro.imagen.type) return;
      store.put(preparada, 'actual');
      guardada = true;
    });
    return req;
  });
  return guardada ? preparada : null;
}
