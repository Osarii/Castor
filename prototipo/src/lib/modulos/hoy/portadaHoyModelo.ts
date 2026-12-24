import type { AccionPosibleHoy, CandidatoHoy, EstadoFaseHoy, NombreAccionHoy, ObjetivoResumido, PortadaHoy, ResumenCuotaCuenta, TonoCuota } from '$lib/servicios/planVivo';
import { ARISTA, INTERIOR, viga } from '$lib/ui/orbe/figura';
import type { TareaProyecto } from './hoyModelo';
import { tonoCuotaSimple, type TarjetaProyectoHoy } from './hoySimpleModelo';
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

/** Arista e interior de cada viga; la gruesa se distingue en tamaños de menú. */
export const medidasViga = (gruesa: boolean): [number, number] => gruesa ? [.72, .5] : [ARISTA, INTERIOR];

/** Vigas de la figura en coordenadas donde 1 es la apotema exterior. `ms` nulo la deja quieta y armada. */
export function vigasProyecto(lados: readonly TonoLado[], ms: number | null, gruesa = false, todas = false) {
  const n = lados.length, arriba = -Math.PI / 2;
  const [arista, interior] = medidasViga(gruesa);
  const latido = ms === null ? 0 : suave(.5 - .5 * Math.cos(ms / CICLO_LATIDO * Math.PI * 2));
  return lados.map((tono, i) => {
    const llegada = ms === null ? 1 : suave(Math.min(1, Math.max(0, (ms / DURACION_ARMADO - .5 * i / (n - 1)) / .5)));
    const hacia = arriba + Math.PI * 2 / n * (i + .5);
    const fuera = (tono === 'curso' ? .06 * latido : 0) + .3 * (1 - llegada);
    const puntos = viga(n, arriba, i, arista, interior)
      .map(([x, y]): [number, number] => [x + Math.cos(hacia) * fuera, y + Math.sin(hacia) * fuera]);
    // La fase que falló parpadea; si falló el cierre, no hay una sola pieza a la cual señalar.
    return { puntos, tono, alfa: llegada * (tono === 'atencion' || todas ? 1 - .6 * latido : 1) };
  });
}

export const DURACION_CAMBIO = 700;
/** Una fase que cambia de estado: su viga se separa, toma el color nuevo y vuelve a encajar. Al salir del rojo espera a que se recojan los caminos. */
export function cambioLado(antes: TonoLado, ahora: TonoLado, ms: number) {
  if (antes === ahora) return { fuera: 0, mezcla: 1 };
  const k = Math.min(1, Math.max(0, (ms - esperaCambio(antes)) / DURACION_CAMBIO));
  return { fuera: .07 * Math.sin(Math.PI * k), mezcla: suave(Math.min(1, Math.max(0, (k - .2) / .5))) };
}
export const esperaCambio = (antes: TonoLado) => antes === 'atencion' ? 380 : 0;
/** Separa una viga del centro, en la dirección de su lado. */
export function separarViga(puntos: readonly [number, number][], lados: number, i: number, fuera: number): [number, number][] {
  const hacia = -Math.PI / 2 + Math.PI * 2 / lados * (i + .5);
  return puntos.map(([x, y]) => [x + Math.cos(hacia) * fuera, y + Math.sin(hacia) * fuera]);
}

/** Objetivo de cada proyecto, en el orden de la lista. Lo que lleva días quieto no reclama la portada. */
export function candidatosHoy<T extends TareaProyecto>(tarjetas: readonly TarjetaProyectoHoy<T>[], ahora: number): CandidatoHoy[] {
  return tarjetas.flatMap(p => p.tarea ? [{
    objetivo: p.tarea.id,
    antiguo: p.categoria !== 'en_curso' && p.fecha !== undefined && ahora - p.fecha >= INACTIVIDAD,
  }] : []);
}

/** Lo detenido hace días sigue en la lista, pero no pide atención: así coincide con lo que dice la portada. */
export function conAtencion<T extends TareaProyecto>(tarjetas: readonly TarjetaProyectoHoy<T>[], resumidos: ReadonlyMap<string, ObjetivoResumido>, ahora: number) {
  const antiguos = new Set(candidatosHoy(tarjetas, ahora).flatMap(c => c.antiguo ? [c.objetivo] : []));
  return tarjetas.map(p => {
    const resumen = p.tarea && resumidos.get(p.tarea.id);
    return resumen ? { ...p, necesitaDeVos: resumen.estado === 'atencion' && !antiguos.has(resumen.id) } : p;
  });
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
export function estadoFila(p: ObjetivoResumido | undefined, tarjeta: Pick<TarjetaProyectoHoy, 'razon' | 'categoria' | 'necesitaDeVos'>): { texto: string; tono?: 'curso' | 'atencion' } {
  if (p?.estado === 'trabajando') return { texto: textoTrabajo(p), tono: 'curso' };
  if (p?.estado === 'atencion') return { texto: p.aviso?.titulo ?? tarjeta.razon, tono: tarjeta.necesitaDeVos ? 'atencion' : undefined };
  if (p?.estado === 'pausado') return { texto: 'En pausa' };
  if (p?.estado === 'terminado') return { texto: 'Terminado' };
  return { texto: p?.ahora ?? tarjeta.razon, tono: !p && tarjeta.categoria === 'en_curso' ? 'curso' : undefined };
}

/** Cambia cuando la portada pasa a contar otra cosa; un avance de la misma fase no la vuelve a presentar. */
export function clavePortada(p: PortadaHoy) {
  return p.foco ? `${p.estado}:${p.foco.id}:${p.foco.fase_actual ?? ''}` : p.estado;
}

/** Filas que caben sin tapar las cuotas. Lo que te necesita o trabaja siempre se ve. */
export const FILAS_HOY = 6;
export function filasVisibles<T extends { necesitaDeVos: boolean; categoria: string }>(filas: readonly T[]): T[] {
  const urge = (f: T) => f.necesitaDeVos || f.categoria === 'en_curso';
  const orden = [...filas.filter(urge), ...filas.filter(f => !urge(f))];
  return orden.slice(0, Math.max(FILAS_HOY, orden.filter(urge).length));
}

export interface CuentaCuotaHoy { id: string; nombre: string; disponible: number | null; tono: TonoCuota; lectura: string }
export interface GrupoCuotaHoy { proveedor: string; nombre: string; resumen: string; nota?: string; cuentas: CuentaCuotaHoy[] }

/** Manda la ventana con menos disponible: con la semana agotada, la sesión libre no sirve. */
function limite(c: ResumenCuotaCuenta) {
  const ventanas = [
    { nombre: 'sesión', disponible: c.sesion_disponible, vuelve: c.sesion_reinicio_unix, texto: c.sesion_reinicio_texto },
    { nombre: 'semana', disponible: c.semana_disponible, vuelve: c.semana_reinicio_unix, texto: c.semana_reinicio_texto },
  ].flatMap(v => v.disponible == null ? [] : [{ ...v, disponible: v.disponible }]);
  return ventanas.sort((a, b) => a.disponible - b.disponible)[0];
}

/** Reúne las cuentas de cada agente en una sola línea con una barra por cuenta. */
export function gruposCuota(cuotas: readonly ResumenCuotaCuenta[]): GrupoCuotaHoy[] {
  const grupos = new Map<string, ResumenCuotaCuenta[]>();
  for (const c of cuotas) grupos.set(c.proveedor, [...grupos.get(c.proveedor) ?? [], c]);
  return [...grupos].map(([proveedor, cuentas]) => {
    const leidas = cuentas.map(cuenta => ({ cuenta, limite: limite(cuenta) }));
    const conDato = leidas.filter(l => l.limite);
    const agotadas = conDato.filter(l => l.limite!.disponible <= 0);
    const proxima = agotadas.filter(l => l.limite!.texto).sort((a, b) => (a.limite!.vuelve ?? Infinity) - (b.limite!.vuelve ?? Infinity))[0]?.limite?.texto;
    return {
      proveedor,
      nombre: cuentas[0].proveedor_nombre,
      resumen: !conDato.length ? 'Sin dato' : cuentas.length === 1 ? `${conDato[0].limite!.disponible} %` : `${conDato.length - agotadas.length} de ${cuentas.length} cuentas`,
      nota: !conDato.length ? cuentas.find(c => c.motivo)?.motivo ?? undefined
        : cuentas.length > 1 ? proxima?.replace(/^Vuelve/, 'La próxima vuelve') : proxima ?? undefined,
      cuentas: leidas.map(({ cuenta, limite }) => ({
        id: cuenta.id, nombre: cuenta.cuenta_nombre, disponible: limite?.disponible ?? null, tono: tonoCuotaSimple(limite?.disponible),
        lectura: [cuenta.cuenta_nombre, limite ? `${limite.disponible} % de la ${limite.nombre}` : 'sin dato', limite?.texto].filter(Boolean).join(' · '),
      })),
    };
  });
}

/** Figura de un proyecto a partir de sus objetivos: el que trabaja, el que te necesita o el más reciente. */
export function ladosDeTareas(tareas: readonly TareaProyecto[]): TonoLado[] | undefined {
  const elegida = tareas.find(t => t.estado === 'trabajando') ?? tareas.find(t => t.estado === 'necesita') ?? tareas[0];
  if (!elegida?.objetivo.tareas.length) return;
  return ladosProyecto(elegida.objetivo.tareas.map(({ estado }) => ({
    estado: estado === 'verificada' || estado === 'en_curso' || estado === 'pendiente' || estado === 'descartada' ? estado : 'atencion',
  })));
}
