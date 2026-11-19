/* ============================================================
   Castor · Grabador robusto para celulares (Android y iPhone)
   - MediaRecorder con selección de formato:
     audio/webm;codecs=opus (Android) / audio/mp4 (iPhone/Safari).
   - Manejo claro de permiso denegado, sin micrófono e interrupciones.
   - Guardado automático en IndexedDB para no perder el audio.
   ============================================================ */
import { borrarGrabacion, guardarGrabacion, obtenerGrabacion } from './almacen.js';

const BARRAS_TOTAL = 32;

export function elegirFormatoAudio() {
  if (typeof MediaRecorder === 'undefined' || typeof MediaRecorder.isTypeSupported !== 'function') {
    return '';
  }
  const candidatos = [
    'audio/webm;codecs=opus',
    'audio/webm',
    'audio/mp4;codecs=mp4a.40.2',
    'audio/mp4',
  ];
  return candidatos.find((tipo) => MediaRecorder.isTypeSupported(tipo)) || '';
}

function formatearTiempo(seg) {
  const s = Math.max(0, Math.floor(seg));
  return String(Math.floor(s / 60)).padStart(2, '0') + ':' + String(s % 60).padStart(2, '0');
}

function describirErrorMicrofono(err) {
  if (!window.isSecureContext) {
    return 'El micrófono exige HTTPS (o localhost). Puedes revisar el resumen de ejemplo.';
  }
  const nombre = err && err.name ? err.name : '';
  if (nombre === 'NotAllowedError' || nombre === 'PermissionDeniedError' || nombre === 'SecurityError') {
    return 'Permiso de micrófono denegado. Actívalo en los ajustes del navegador para grabar.';
  }
  if (nombre === 'NotFoundError' || nombre === 'DevicesNotFoundError' || nombre === 'OverconstrainedError') {
    return 'No se encontró un micrófono en este dispositivo.';
  }
  if (nombre === 'NotReadableError' || nombre === 'AbortError') {
    return 'El micrófono está ocupado por otra aplicación. Cierra la otra app e intenta de nuevo.';
  }
  return 'No se pudo iniciar el micrófono. Puedes continuar con el resumen de ejemplo.';
}

/**
 * Inicializa el grabador en la pantalla 1.
 * @param {{
 *   onda: HTMLElement,
 *   tiempo: HTMLElement,
 *   btnRec: HTMLButtonElement,
 *   recIco: SVGElement,
 *   ayuda: HTMLElement,
 *   avisoError: HTMLElement,
 *   btnSiguiente: HTMLButtonElement
 * }} ui
 */
export function iniciarGrabador(ui) {
  ui.onda.innerHTML = '';
  for (let i = 0; i < BARRAS_TOTAL; i++) {
    ui.onda.appendChild(document.createElement('i'));
  }
  const barras = Array.from(ui.onda.children);

  let activo = false;
  let inicioMs = 0;
  let duracionSeg = 0;
  let tmr = 0;
  let raf = 0;
  let stream = null;
  let audioCtx = null;
  let analyser = null;
  let recorder = null;
  let fragmentos = [];
  let mimeActual = '';
  let borradorActual = null;
  let detenidoPorInterrupcion = false;

  function pintarOnda(valores) {
    for (let i = 0; i < barras.length; i++) {
      barras[i].style.height = Math.max(4, valores[i] * 52) + 'px';
    }
  }

  function reposo() {
    pintarOnda(barras.map(() => 0.08));
  }

  function mostrarError(msg) {
    ui.avisoError.textContent = msg;
    ui.avisoError.hidden = !msg;
  }

  function actualizarBoton(grabando) {
    activo = grabando;
    ui.btnRec.classList.toggle('on', grabando);
    ui.btnRec.setAttribute('aria-pressed', String(grabando));
    ui.btnRec.setAttribute('aria-label', grabando ? 'Detener grabación' : 'Empezar a grabar');
    ui.recIco.innerHTML = grabando
      ? '<rect x="6" y="6" width="12" height="12" rx="2" fill="currentColor"/>'
      : '<rect x="9" y="3" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0M12 18v3"/>';
  }

  function bucleOnda() {
    if (!analyser) return;
    const datos = new Uint8Array(analyser.frequencyBinCount);
    const paso = () => {
      if (!activo || !analyser) return;
      analyser.getByteFrequencyData(datos);
      pintarOnda(barras.map((_, i) => datos[Math.floor((i * datos.length) / BARRAS_TOTAL / 2)] / 255));
      raf = requestAnimationFrame(paso);
    };
    paso();
  }

  async function persistirFragmentos() {
    if (fragmentos.length === 0) return;
    const tipo = mimeActual || (fragmentos[0] && fragmentos[0].type) || 'audio/webm';
    const blob = new Blob(fragmentos, { type: tipo });
    if (blob.size === 0) return;
    borradorActual = {
      blob,
      mimeType: tipo,
      duracionSeg: Math.max(1, duracionSeg),
      fecha: Date.now(),
    };
    await guardarGrabacion(borradorActual);
  }

  function liberarRecursos() {
    clearInterval(tmr);
    cancelAnimationFrame(raf);
    tmr = 0;
    raf = 0;
    if (stream) {
      stream.getTracks().forEach((tr) => {
        tr.onended = null;
        tr.onmute = null;
        tr.stop();
      });
      stream = null;
    }
    if (audioCtx) {
      audioCtx.close().catch(() => {});
      audioCtx = null;
    }
    analyser = null;
    reposo();
  }

  async function detener(motivoInterrupcion) {
    if (!activo) return;
    detenidoPorInterrupcion = Boolean(motivoInterrupcion);
    duracionSeg = Math.max(1, Math.floor((Date.now() - inicioMs) / 1000));
    actualizarBoton(false);

    if (recorder && recorder.state !== 'inactive') {
      await new Promise((resolve) => {
        const rec = recorder;
        const listo = () => {
          rec.removeEventListener('stop', listo);
          resolve();
        };
        rec.addEventListener('stop', listo);
        try {
          rec.stop();
        } catch {
          resolve();
        }
      });
    }
    recorder = null;
    liberarRecursos();
    await persistirFragmentos();

    if (detenidoPorInterrupcion) {
      ui.ayuda.textContent = motivoInterrupcion + ' Tu audio (' + formatearTiempo(duracionSeg) + ') se guardó.';
    } else {
      ui.ayuda.textContent = 'Audio guardado localmente (' + formatearTiempo(duracionSeg) + '). Continúa al resumen.';
    }
    ui.btnSiguiente.textContent = 'Siguiente: revisar resumen';
  }

  async function empezar() {
    mostrarError('');
    if (!window.isSecureContext || !navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
      mostrarError(describirErrorMicrofono(null));
      return;
    }

    try {
      stream = await navigator.mediaDevices.getUserMedia({
        audio: { echoCancellation: true, noiseSuppression: true },
      });
    } catch (err) {
      mostrarError(describirErrorMicrofono(err));
      return;
    }

    const pista = stream.getAudioTracks()[0];
    if (pista) {
      const manejarInterrupcion = () => {
        if (activo) {
          detener('Grabación pausada por una interrupción del micrófono.');
        }
      };
      pista.onended = manejarInterrupcion;
      pista.onmute = manejarInterrupcion;
    }

    try {
      const Ctx = window.AudioContext || window.webkitAudioContext;
      if (Ctx) {
        audioCtx = new Ctx();
        analyser = audioCtx.createAnalyser();
        analyser.fftSize = 256;
        audioCtx.createMediaStreamSource(stream).connect(analyser);
      }
    } catch {
      audioCtx = null;
      analyser = null;
    }

    fragmentos = [];
    mimeActual = elegirFormatoAudio();
    try {
      const opciones = mimeActual ? { mimeType: mimeActual } : undefined;
      recorder = typeof MediaRecorder !== 'undefined' ? new MediaRecorder(stream, opciones) : null;
    } catch {
      recorder = typeof MediaRecorder !== 'undefined' ? new MediaRecorder(stream) : null;
      mimeActual = '';
    }

    if (recorder) {
      recorder.ondataavailable = (ev) => {
        if (ev.data && ev.data.size > 0) {
          fragmentos.push(ev.data);
          duracionSeg = Math.max(1, Math.floor((Date.now() - inicioMs) / 1000));
          persistirFragmentos();
        }
      };
      recorder.onerror = () => {
        if (activo) detener('Hubo una interrupción al grabar.');
      };
      recorder.start(2000);
    }

    inicioMs = Date.now();
    duracionSeg = 0;
    ui.tiempo.textContent = '00:00';
    actualizarBoton(true);
    ui.ayuda.textContent = 'Grabando… toca el botón para terminar';
    tmr = setInterval(() => {
      duracionSeg = Math.floor((Date.now() - inicioMs) / 1000);
      ui.tiempo.textContent = formatearTiempo(duracionSeg);
    }, 250);
    bucleOnda();
  }

  ui.btnRec.addEventListener('click', () => {
    if (activo) {
      detener('');
    } else {
      empezar();
    }
  });

  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden' && activo) {
      if (recorder && recorder.state === 'recording') {
        try {
          recorder.requestData();
        } catch {
          // Algunos navegadores ignoran requestData al pasar a segundo plano.
        }
      }
      detener('Grabación detenida al salir de la página.');
    }
  });

  window.addEventListener('pagehide', () => {
    if (activo) {
      persistirFragmentos();
      liberarRecursos();
    }
  });

  reposo();

  // Recupera borrador guardado en IndexedDB si el empresario cerró la página antes de publicar.
  obtenerGrabacion().then((previo) => {
    if (!previo || activo) return;
    borradorActual = previo;
    duracionSeg = previo.duracionSeg || 0;
    ui.tiempo.textContent = formatearTiempo(duracionSeg);
    ui.ayuda.textContent =
      'Recuperamos tu grabación guardada (' + formatearTiempo(duracionSeg) + '). Toca el botón si quieres grabar otra.';
    ui.btnSiguiente.textContent = 'Siguiente: revisar resumen';
  });

  return {
    detenerSiActivo: () => (activo ? detener('') : Promise.resolve()),
    obtenerBorrador: () => borradorActual,
    limpiarBorrador: async () => {
      borradorActual = null;
      fragmentos = [];
      duracionSeg = 0;
      ui.tiempo.textContent = '00:00';
      ui.ayuda.textContent = 'Toca el botón para grabar';
      ui.btnSiguiente.textContent = 'Siguiente: ver resumen de ejemplo';
      mostrarError('');
      await borrarGrabacion();
    },
  };
}
