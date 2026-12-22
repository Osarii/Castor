import type { AccionPosibleHoy, CandidatoHoy, EstadoFaseHoy, NombreAccionHoy, ObjetivoResumido, PortadaHoy } from '$lib/servicios/planVivo';
import { ARISTA, INTERIOR, viga } from '$lib/ui/orbe/figura';
import type { TareaProyecto } from './hoyModelo';
import type { TarjetaProyectoHoy } from './hoySimpleModelo';
import { INACTIVIDAD } from './panoramaHoyModelo';

export type TonoLado = 'lista' | 'curso' | 'atencion' | 'pendiente';

const tonoFase: Record<EstadoFaseHoy, TonoLado> = {
  verificada: 'lista', en_curso: 'curso', atencion: 'atencion', pendiente: 'pendiente', descartada: 'pendiente',
};
const urgencia: TonoLado[] = ['atencion', 'curso', 'pendiente', 'lista'];
const MAX_LADOS = 12;

/** Un lado por fase. Con una o dos fases se reparten para que siga siendo un polígono; con muchas, cada lado reúne varias. */
export function ladosProyecto(fases: readonly { estado: EstadoFaseHoy }[]): TonoLado[] {
  const tonos = fases.filter(f => f.estado !== 'descartada').map(f => tonoFase[f.estado]);
  const total = tonos.length;
  const lados = total <= 1 ? 6 : total === 2 ? 4 : Math.min(MAX_LADOS, total);
  return Array.from({ length: lados }, (_, i) => {
    if (!total) return 'pendiente';
    const desde = Math.floor(i * total / lados), hasta = Math.max(desde + 1, Math.floor((i + 1) * total / lados));
    const grupo = tonos.slice(desde, hasta);
    return urgencia.find(t => grupo.includes(t))!;
  });
}

/** En reposo el hexágono muestra qué parte de los proyectos está terminada. */
export function ladosReposo(listos: number, total: number): TonoLado[] {
  const llenos = total ? Math.round(listos / total * 6) : 0;
  return Array.from({ length: 6 }, (_, i) => i < llenos ? 'lista' : 'pendiente');
}

const suave = (k: number) => k * k * (3 - 2 * k);
const CICLO_LATIDO = 2400;
export const DURACION_ARMADO = 900;

/** Vigas de la figura en coordenadas donde 1 es la apotema exterior. `ms` nulo la deja quieta y armada. */
export function vigasProyecto(lados: readonly TonoLado[], ms: number | null, gruesa = false) {
  const n = lados.length, arriba = -Math.PI / 2;
  const [arista, interior] = gruesa ? [.72, .5] : [ARISTA, INTERIOR];
  const latido = ms === null ? 0 : suave(.5 - .5 * Math.cos(ms / CICLO_LATIDO * Math.PI * 2));
  return lados.map((tono, i) => {
    const llegada = ms === null ? 1 : suave(Math.min(1, Math.max(0, (ms / DURACION_ARMADO - .5 * i / (n - 1)) / .5)));
    const hacia = arriba + Math.PI * 2 / n * (i + .5);
    const fuera = (tono === 'curso' ? .06 * latido : 0) + .3 * (1 - llegada);
    const puntos = viga(n, arriba, i, arista, interior)
      .map(([x, y]): [number, number] => [x + Math.cos(hacia) * fuera, y + Math.sin(hacia) * fuera]);
    return { puntos, tono, alfa: llegada };
  });
}

/** Objetivo de cada proyecto, en el orden de la lista. Lo que lleva días quieto no reclama la portada. */
export function candidatosHoy<T extends TareaProyecto>(tarjetas: readonly TarjetaProyectoHoy<T>[], ahora: number): CandidatoHoy[] {
  return tarjetas.flatMap(p => p.tarea ? [{
    objetivo: p.tarea.id,
    antiguo: p.categoria !== 'en_curso' && p.fecha !== undefined && ahora - p.fecha >= INACTIVIDAD,
  }] : []);
}

const textoAccion: Record<NombreAccionHoy, string> = {
  continuar: 'Continuar', volver_a_auditar: 'Volver a auditar', pausar: 'Pausar', cancelar_fase: 'Cancelar fase',
};
export const etiquetaAccion = (a: AccionPosibleHoy) => textoAccion[a.accion];

/** Acción principal de un proyecto detenido, solo si el motor la admite. */
export function accionPendiente(p: Pick<ObjetivoResumido, 'acciones'>) {
  return p.acciones.find(a => a.accion === 'continuar' || a.accion === 'volver_a_auditar');
}

export function notaCuota(a: AccionPosibleHoy) {
  if (!a.usa_cuota) return;
  return a.accion === 'volver_a_auditar' ? 'Repite solo la revisión y usa cuota del revisor.' : 'Autoriza un intento más y usa cuota del agente.';
}

/** La fase en la que está, o cuántas terminó cuando ya no hay una en juego. */
export function cuentaFases(p: Pick<ObjetivoResumido, 'estado' | 'fases' | 'fase_actual'>) {
  const total = p.fases.length;
  const enJuego = (p.estado === 'trabajando' || p.estado === 'atencion') && p.fase_actual !== undefined;
  const numero = enJuego ? p.fase_actual! + 1 : p.fases.filter(f => f.estado === 'verificada').length;
  return { numero, total, texto: `${numero}/${total}`, lectura: enJuego ? `Fase ${numero} de ${total}` : `${numero} de ${total} fases terminadas` };
}

export const textoTrabajo = (p: Pick<ObjetivoResumido, 'agente'>) => p.agente ? `${p.agente} está trabajando` : 'Hay un agente trabajando';

/** Línea de estado de una fila. */
export function estadoFila(p: ObjetivoResumido | undefined, tarjeta: Pick<TarjetaProyectoHoy, 'razon' | 'categoria'>): { texto: string; tono?: 'curso' | 'atencion' } {
  if (p?.estado === 'trabajando') return { texto: textoTrabajo(p), tono: 'curso' };
  if (p?.estado === 'atencion') return { texto: p.aviso?.titulo ?? tarjeta.razon, tono: 'atencion' };
  if (p?.estado === 'pausado') return { texto: 'En pausa' };
  if (p?.estado === 'terminado') return { texto: 'Terminado' };
  return { texto: p?.ahora ?? tarjeta.razon, tono: !p && tarjeta.categoria === 'en_curso' ? 'curso' : undefined };
}

/** Cambia cuando la portada pasa a contar otra cosa; un avance de la misma fase no la vuelve a presentar. */
export function clavePortada(p: PortadaHoy) {
  return p.foco ? `${p.estado}:${p.foco.id}:${p.foco.fase_actual ?? ''}` : p.estado;
}
