export type Voz = { estado: 'reposo' | 'preparando' | 'escuchando' | 'transcribiendo' | 'consentimiento'; texto: string; error: string };
type Operacion = 'iniciar' | 'detener' | 'cancelar' | 'estado';
export type PuenteVoz = (operacion: Operacion, id: number, aceptar: boolean) => Promise<Voz>;

// Solo sondea durante el dictado y su breve finalización, sin trabajo al arrancar.
export class Dictado {
  activo = false;
  private id = 0;
  private turno = 0;
  private finalizando = false;
  private timer?: ReturnType<typeof setTimeout>;
  private limite?: ReturnType<typeof setTimeout>;
  constructor(private puente: PuenteVoz, private mostrar: (voz: Voz, terminado: boolean) => void) {}

  iniciar(aceptar: boolean) {
    if (this.activo) return;
    this.activo = true;
    this.id = Math.max(Date.now(), this.id + 1);
    const turno = ++this.turno, id = this.id;
    this.mostrar({ estado: 'preparando', texto: '', error: '' }, false);
    this.limite = setTimeout(() => { void this.detener(); }, 30_000);
    void this.leer('iniciar', turno, id, aceptar);
  }
  private async leer(operacion: Operacion, turno: number, id: number, aceptar = false) {
    try {
      const voz = await this.puente(operacion, id, aceptar);
      if (turno !== this.turno || !this.activo) return;
      const terminado = voz.estado === 'reposo' || voz.estado === 'consentimiento';
      if (terminado) this.limpiar();
      this.mostrar(voz, terminado);
      if (!terminado) this.timer = setTimeout(() => { void this.leer('estado', turno, id); }, 150);
    } catch (error) {
      if (turno !== this.turno) return;
      this.limpiar();
      void this.puente('cancelar', id, false).catch(() => {});
      this.mostrar({ estado: 'reposo', texto: '', error: String(error) }, true);
    }
  }
  private limpiar() {
    this.activo = false;
    this.finalizando = false;
    clearTimeout(this.timer); clearTimeout(this.limite);
  }
  async detener(descartar = false) {
    if (!this.activo) {
      if (descartar && this.id) await this.puente('cancelar', this.id, false).catch(() => {});
      return;
    }
    if (this.finalizando && !descartar) return;
    const id = this.id, turno = ++this.turno;
    clearTimeout(this.timer); clearTimeout(this.limite);
    if (!descartar) {
      this.finalizando = true;
      this.mostrar({ estado: 'transcribiendo', texto: '', error: '' }, false);
      this.limite = setTimeout(() => { void this.detener(true); }, 4_000);
      await this.leer('detener', turno, id);
    } else {
      this.limpiar();
      this.mostrar({ estado: 'reposo', texto: '', error: '' }, false);
      try { await this.puente('cancelar', id, false); }
      catch { if (turno === this.turno) this.mostrar({ estado: 'reposo', texto: '', error: 'No se pudo confirmar el cierre del micrófono. El límite nativo es de 30 segundos; ocultar la app también lo detiene.' }, false); }
    }
  }
}
