// El worklet agrupa muestras antes de entregarlas al hilo de interfaz.
class CapturaPCM extends AudioWorkletProcessor {
  lote = new Float32Array(2048);
  usadas = 0;
  total = 0;
  limite = sampleRate * 60;
  terminada = false;

  constructor() {
    super();
    this.port.onmessage = () => this.terminar();
  }

  enviar() {
    if (!this.usadas) return;
    const bloque = this.usadas === this.lote.length ? this.lote : this.lote.slice(0, this.usadas);
    this.port.postMessage(bloque, [bloque.buffer]);
    this.lote = new Float32Array(2048);
    this.usadas = 0;
  }

  terminar() {
    if (this.terminada) return;
    this.terminada = true;
    this.enviar();
    this.port.postMessage('fin');
  }

  process(inputs) {
    const mono = inputs[0]?.[0];
    if (!mono || this.terminada) return !this.terminada;
    for (let i = 0; i < mono.length && this.total < this.limite; i++) {
      this.lote[this.usadas++] = mono[i];
      this.total++;
      if (this.usadas === this.lote.length) this.enviar();
    }
    if (this.total >= this.limite) this.terminar();
    return !this.terminada;
  }
}

registerProcessor('quimera-captura-pcm', CapturaPCM);
