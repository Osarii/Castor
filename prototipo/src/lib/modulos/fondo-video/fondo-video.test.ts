import { describe, expect, test } from 'bun:test';
import { IDBFactory } from 'fake-indexeddb';
import { MAX_VIDEO, validarTamanoVideo, tipoVideo, validarVideo, pausarReproductor, type VideoGuardado } from './modelo';
import { borrarVideo, guardarVideo, leerVideo } from './almacenamiento';

function archivo(nombre: string, tipo: string, cabecera: number[], size = 12): File {
  const bytes = Uint8Array.from(cabecera);
  return {
    name: nombre, type: tipo, size,
    slice: (start = 0, end = size, mime = tipo) => new Blob([bytes.slice(start, end)], { type: mime }),
  } as File;
}

function almacen() { return new IDBFactory(); }

describe('fondo-video', () => {
  test('acepta el límite de 100 MiB y rechaza los archivos mayores', () => {
    expect(() => validarTamanoVideo(MAX_VIDEO)).not.toThrow();
    expect(() => validarTamanoVideo(MAX_VIDEO + 1)).toThrow('100 MiB');
    expect(() => validarTamanoVideo(0)).toThrow('incompleto');
  });

  test('admite únicamente MP4/WebM con cabecera correspondiente', async () => {
    expect(tipoVideo('paisaje.MP4')).toBe('video/mp4');
    expect(tipoVideo('paisaje.webm')).toBe('video/webm');
    expect(tipoVideo('paisaje.mov')).toBeNull();
    const mp4 = await validarVideo(archivo('fondo.mp4', 'video/mp4', [0, 0, 0, 0, 0x66, 0x74, 0x79, 0x70, 0, 0, 0, 0]));
    const webm = await validarVideo(archivo('fondo.webm', 'video/webm', [0x1a, 0x45, 0xdf, 0xa3, 0, 0, 0, 0, 0, 0, 0, 0]));
    expect(mp4.type).toBe('video/mp4');
    expect(webm.type).toBe('video/webm');
    await expect(validarVideo(archivo('imagen.mp4', 'video/mp4', [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]))).rejects.toThrow('válido');
    await expect(validarVideo(archivo('archivo.avi', 'video/avi', [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]))).rejects.toThrow('MP4 o WebM');
    await expect(validarVideo(archivo('video.mp4', 'video/webm', [0, 0, 0, 0, 0x66, 0x74, 0x79, 0x70, 0, 0, 0, 0]))).rejects.toThrow('MP4 o WebM');
  });

  test('guarda, recupera, reemplaza y elimina el original y el poster en IndexedDB', async () => {
    const factory = almacen();
    const primero: VideoGuardado = { original: new Blob(['video'], { type: 'video/mp4' }), poster: new Blob(['poster-1'], { type: 'image/jpeg' }), nombre: 'uno.mp4', bytes: 5, tipo: 'video/mp4' };
    const segundo: VideoGuardado = { ...primero, poster: new Blob(['poster-2'], { type: 'image/jpeg' }), nombre: 'dos.mp4' };
    await guardarVideo(primero, factory);
    expect((await leerVideo(factory))?.nombre).toBe('uno.mp4');
    await guardarVideo(segundo, factory);
    expect(await (await leerVideo(factory))?.poster.text()).toBe('poster-2');
    await borrarVideo(factory);
    expect(await leerVideo(factory)).toBeUndefined();
  });

  test('pausa al ocultar la app, minimizar las ventanas o activar movimiento reducido', () => {
    expect(pausarReproductor({ documentoVisible: true, ventanaVisible: true, movimientoReducido: false })).toBe(false);
    expect(pausarReproductor({ documentoVisible: false, ventanaVisible: true, movimientoReducido: false })).toBe(true);
    expect(pausarReproductor({ documentoVisible: true, ventanaVisible: false, movimientoReducido: false })).toBe(true);
    expect(pausarReproductor({ documentoVisible: true, ventanaVisible: true, movimientoReducido: true })).toBe(true);
  });
});
