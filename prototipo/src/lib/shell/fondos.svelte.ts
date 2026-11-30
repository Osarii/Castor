import { CLAVE_FONDO, FONDO_INICIAL, leerFondo, normalizarFondo, type Fondo } from './fondos';
import { crearUrlsFondo, liberarUrlsFondo } from '$lib/modulos/escritorio/imagenesFondo';

function cargar() {
  try { return leerFondo(localStorage.getItem(CLAVE_FONDO)); }
  catch { return { ...FONDO_INICIAL }; }
}

export const fondo = $state(cargar());
export const estadoFondo = $state({ url: '', quieto: '', error: '' });
let iniciado = false;
let url = '';
let quieto = '';

function abrirBase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open('quimera-fondos', 1);
    req.onupgradeneeded = () => req.result.createObjectStore('imagen');
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  });
}

async function operar(modo: IDBTransactionMode, accion: (store: IDBObjectStore) => IDBRequest) {
  const db = await abrirBase();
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

function urls(imagen: Blob | null, fija: Blob | null) {
  liberarUrlsFondo(url, quieto);
  ({ url, quieto } = imagen ? crearUrlsFondo(imagen, fija ?? imagen) : { url: '', quieto: '' });
  estadoFondo.url = url;
  estadoFondo.quieto = quieto;
}

export async function cargarImagenFondo() {
  try {
    const registro = await operar('readonly', store => store.get('actual')) as { imagen: Blob; fija: Blob } | undefined;
    if (!registro?.imagen) { if (fondo.tipo === 'imagen') throw new Error('No se encontró la imagen guardada.'); return; }
    if (fondo.tipo === 'predeterminado') return;
    urls(registro.imagen, registro.fija ?? registro.imagen);
    estadoFondo.error = '';
  } catch (e) { estadoFondo.error = String(e); }
}

export function iniciarFondo() {
  if (typeof window === 'undefined' || iniciado) return;
  iniciado = true;
  if (fondo.tipo === 'imagen') void cargarImagenFondo();
  window.addEventListener('storage', e => {
    if (e.key !== CLAVE_FONDO && e.key !== null) return;
    Object.assign(fondo, leerFondo(e.newValue));
    if (fondo.tipo === 'imagen') void cargarImagenFondo();
  });
  window.addEventListener('pagehide', () => urls(null, null));
}

export function aplicarFondo(cambio: Partial<Fondo>) {
  Object.assign(fondo, normalizarFondo({ ...fondo, ...cambio }));
  try { localStorage.setItem(CLAVE_FONDO, JSON.stringify(fondo)); estadoFondo.error = ''; }
  catch { estadoFondo.error = 'No se pudo guardar la preferencia de fondo.'; }
}

export async function guardarImagenFondo(imagen: Blob, fija: Blob) {
  await operar('readwrite', store => store.put({ imagen, fija }, 'actual'));
  urls(imagen, fija);
  aplicarFondo({ tipo: 'imagen' });
}

export function restaurarFondo() {
  aplicarFondo(FONDO_INICIAL);
  urls(null, null);
  void operar('readwrite', store => store.delete('actual')).catch(() => { estadoFondo.error = 'No se pudo borrar la imagen anterior.'; });
}
