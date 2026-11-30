import { expect, test } from 'bun:test';

const script = await Bun.file(new URL('../../../../src-tauri/src/internet_fullscreen.js', import.meta.url)).text();

// Ejecuta el script inyectado, sin WebKit ni un navegador de pruebas.
function marco() {
  class Elemento extends EventTarget {
    isConnected = true;
    parentElement: Elemento | null = null;
    atributos = new Map<string, string>();
    style = { setProperty: (k: string, v: string, prioridad: string) => {
      this.setAttribute('style', `${this.getAttribute('style') ?? ''}${k}:${v}!${prioridad};`);
    } };
    getAttribute(k: string) { return this.atributos.get(k) ?? null; }
    setAttribute(k: string, v: string) { this.atributos.set(k, v); }
    removeAttribute(k: string) { this.atributos.delete(k); }
  }
  class Video extends Elemento {}
  const doc = Object.assign(new EventTarget(), {
    hidden: false,
    head: { append() {} },
    createElement: () => ({ textContent: '' }),
  });
  new Function('document', 'Element', 'HTMLVideoElement', script)(doc, Elemento, Video);
  type Reproductor = Elemento & {
    requestFullscreen(): Promise<void>;
    webkitRequestFullScreen(): Promise<void>;
    webkitEnterFullscreen(): Promise<void>;
    webkitExitFullscreen(): Promise<void>;
    webkitDisplayingFullscreen: boolean;
  };
  return {
    doc: doc as typeof doc & { fullscreenElement: Elemento | null; exitFullscreen(): Promise<void> },
    elemento: () => new Elemento() as Reproductor,
    video: () => new Video() as Reproductor,
  };
}

test('fullscreen llena el panel sin mover nodos y restaura estilos y eventos al salir', async () => {
  const { doc, elemento } = marco();
  const padre = elemento(), video = elemento();
  padre.setAttribute('style', 'transform:scale(.8);overflow:hidden');
  video.parentElement = padre;
  const cambios: unknown[] = [];
  video.addEventListener('fullscreenchange', () => cambios.push(doc.fullscreenElement));
  await video.requestFullscreen();
  expect(doc.fullscreenElement).toBe(video);
  expect(video.parentElement).toBe(padre);
  expect(video.getAttribute('style')).toContain('width:100vw!important');
  expect(padre.getAttribute('style')).toContain('transform:none!important');
  await doc.exitFullscreen();
  expect(doc.fullscreenElement).toBeNull();
  expect(video.getAttribute('style')).toBeNull();
  expect(padre.getAttribute('style')).toBe('transform:scale(.8);overflow:hidden');
  expect(cambios).toEqual([video, null]);
  await doc.exitFullscreen();
  expect(cambios).toHaveLength(2);
});

test('API de vídeo WebKit, reemplazo de reproductor y Escape vuelven a la página', async () => {
  const { doc, video } = marco();
  const primero = video(), segundo = video();
  const eventos: string[] = [];
  primero.addEventListener('webkitbeginfullscreen', () => eventos.push('entró'));
  primero.addEventListener('webkitendfullscreen', () => eventos.push('salió'));
  await primero.webkitEnterFullscreen();
  await primero.webkitEnterFullscreen();
  expect(primero.webkitDisplayingFullscreen).toBe(true);
  await segundo.webkitRequestFullScreen();
  expect(primero.webkitDisplayingFullscreen).toBe(false);
  expect(primero.getAttribute('style')).toBeNull();
  expect(eventos).toEqual(['entró', 'salió']);
  const escape = Object.assign(new Event('keydown', { cancelable: true }), { key: 'Escape' });
  doc.dispatchEvent(escape);
  expect(escape.defaultPrevented).toBe(true);
  expect(doc.fullscreenElement).toBeNull();
  expect(segundo.getAttribute('style')).toBeNull();
  await primero.webkitEnterFullscreen();
  await primero.webkitExitFullscreen();
  expect(doc.fullscreenElement).toBeNull();
  expect(primero.getAttribute('style')).toBeNull();
});

test('ocultar el documento sale; un frame nuevo no hereda fullscreen ni restaura el anterior', async () => {
  const anterior = marco(), nuevo = marco();
  const video = anterior.video();
  await video.webkitEnterFullscreen();
  const siguiente = nuevo.elemento();
  await siguiente.requestFullscreen();
  anterior.doc.hidden = true;
  anterior.doc.dispatchEvent(new Event('visibilitychange'));
  expect(anterior.doc.fullscreenElement).toBeNull();
  expect(nuevo.doc.fullscreenElement).toBe(siguiente);
  await expect(video.requestFullscreen()).rejects.toThrow('no está visible');
  anterior.doc.hidden = false;
  video.isConnected = false;
  await expect(video.requestFullscreen()).rejects.toThrow('no está visible');
  await nuevo.doc.exitFullscreen();
});
