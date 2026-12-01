import { tamanoFondo, type ImagenGuardada, type Pixeles } from './fondoImagenModelo';
import { pantallaFisica } from './fondoImagenServicio';

async function imagenAnimada(blob: Blob) {
  // Leer solo cabeceras: APNG y WebP también pueden contener animación.
  const webp = blob.type === 'image/webp';
  let posicion = webp ? 12 : 8;
  while (posicion + 12 <= blob.size) {
    const bytes = new Uint8Array(await blob.slice(posicion, posicion + 8).arrayBuffer());
    const tipo = String.fromCharCode(...(webp ? bytes.slice(0, 4) : bytes.slice(4)));
    if (tipo === 'acTL' || tipo === 'ANIM' || tipo === 'ANMF') return true;
    if (tipo === 'IDAT' || tipo === 'IEND') return false;
    const longitud = new DataView(bytes.buffer).getUint32(webp ? 4 : 0, webp);
    posicion += webp ? longitud + (longitud % 2) + 8 : longitud + 12;
  }
  return false;
}

async function lienzo(bitmap: ImageBitmap, pixeles: Pixeles, tipo = 'image/png') {
  const canvas = document.createElement('canvas');
  canvas.width = pixeles.ancho; canvas.height = pixeles.alto;
  try {
    const ctx = canvas.getContext('2d');
    if (!ctx) throw new Error('No se pudo preparar la imagen.');
    ctx.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
    return await new Promise<Blob>((resolve, reject) => canvas.toBlob(b => b ? resolve(b) : reject(new Error('No se pudo preparar la imagen.')), tipo, .92));
  } finally { canvas.width = canvas.height = 0; }
}

export async function prepararImagen(imagen: Blob, fija?: Blob): Promise<ImagenGuardada> {
  const registro: ImagenGuardada = { imagen, fija: fija ?? imagen, preparada: 1 };
  if (imagen.type === 'image/gif' && fija) return registro;
  if ((imagen.type === 'image/webp' || imagen.type === 'image/png') && await imagenAnimada(imagen)) return registro;
  const bitmap = await createImageBitmap(imagen);
  try {
    registro.original = { ancho: bitmap.width, alto: bitmap.height };
    const pantalla = pantallaFisica();
    if (imagen.type === 'image/gif') {
      if (bitmap.width * bitmap.height > 16_000_000) throw new Error('El GIF supera 16 megapíxeles.');
      if (!fija) {
        const escala = Math.min(1, 1920 / bitmap.width, 1080 / bitmap.height);
        registro.fija = await lienzo(bitmap, { ancho: Math.max(1, Math.round(bitmap.width * escala)), alto: Math.max(1, Math.round(bitmap.height * escala)) });
      }
      return registro;
    }
    const pixeles = tamanoFondo(registro.original, pantalla);
    if (pixeles.ancho === bitmap.width && pixeles.alto === bitmap.height) return registro;
    const reducida = await lienzo(bitmap, pixeles, imagen.type === 'image/jpeg' ? 'image/jpeg' : 'image/png');
    if (reducida.size < imagen.size) {
      registro.fija = reducida;
      registro.reducida = { pixeles, pantalla };
    }
    return registro;
  } finally { bitmap.close(); }
}

