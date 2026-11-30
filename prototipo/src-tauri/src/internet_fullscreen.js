// WebKit no debe trasladar la webview hija a una ventana de fullscreen.
// shortcut: ocupa el viewport de cada frame; revisar cuando Tauri exponga las transiciones nativas.
(() => {
  let actual = null;
  let restaurar = () => {};
  const emitir = (elemento, entrando) => {
    for (const tipo of ['fullscreenchange', 'webkitfullscreenchange']) {
      elemento.dispatchEvent(new Event(tipo, { bubbles: true }));
    }
    if (elemento instanceof HTMLVideoElement) {
      elemento.dispatchEvent(new Event(entrando ? 'webkitbeginfullscreen' : 'webkitendfullscreen'));
    }
  };
  const salir = () => {
    if (actual) {
      const anterior = actual;
      actual = null;
      restaurar();
      emitir(anterior, false);
    }
    return Promise.resolve();
  };
  const entrar = function () {
    if (!this.isConnected || document.hidden) {
      return Promise.reject(new TypeError('El reproductor no está visible.'));
    }
    if (actual === this) return Promise.resolve();
    salir();
    const elemento = this;
    const estilos = [];
    const aplicar = (nodo, reglas) => {
      estilos.push([nodo, nodo.getAttribute('style')]);
      for (const [propiedad, valor] of Object.entries(reglas)) nodo.style.setProperty(propiedad, valor, 'important');
    };
    // Conserva el nodo (y la reproducción) incluso en WebKit sin Popover API.
    for (let padre = elemento.parentElement; padre; padre = padre.parentElement) {
      aplicar(padre, { transform: 'none', translate: 'none', rotate: 'none', scale: 'none',
        perspective: 'none', filter: 'none', 'backdrop-filter': 'none', contain: 'none',
        'content-visibility': 'visible', 'will-change': 'auto', overflow: 'visible',
        'clip-path': 'none', clip: 'auto', isolation: 'auto', 'z-index': 'auto' });
    }
    aplicar(elemento, { position: 'fixed', inset: '0', width: '100vw', height: '100vh',
      'min-width': '0', 'min-height': '0', 'max-width': 'none', 'max-height': 'none',
      margin: '0', transform: 'none', 'z-index': '2147483647', background: 'black' });
    restaurar = () => {
      for (const [nodo, estilo] of estilos.reverse()) {
        if (estilo === null) nodo.removeAttribute('style');
        else nodo.setAttribute('style', estilo);
      }
    };
    actual = elemento;
    emitir(elemento, true);
    return Promise.resolve();
  };
  for (const nombre of ['requestFullscreen', 'webkitRequestFullscreen', 'webkitRequestFullScreen']) {
    Object.defineProperty(Element.prototype, nombre, { configurable: true, writable: true, value: entrar });
  }
  for (const nombre of ['exitFullscreen', 'webkitExitFullscreen', 'webkitCancelFullScreen']) {
    Object.defineProperty(document, nombre, { configurable: true, value: salir });
  }
  for (const nombre of ['fullscreenElement', 'webkitFullscreenElement', 'webkitCurrentFullScreenElement']) {
    Object.defineProperty(document, nombre, { configurable: true, get: () => actual });
  }
  for (const nombre of ['fullscreenEnabled', 'webkitFullscreenEnabled']) {
    Object.defineProperty(document, nombre, { configurable: true, get: () => true });
  }
  Object.defineProperty(document, 'webkitIsFullScreen', { configurable: true, get: () => !!actual });
  for (const nombre of ['webkitEnterFullscreen', 'webkitEnterFullScreen']) {
    Object.defineProperty(HTMLVideoElement.prototype, nombre, { configurable: true, writable: true, value: entrar });
  }
  for (const nombre of ['webkitExitFullscreen', 'webkitExitFullScreen']) {
    Object.defineProperty(HTMLVideoElement.prototype, nombre, { configurable: true, writable: true, value: salir });
  }
  Object.defineProperty(HTMLVideoElement.prototype, 'webkitDisplayingFullscreen', {
    configurable: true, get() { return actual === this; },
  });
  document.addEventListener('keydown', evento => {
    if (evento.key === 'Escape' && actual) {
      evento.preventDefault();
      evento.stopImmediatePropagation();
      salir();
    }
  }, true);
  document.addEventListener('visibilitychange', () => { if (document.hidden) salir(); });
  // El control nativo omite requestFullscreen; se conserva el control de YouTube.
  document.addEventListener('DOMContentLoaded', () => {
    const estilo = document.createElement('style');
    estilo.textContent = 'video::-webkit-media-controls-fullscreen-button { display: none !important; }';
    document.head?.append(estilo);
  }, { once: true });
})();
