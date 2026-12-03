export const MAX_VIDEO = 100 * 1024 * 1024;
export type VideoGuardado = { original: Blob; poster: Blob; nombre: string; bytes: number; tipo: 'video/mp4' | 'video/webm' };

export function tipoVideo(nombre: string): VideoGuardado['tipo'] | null {
  const extension = nombre.toLocaleLowerCase('en').split('.').at(-1);
  return extension === 'mp4' ? 'video/mp4' : extension === 'webm' ? 'video/webm' : null;
}

export function validarTamanoVideo(size: number) {
  if (size < 12) throw new Error('El video está vacío o incompleto.');
  if (size > MAX_VIDEO) throw new Error('El video supera el límite de 100 MiB.');
}

export async function validarVideo(archivo: Pick<File, 'name' | 'size' | 'type' | 'slice'>): Promise<Blob> {
  validarTamanoVideo(archivo.size);
  const tipo = tipoVideo(archivo.name);
  if (!tipo || (archivo.type && archivo.type !== tipo)) throw new Error('Solo se aceptan videos MP4 o WebM.');
  const bytes = new Uint8Array(await archivo.slice(0, 12).arrayBuffer());
  const cabecera = String.fromCharCode(...bytes);
  const valido = tipo === 'video/mp4'
    ? cabecera.slice(4, 8) === 'ftyp'
    : bytes[0] === 0x1a && bytes[1] === 0x45 && bytes[2] === 0xdf && bytes[3] === 0xa3;
  if (!valido) throw new Error('El archivo no parece ser un video MP4 o WebM válido.');
  return archivo.slice(0, archivo.size, tipo);
}

export function formatearBytes(bytes: number): string {
  return bytes < 1024 * 1024 ? `${Math.max(1, Math.round(bytes / 1024))} KiB` : `${(bytes / (1024 * 1024)).toFixed(1)} MiB`;
}

export function pausarReproductor(estado: { documentoVisible: boolean; ventanaVisible: boolean; movimientoReducido: boolean }) {
  return !estado.documentoVisible || !estado.ventanaVisible || estado.movimientoReducido;
}

export async function crearPoster(video: HTMLVideoElement): Promise<Blob> {
  await new Promise<void>((resolve, reject) => {
    const timer = window.setTimeout(() => reject(new Error('El video no se pudo decodificar. Elige otro archivo.')), 12_000);
    video.onloadeddata = () => { clearTimeout(timer); resolve(); };
    video.onerror = () => { clearTimeout(timer); reject(new Error('El video no se pudo decodificar. Elige otro archivo.')); };
  });
  if (video.videoWidth < 1 || video.videoHeight < 1) throw new Error('El video no contiene fotogramas que se puedan mostrar.');
  const escala = Math.min(1, 1280 / video.videoWidth, 720 / video.videoHeight);
  const canvas = document.createElement('canvas');
  canvas.width = Math.max(1, Math.round(video.videoWidth * escala));
  canvas.height = Math.max(1, Math.round(video.videoHeight * escala));
  try {
    const contexto = canvas.getContext('2d');
    if (!contexto) throw new Error('No se pudo crear la miniatura del video.');
    contexto.drawImage(video, 0, 0, canvas.width, canvas.height);
    return await new Promise<Blob>((resolve, reject) => canvas.toBlob(blob => blob ? resolve(blob) : reject(new Error('No se pudo crear la miniatura del video.')), 'image/jpeg', .82));
  } finally { canvas.width = 0; canvas.height = 0; }
}
