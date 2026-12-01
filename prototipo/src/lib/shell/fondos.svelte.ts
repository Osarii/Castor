import { CLAVE_FONDO, FONDO_INICIAL, leerFondo, normalizarFondo, type Fondo } from './fondos';
import { operarImagen as operar, migrarImagen, pantallaFisica } from '$lib/modulos/escritorio/fondoImagenServicio';
import { usarReducida, type ImagenGuardada, type Pixeles } from '$lib/modulos/escritorio/fondoImagenModelo';
import { crearUrlsFondo, liberarUrlsFondo } from '$lib/modulos/escritorio/imagenesFondo';

function cargar() {
  try { return leerFondo(localStorage.getItem(CLAVE_FONDO)); }
  catch { return { ...FONDO_INICIAL }; }
}

export const fondo = $state(cargar());
export const estadoFondo = $state({ url: '', quieto: '', registro: null as ImagenGuardada | null, error: '' });
let iniciado = false;
let url = '';
let quieto = '';
let registroActual: ImagenGuardada | null = null;
let imagenActual: Blob | null = null;

function urls(imagen: Blob | null, fija: Blob | null) {
  liberarUrlsFondo(url, quieto);
  imagenActual = imagen;
  ({ url, quieto } = imagen ? crearUrlsFondo(imagen, fija ?? imagen) : { url: '', quieto: '' });
  estadoFondo.url = url;
  estadoFondo.quieto = quieto;
}

export async function cargarImagenFondo() {
  try {
    const registro = await operar('readonly', store => store.get('actual')) as ImagenGuardada | undefined;
    if (!registro?.imagen) { if (fondo.tipo === 'imagen') throw new Error('No se encontró la imagen guardada.'); return; }
    if (fondo.tipo === 'predeterminado') return;
    mostrarRegistro(registro);
    if (!registro.preparada) programarMigracion(registro);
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
  window.addEventListener('pagehide', limpiarImagen);
}

export function aplicarFondo(cambio: Partial<Fondo>) {
  Object.assign(fondo, normalizarFondo({ ...fondo, ...cambio }));
  try { localStorage.setItem(CLAVE_FONDO, JSON.stringify(fondo)); estadoFondo.error = ''; }
  catch { estadoFondo.error = 'No se pudo guardar la preferencia de fondo.'; }
}

export async function guardarImagenFondo(registro: ImagenGuardada) {
  await operar('readwrite', store => store.put(registro, 'actual'));
  mostrarRegistro(registro);
  aplicarFondo({ tipo: 'imagen' });
}

export function restaurarFondo() {
  aplicarFondo(FONDO_INICIAL);
  limpiarImagen();
  void operar('readwrite', store => store.delete('actual')).catch(() => { estadoFondo.error = 'No se pudo borrar la imagen anterior.'; });
}

function mostrarRegistro(registro: ImagenGuardada) {
  estadoFondo.registro = registro;
  registroActual = registro;
  seleccionarImagenFondo(fondo.ajuste, pantallaFisica());
}

export function seleccionarImagenFondo(ajuste: string, pantalla: Pixeles) {
  if (!registroActual) return;
  const registro = registroActual;
  const imagen = usarReducida(registro, ajuste, pantalla) ? registro.fija : registro.imagen;
  if (imagen === imagenActual) return;
  urls(imagen, registro.imagen.type === 'image/gif' ? registro.fija ?? imagen : imagen);
}

function limpiarImagen() {
  estadoFondo.registro = null;
  registroActual = null;
  urls(null, null);
}

let migracionPendiente = false;
function programarMigracion(registro: ImagenGuardada) {
  if (migracionPendiente) return;
  migracionPendiente = true;
  // Solo registros antiguos: fuera del primer pintado; ningún trabajo en inicios habituales.
  setTimeout(() => {
    const ejecutar = async () => {
      try {
        if (registroActual !== registro || document.hidden) return;
        const preparada = await migrarImagen(registro);
        if (preparada && registroActual === registro) {
          estadoFondo.registro = preparada;
          registroActual = preparada;
        }
      } catch { /* La transacción conserva el original si falla preparación o almacenamiento. */ }
      finally { migracionPendiente = false; }
    };
    if (window.requestIdleCallback) window.requestIdleCallback(() => void ejecutar());
    else void ejecutar();
  }, 2000);
}
