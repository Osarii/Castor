import { borrarVideo, leerVideo } from './almacenamiento';
import type { VideoGuardado } from './modelo';

const CLAVE_ACTIVO = 'quimera-fondo-video-activo-v1';
export const videoFondo = $state({ registro: null as VideoGuardado | null, url: '', posterUrl: '', activo: false, error: '', cargando: false });
let iniciado = false;

function liberar() {
  if (videoFondo.url) URL.revokeObjectURL(videoFondo.url);
  if (videoFondo.posterUrl) URL.revokeObjectURL(videoFondo.posterUrl);
  videoFondo.url = ''; videoFondo.posterUrl = '';
}

export async function iniciarVideoFondo() {
  if (iniciado) return;
  iniciado = true; videoFondo.cargando = true;
  try {
    const registro = await leerVideo();
    if (registro) asignar(registro);
    try { videoFondo.activo = localStorage.getItem(CLAVE_ACTIVO) === '1' && !!registro; } catch { videoFondo.activo = false; }
  } catch (e) { videoFondo.error = e instanceof Error ? e.message : 'No se pudo cargar el video.'; }
  finally { videoFondo.cargando = false; }
}

function asignar(registro: VideoGuardado) {
  liberar();
  videoFondo.registro = registro;
  videoFondo.url = URL.createObjectURL(registro.original);
  videoFondo.posterUrl = URL.createObjectURL(registro.poster);
  videoFondo.error = '';
}

export function actualizarVideoFondo(registro: VideoGuardado) { asignar(registro); }

export async function fijarVideoActivo(activo: boolean) {
  await iniciarVideoFondo();
  if (activo && !videoFondo.registro) throw new Error('Primero elige un video de fondo.');
  videoFondo.activo = activo;
  try { localStorage.setItem(CLAVE_ACTIVO, activo ? '1' : '0'); }
  catch { videoFondo.error = 'No se pudo guardar la preferencia del video.'; throw new Error(videoFondo.error); }
}

export async function quitarVideoFondo() {
  await borrarVideo();
  liberar(); videoFondo.registro = null; videoFondo.error = '';
  videoFondo.activo = false;
  try { localStorage.setItem(CLAVE_ACTIVO, '0'); } catch { /* El video ya quedó eliminado del almacenamiento local. */ }
}

export function cerrarVideoFondo() { liberar(); iniciado = false; }
