import procesador from './capturaProcesador.js?url&no-inline';
import { LIMITE_DICTADO, remuestrear } from './dictadoModelo';

export type Captura = { detener: () => void; nivel: () => number };

export async function capturar(
  signal: AbortSignal,
  lista: (pcm: Float32Array | null) => void,
): Promise<Captura> {
  if (!navigator.mediaDevices?.getUserMedia) throw new Error('El micrófono no está disponible en esta ventana.');
  const stream = await navigator.mediaDevices.getUserMedia({ audio: { channelCount: 1 } });
  let audio: AudioContext | undefined;
  let nodo: AudioWorkletNode | undefined;
  let fuente: MediaStreamAudioSourceNode | undefined;
  let cerrado = false, detenerMic = false, timer: number | undefined, rms = 0;
  const detenerPistas = () => stream.getTracks().forEach(pista => pista.stop());
  const cerrar = () => {
    if (cerrado) return;
    cerrado = true;
    window.clearTimeout(timer);
    signal.removeEventListener('abort', cerrar);
    detenerPistas();
    fuente?.disconnect();
    nodo?.disconnect();
    nodo?.port.close();
    if (audio) void audio.close().catch(() => {});
  };

  try {
    signal.throwIfAborted();
    signal.addEventListener('abort', cerrar, { once: true });
    audio = new AudioContext();
    await audio.audioWorklet.addModule(procesador);
    signal.throwIfAborted();
    const frecuencia = audio.sampleRate;
    const pcm = new Float32Array(frecuencia * LIMITE_DICTADO);
    let usadas = 0;
    fuente = audio.createMediaStreamSource(stream);
    nodo = new AudioWorkletNode(audio, 'quimera-captura-pcm', {
      channelCount: 1, channelCountMode: 'explicit', outputChannelCount: [1],
    });
    const finalizar = () => {
      if (cerrado) return;
      cerrar();
      lista(remuestrear(pcm.subarray(0, usadas), frecuencia));
    };
    const fallo = () => {
      if (cerrado) return;
      cerrar();
      lista(null);
    };
    nodo.port.onmessage = ({ data }: MessageEvent<Float32Array | 'fin'>) => {
      if (cerrado) return;
      if (data === 'fin') { finalizar(); return; }
      const longitud = Math.min(data.length, pcm.length - usadas);
      pcm.set(data.subarray(0, longitud), usadas);
      usadas += longitud;
      let sum = 0;
      for (let i = 0; i < longitud; i++) sum += data[i] ** 2;
      rms = longitud ? Math.sqrt(sum / longitud) : 0;
    };
    nodo.onprocessorerror = fallo;
    stream.getAudioTracks().forEach(pista => pista.addEventListener('ended', fallo, { once: true }));
    // El worklet emite silencio. La conexión mantiene el procesamiento activo en WebKit.
    fuente.connect(nodo).connect(audio.destination);
    await audio.resume();
    signal.throwIfAborted();

    function detener() {
      if (cerrado || detenerMic) return;
      detenerMic = true;
      window.clearTimeout(timer);
      detenerPistas();
      nodo?.port.postMessage('fin');
      timer = window.setTimeout(finalizar, 250);
    }
    timer = window.setTimeout(detener, LIMITE_DICTADO * 1000);
    return { detener, nivel: () => rms };
  } catch (error) {
    cerrar();
    throw error;
  }
}
