import type { SpanTraza } from '$lib/modulos/persistente/trazaModelo';

export const ALTO_FILA = 40;
const NICE_TICKS = [50, 100, 250, 500, 1000, 2000, 2500, 5000, 10_000, 15_000, 30_000, 60_000,
  120_000, 300_000, 600_000, 900_000, 1_800_000, 3_600_000, 7_200_000, 14_400_000, 28_800_000, 86_400_000];
const formatoTokens = new Intl.NumberFormat('es-CR');
export const limitar = (v: number, max: number) => Math.min(max, Math.max(0, v));

export function marcasTiempo(total: number, maximo = 6) {
  const intervalo = NICE_TICKS.find(t => total / t <= maximo) ?? Math.ceil(total / (maximo * 86_400_000)) * 86_400_000;
  const marcas = [];
  for (let t = intervalo; t < total; t += intervalo) marcas.push(t);
  return marcas;
}

export function reproducirHitos(hitos: readonly number[], desde: number, avanzar: (tiempo: number) => void, terminar: () => void) {
  let indice = hitos.findIndex(hito => hito > desde);
  if (indice < 0) { terminar(); return; }
  const inicio = performance.now();
  let temporizador: ReturnType<typeof setTimeout>;
  function programar() {
    const hito = hitos[indice];
    temporizador = setTimeout(() => {
      avanzar(hito);
      indice++;
      if (indice < hitos.length) programar();
      else terminar();
    }, Math.max(0, hito - desde - (performance.now() - inicio)));
  }
  programar();
  return () => clearTimeout(temporizador);
}

export function formatoDuracion(ms: number, reloj = false) {
  if (ms >= 60_000) {
    const segundos = Math.floor(ms / 1000);
    const minutos = Math.floor(segundos / 60);
    const resto = String(segundos % 60).padStart(2, '0');
    return minutos >= 60 ? `${Math.floor(minutos / 60)}:${String(minutos % 60).padStart(2, '0')}:${resto} h`
      : `${minutos}:${resto} min`;
  }
  if (!reloj && ms < 1000) return `${Math.round(ms)} ms`;
  return `${(ms / 1000).toFixed(reloj || ms < 10_000 ? 2 : 1)} s`;
}

export function ventanaTraza(cantidad: number, scroll: number, alto: number, altoFila = ALTO_FILA) {
  const primero = Math.floor(scroll / altoFila);
  const desde = limitar(primero - 4, cantidad);
  const hasta = limitar(Math.ceil((scroll + alto) / altoFila) + 4, cantidad);
  return { desde, hasta, arriba: desde * altoFila, abajo: (cantidad - hasta) * altoFila };
}

const estados = {
  queued: 'En cola', running: 'En curso', done: 'Lista', error: 'Falló', cached: 'Desde caché',
};

export function pintarFila(span: SpanTraza, cursor: number, presente: boolean) {
  const duracion = Math.max(0, span.end - span.start);
  const progreso = duracion ? limitar((cursor - span.start) / duracion, 1) : Number(cursor >= span.start);
  const estado = cursor < span.start || presente && span.status === 'queued' ? 'queued'
    : progreso < 1 || presente && span.status === 'running' ? 'running'
      : span.status === 'error' || span.status === 'cached' ? span.status : 'done';
  const resultado = estado === 'queued' ? '' : span.tokens != null
    ? `${formatoTokens.format(Math.round(span.tokens * progreso))} tokens`
    : progreso === 1 && estado !== 'running' ? span.detail ?? '' : '';
  return { progreso, estado, estadoTexto: estados[estado], resultado,
    duracion: estado === 'queued' ? '' : formatoDuracion(duracion * progreso) };
}

export function ordenarFilas(spans: readonly SpanTraza[]) {
  const ids = new Set(spans.map(span => span.id));
  const porPadre = new Map<string | undefined, SpanTraza[]>();
  for (const span of spans) {
    const padre = span.parentId && ids.has(span.parentId) ? span.parentId : undefined;
    const grupo = porPadre.get(padre);
    if (grupo) grupo.push(span);
    else porPadre.set(padre, [span]);
  }
  const filas: { span: SpanTraza; nivel: number }[] = [];
  const vistos = new Set<string>();
  function visitar(span: SpanTraza, nivel: number) {
    if (vistos.has(span.id)) return;
    vistos.add(span.id);
    filas.push({ span, nivel });
    for (const hijo of porPadre.get(span.id) ?? []) visitar(hijo, nivel + 1);
  }
  for (const raiz of porPadre.get(undefined) ?? []) visitar(raiz, 0);
  for (const span of spans) visitar(span, 0);
  return filas;
}
