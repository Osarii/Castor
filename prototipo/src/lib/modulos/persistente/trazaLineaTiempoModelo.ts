import { limitar, marcasTiempo, ordenarFilas } from '$lib/ui/trazaTiempo';
import type { PasoVivoCorrida } from '$lib/servicios/vistaFases';
import { agenteDelPaso, etiquetaEtapaViva } from './corridaVivaModelo';
import type { SpanTraza } from './trazaModelo';

export function incluirPasoVivo(spans: readonly SpanTraza[], paso: PasoVivoCorrida | null, origen?: number): readonly SpanTraza[] {
  if (!paso) return spans;
  const start = paso.inicio_ms - (origen ?? paso.inicio_ms);
  const agente = agenteDelPaso(paso);
  if (agente) {
    const indice = spans.findIndex(s => !s.parentId && s.kind === 'agent' && s.start >= start
      && s.agente?.nombre === agente.nombre && s.agente.rol === agente.rol);
    if (indice >= 0) {
      if (spans[indice].status !== 'running') return spans;
      return spans.map((s, i) => i === indice ? { ...s, start } : s);
    }
  }
  return [...spans, {
    id: `vivo:${paso.tipo}:${paso.inicio_ms}`,
    label: agente ? 'Invocación del agente' : etiquetaEtapaViva(paso.tipo) ?? 'Etapa en curso',
    agente, kind: agente ? 'agent' : 'io', status: 'running', start, end: start,
  }];
}

export function construirTraza(spans: readonly SpanTraza[]) {
  const ordenadas = ordenarFilas(spans);
  const padres: string[] = [];
  const grupos = new Map<string | undefined, { cantidad: number }>();
  const filas = ordenadas.map(({ span, nivel }, i) => {
    const padre = padres[nivel - 1];
    let grupo = grupos.get(padre);
    if (!grupo) grupos.set(padre, grupo = { cantidad: 0 });
    padres[nivel] = span.id;
    return { span, nivel, padre, hijos: ordenadas[i + 1]?.nivel > nivel, posicion: ++grupo.cantidad, grupo };
  });
  let inicio = Infinity, fin = -Infinity, error = false;
  for (const span of spans) {
    inicio = Math.min(inicio, span.start);
    fin = Math.max(fin, span.start, span.end);
    error ||= span.status === 'error';
  }
  return { filas, inicio: spans.length ? inicio : 0, fin: spans.length ? fin : 0, error };
}

export type FilaTraza = ReturnType<typeof construirTraza>['filas'][number];

export function aplanarTraza(filas: FilaTraza[], plegados: ReadonlySet<string>) {
  let ocultarDesde = Infinity;
  return filas.filter(({ span, nivel }) => {
    if (nivel > ocultarDesde) return false;
    ocultarDesde = plegados.has(span.id) ? nivel : Infinity;
    return true;
  });
}

export type ResultadoTraza = 'Con error' | 'Terminada';

export function escalaTraza(traza: ReturnType<typeof construirTraza>, ahora: number | undefined, resultado?: ResultadoTraza) {
  const fin = traza.filas.length ? Math.max(traza.fin, ahora ?? traza.fin) : 0;
  return { inicio: traza.inicio, fin, total: fin - traza.inicio, ahora,
    estado: ahora !== undefined ? 'En curso' : resultado ?? (traza.error ? 'Con error' : 'Terminada') };
}

export function porcentajeTraza(transcurrido: number, total: number) {
  return limitar(transcurrido / (total || 1), 1) * 100;
}

export function marcasDeRegla(total: number, ancho: number) {
  const interiores = marcasTiempo(total, limitar(Math.floor(ancho / 72), 6) || 1)
    .filter(tiempo => (1 - tiempo / total) * ancho >= 23);
  return [0, ...interiores]
    .map(tiempo => ({ tiempo, posicion: porcentajeTraza(tiempo, total) }));
}

export function barraTraza(span: SpanTraza, escala: ReturnType<typeof escalaTraza>, cabezal: number) {
  const fin = span.status === 'running' ? escala.ahora ?? span.end : span.end;
  const duracion = Math.max(0, fin - span.start);
  const inicio = span.start - escala.inicio;
  const posicion = porcentajeTraza(inicio, escala.total);
  return { duracion, posicion, ancho: porcentajeTraza(inicio + duracion, escala.total) - posicion, futura: span.start > cabezal };
}

export function tiempoInterpolado(anterior: number | undefined, destino: number, avance: number) {
  return anterior === undefined ? destino : anterior + (destino - anterior) * avance;
}

export function tramoVisible(inicio: number, fin: number, cabezal: number) {
  return {
    punto: fin <= inicio,
    visible: cabezal >= inicio,
    avance: fin > inicio ? limitar((cabezal - inicio) / (fin - inicio), 1) : Number(cabezal >= inicio),
  };
}
