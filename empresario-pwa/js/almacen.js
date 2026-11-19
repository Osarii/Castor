/* ============================================================
   Castor · Almacén local en IndexedDB para grabaciones
   Evita perder el audio si se cierra o recarga la página.
   ============================================================ */
const DB_NOMBRE = 'castor-empresario-db';
const DB_VERSION = 1;
const STORE = 'grabaciones';
const CLAVE_ACTUAL = 'borrador';

function abrirDb() {
  return new Promise((resolve, reject) => {
    if (typeof indexedDB === 'undefined') {
      reject(new Error('IndexedDB no disponible'));
      return;
    }
    const req = indexedDB.open(DB_NOMBRE, DB_VERSION);
    req.onupgradeneeded = () => {
      const db = req.result;
      if (!db.objectStoreNames.contains(STORE)) {
        db.createObjectStore(STORE);
      }
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error || new Error('No se pudo abrir IndexedDB'));
  });
}

/**
 * Guarda la grabación actual en IndexedDB.
 * @param {{ blob: Blob, mimeType: string, duracionSeg: number, fecha: number }} registro
 */
export async function guardarGrabacion(registro) {
  try {
    const db = await abrirDb();
    await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, 'readwrite');
      tx.objectStore(STORE).put(registro, CLAVE_ACTUAL);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
    db.close();
    return true;
  } catch {
    return false;
  }
}

/**
 * Recupera la última grabación guardada si existe.
 * @returns {Promise<{ blob: Blob, mimeType: string, duracionSeg: number, fecha: number } | null>}
 */
export async function obtenerGrabacion() {
  try {
    const db = await abrirDb();
    const dato = await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, 'readonly');
      const req = tx.objectStore(STORE).get(CLAVE_ACTUAL);
      req.onsuccess = () => resolve(req.result || null);
      req.onerror = () => reject(req.error);
    });
    db.close();
    return dato;
  } catch {
    return null;
  }
}

/**
 * Elimina el borrador guardado en IndexedDB.
 */
export async function borrarGrabacion() {
  try {
    const db = await abrirDb();
    await new Promise((resolve, reject) => {
      const tx = db.transaction(STORE, 'readwrite');
      tx.objectStore(STORE).delete(CLAVE_ACTUAL);
      tx.oncomplete = () => resolve();
      tx.onerror = () => reject(tx.error);
    });
    db.close();
    return true;
  } catch {
    return false;
  }
}
