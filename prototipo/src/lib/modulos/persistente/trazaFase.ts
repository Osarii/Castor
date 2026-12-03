import type { PasoActividadRust } from '$lib/servicios/vistaFases';
import { etiquetaInvocacion } from './trazaModelo';
import { leerLlamadas } from './trazaEventos';

export const INTERVALO_ACTIVIDAD_MS = 1_000;
export const LIMITE_LLAMADAS_FASE = 24;

export function puedeConsultarActividad(ahora: number, ultimaConsulta: number) {
  return ahora - ultimaConsulta >= INTERVALO_ACTIVIDAD_MS;
}

interface LlamadaFase {
  id: number;
  etiqueta: string;
  inicio?: number;
  fin?: number;
  duracion?: number;
  tokens?: number;
  error?: boolean;
  cerrada?: boolean;
  tokensParciales?: boolean;
}

interface Invocacion {
  llamada: LlamadaFase;
  turno?: LlamadaFase;
  turnos: number;
  tokensTurnos?: number;
  turnosSinTokens?: boolean;
  subagentes: Map<string, LlamadaFase>;
}

const marca = (valor?: number | null) => typeof valor === 'number' && Number.isFinite(valor) && valor >= 0 ? valor : undefined;
const duracion = (inicio?: number, fin?: number) =>
  inicio != null && fin != null ? Math.max(0, fin - inicio) : undefined;

/** Una misión pertenece a una fase. Los intentos del motor se consultan por su propia misión. */
export class TrazaFase {
  private invocaciones = new Map<string, Invocacion>();
  private recientes: LlamadaFase[] = [];
  private principales = new Set<string>();
  private cantidad = 0;
  private tokens?: number;
  private sinTokens = 0;
  private inicio?: number;
  private fin?: number;
  private duracionMedida?: number;

  agregar(pasos: readonly PasoActividadRust[]) {
    for (const paso of pasos) {
      if (paso.tipo !== 'salida' && paso.tipo !== 'fin') continue;
      const ts = marca(paso.ts);
      if (ts != null) {
        if (paso.tipo === 'salida') this.inicio = Math.min(this.inicio ?? ts, ts);
        this.fin = Math.max(this.fin ?? ts, ts);
      }
      let inv = this.invocaciones.get(paso.titulo);
      if (!inv) {
        const etiqueta = etiquetaInvocacion(paso.titulo);
        this.principales.add(etiqueta);
        const llamada = this.nueva(etiqueta, paso.tipo === 'salida' ? ts : undefined);
        inv = { llamada, turnos: 0, subagentes: new Map() };
        this.invocaciones.set(paso.titulo, inv);
      }
      const { llamada } = inv;
      if (paso.tipo === 'fin') {
        llamada.cerrada = true;
        llamada.fin = ts;
        llamada.duracion = marca(paso.duracion_ms) ?? llamada.duracion;
        llamada.error ||= paso.fallo || (paso.codigo_salida != null ? paso.codigo_salida !== 0 : Boolean(paso.cuerpo));
        if (llamada.tokensParciales) llamada.tokensParciales = Boolean(inv.turnosSinTokens || inv.turno);
        if (llamada.tokens == null || llamada.tokensParciales) this.sinTokens++;
        if (llamada.tokens != null) this.tokens = (this.tokens ?? 0) + llamada.tokens;
        const medida = llamada.duracion ?? duracion(llamada.inicio, ts);
        if (medida != null) this.duracionMedida = Math.max(this.duracionMedida ?? 0, medida);
        this.invocaciones.delete(paso.titulo);
        continue;
      }
      for (const evento of leerLlamadas(paso.cuerpo ?? '')) {
        switch (evento.tipo) {
          case 'total':
            if (evento.tokens != null) {
              llamada.tokens = evento.tokens;
              llamada.tokensParciales = false;
            }
            llamada.duracion = marca(evento.duracion) ?? llamada.duracion;
            llamada.error ||= evento.error;
            break;
          case 'turno-inicio':
            if (!inv.turno) inv.turno = this.nueva(`${llamada.etiqueta} · turno de modelo`, ts);
            break;
          case 'turno-fin': {
            if (!inv.turno && inv.turnos > 0) break;
            const turno = inv.turno ?? this.nueva(`${llamada.etiqueta} · turno de modelo`);
            Object.assign(turno, { fin: ts, cerrada: true, duracion: marca(evento.duracion), tokens: evento.tokens, error: evento.error });
            if (turno.tokens != null) inv.tokensTurnos = (inv.tokensTurnos ?? 0) + turno.tokens;
            else inv.turnosSinTokens = true;
            if (llamada.tokensParciales !== false) {
              llamada.tokens = inv.tokensTurnos;
              llamada.tokensParciales = true;
            }
            inv.turnos++;
            inv.turno = undefined;
            break;
          }
          case 'subagente-inicio':
            if (inv.subagentes.has(evento.id)) break;
            if (inv.subagentes.size >= LIMITE_LLAMADAS_FASE) {
              // shortcut: retiene los subagentes más recientes, ampliar si se pagina el historial.
              const anterior = inv.subagentes.keys().next().value;
              if (anterior !== undefined) inv.subagentes.delete(anterior);
            }
            inv.subagentes.set(evento.id, this.nueva(evento.detalle ? `Subagente · ${evento.detalle}` : 'Subagente', ts));
            break;
          case 'subagente-fin': {
            const subagente = inv.subagentes.get(evento.id);
            if (subagente && !subagente.cerrada) Object.assign(subagente, { fin: ts, cerrada: true, error: evento.error });
            break;
          }
        }
      }
    }
  }

  instantanea(activa: boolean, ahora: number) {
    let tokens = this.tokens;
    let tokensParciales = this.sinTokens > 0;
    let duracionMedida = this.duracionMedida;
    const enCurso = new Set<number>();
    for (const { llamada, turno } of this.invocaciones.values()) {
      if (llamada.tokens == null || llamada.tokensParciales) tokensParciales = true;
      if (llamada.tokens != null) tokens = (tokens ?? 0) + llamada.tokens;
      if (llamada.duracion != null) duracionMedida = Math.max(duracionMedida ?? 0, llamada.duracion);
      if (activa) {
        enCurso.add(llamada.id);
        if (turno) enCurso.add(turno.id);
      }
    }
    const observado = duracion(this.inicio, activa && this.inicio != null ? Math.max(this.fin ?? ahora, ahora) : this.fin);
    return {
      agentes: [...this.principales],
      tokens, tokensParciales,
      duracion: duracionMedida == null ? observado : Math.max(duracionMedida, observado ?? 0),
      omitidas: this.cantidad - this.recientes.length,
      llamadas: this.recientes.map(l => ({
        id: l.id, etiqueta: l.etiqueta, tokens: l.tokens, tokensParciales: l.tokensParciales,
        duracion: l.duracion ?? duracion(l.inicio, enCurso.has(l.id) ? ahora : l.fin),
        estado: l.error ? 'Falló' : l.cerrada ? 'Terminó' : enCurso.has(l.id) ? 'En curso' : 'Sin cierre registrado',
      })),
    };
  }

  private nueva(etiqueta: string, inicio?: number) {
    const llamada: LlamadaFase = { id: ++this.cantidad, etiqueta, inicio };
    this.recientes.push(llamada);
    if (this.recientes.length > LIMITE_LLAMADAS_FASE) this.recientes.shift();
    return llamada;
  }
}
