import type { EstadoTarjeta } from '$lib/estado/tareasModelo';
import type { EstadoTarea, TareaObjetivo } from '$lib/modulos/persistente/contrato';
import type { LecturaFaseTablero, NotaRelevoFase, PasoPlanAvance } from '$lib/servicios/planVivo';
import { duracionLegible } from '../persistente/faseModelo';
import { motivoLegible } from '../persistente/textoHumanoModelo';

export function motivoFasePortada(fase: Pick<TareaObjetivo, 'estado' | 'motivo'>): string {
  if (!['fallida', 'fallida_auditoria', 'bloqueada', 'parcial', 'auditoria_incompleta'].includes(fase.estado)) return '';
  const motivo = motivoLegible(fase.motivo);
  return motivo && motivo !== 'Hay información adicional sobre esta fase.' ? motivo : 'Consulta la evidencia de esta fase.';
}

export function resumenFasePortada(criterio: string): string {
  const texto = criterio.replace(/^[^:]+:\s*/, '').replace(/[#*`]/g, '').replace(/\s+/g, ' ').trim();
  const palabras = texto.split(' ');
  return palabras.slice(0, 45).join(' ') + (palabras.length > 45 ? '…' : '');
}

export function tituloCortoFase(criterio: string): string {
  const texto = criterio.trim().replace(/\s+/g, ' ');
  const separador = texto.indexOf(':');
  return separador >= 0 ? texto.slice(0, separador).trim() : texto.split(' ').slice(0, 8).join(' ');
}

export function duracionFase(fase: Pick<TareaObjetivo, 'estado' | 'mision' | 'uso_intentos'>): string {
  if (fase.estado === 'pendiente') return '—';
  const intentos = fase.uso_intentos ?? [];
  const tiempos = (fase.estado === 'en_curso' ? intentos.filter(i => i.mision === fase.mision) : intentos)
    .flatMap(i => typeof i.uso_observado?.duracion_ms === 'number' && Number.isFinite(i.uso_observado.duracion_ms)
      && i.uso_observado.duracion_ms >= 0 ? [i.uso_observado.duracion_ms] : []);
  return tiempos.length ? duracionLegible(tiempos.reduce((a, b) => a + b, 0)) : '';
}

export const filtrosTablero = {
  necesita: ['te necesita', 'te necesitan'],
  trabajando: ['trabajando', 'trabajando'],
  hecha: ['terminada', 'terminadas'],
  dormida: ['en pausa', 'en pausa'],
} as const;

export type FiltroTablero = keyof typeof filtrosTablero;

export function contarTareas(tareas: readonly { estado: EstadoTarjeta }[]) {
  const conteos = { necesita: 0, trabajando: 0, hecha: 0, error: 0, dormida: 0 };
  for (const { estado } of tareas) conteos[estado]++;
  return conteos;
}

export function filtrarTareas<T extends { estado: EstadoTarjeta }>(tareas: T[], filtro: FiltroTablero | null) {
  return filtro ? tareas.filter(tarea => tarea.estado === filtro) : tareas;
}

export function paginaTablero<T>(tareas: readonly T[], pagina: number) {
  const tamano = 40;
  const cantidad = Math.max(1, Math.ceil(tareas.length / tamano));
  const actual = Math.max(0, Math.min(pagina, cantidad - 1));
  return { actual, cantidad, filas: tareas.slice(actual * tamano, (actual + 1) * tamano) };
}

export function faseViva(fases: readonly Pick<TareaObjetivo, 'estado' | 'revision_manual' | 'intentos'>[], estado: EstadoTarjeta) {
  return fases.findIndex(fase => {
    if (estado === 'trabajando') return fase.estado === 'en_curso';
    if (estado === 'error') return fase.estado === 'fallida_auditoria' || fase.estado === 'fallida' || fase.estado === 'bloqueada' || fase.estado === 'parcial';
    if (estado === 'necesita') return fase.estado === 'auditoria_incompleta' || fase.estado === 'esperando_aprobacion' || fase.estado === 'bloqueada'
      || (fase.estado === 'pendiente' && fase.revision_manual && fase.intentos === 0);
    return false;
  });
}

export { motivoLegible };

export function mostrarCriterio(titulo: string, criterio: string | null | undefined): boolean {
  const normalizar = (texto: string) => texto.normalize('NFD').replace(/\p{M}/gu, '')
    .toLowerCase().replace(/[^\p{L}\p{N}]+/gu, ' ').trim();
  const fase = normalizar((criterio ?? '').replace(/^\s*criterio(?: de aceptación)?\s*:\s*/i, ''));
  const tarea = normalizar(titulo);
  if (!fase || fase === tarea) return false;
  // El título puede contener el mismo pedido, recortado con puntos suspensivos.
  return !(/(?:…|\.{3})\s*$/.test(titulo) && tarea.length >= fase.length * .85 && fase.startsWith(`${tarea} `));
}

export const estadosFase = {
  verificada: ['✓', 'Verificada'],
  en_curso: ['●', 'En curso'],
  esperando_aprobacion: ['◆', 'Espera tu aprobación'],
  fallida: ['✕', 'Fallida'],
  fallida_auditoria: ['✕', 'Fallida por auditoría'],
  auditoria_incompleta: ['◆', 'Auditoría incompleta'],
  pendiente: ['○', 'Pendiente'],
  bloqueada: ['◆', 'Bloqueada'],
  parcial: ['◐', 'Parcial'],
  descartada: ['–', 'Descartada'],
} satisfies Record<TareaObjetivo['estado'], [string, string]>;

export const columnasTablero = {
  pendiente: { titulo: 'Por hacer', vacio: 'No hay fases ni tarjetas pendientes.' },
  en_curso: { titulo: 'Haciendo', vacio: 'No hay fases en curso.' },
  revisando: { titulo: 'En revisión', vacio: 'No hay fases en revisión.' },
  fallida: { titulo: 'Falla o te espera', vacio: 'No hay fallos ni decisiones pendientes.' },
  verificada: { titulo: 'Hecho', vacio: 'Todavía no hay fases verificadas.' },
} as const;
export type ColumnaTablero = keyof typeof columnasTablero;

const columnasPorEstado = {
  pendiente: 'pendiente',
  esperando_aprobacion: 'fallida',
  en_curso: 'en_curso',
  verificada: 'verificada',
  fallida: 'fallida',
  fallida_auditoria: 'fallida',
  auditoria_incompleta: 'fallida',
  descartada: null,
  bloqueada: 'fallida',
  parcial: 'fallida',
} as const satisfies Record<EstadoTarea, ColumnaTablero | null>;

export function columnaFase(estado: EstadoTarea, revisando = false, esperaDecision = false): ColumnaTablero | null {
  if (revisando && (estado === 'en_curso' || estado === 'auditoria_incompleta')) return 'revisando';
  if (esperaDecision && (estado === 'pendiente' || estado === 'verificada')) return 'fallida';
  return columnasPorEstado[estado];
}

export function pasosTablero(fase: TareaObjetivo, activa?: LecturaFaseTablero): PasoPlanAvance[] {
  return activa?.avance?.avance.pasos ?? (fase.plan_fase?.pasos ?? []).map((texto, indice) => ({
    texto, indice, estado: fase.estado === 'verificada' ? 'hecho' : 'pendiente',
  }));
}

export function separarRelevo(nota: NotaRelevoFase) {
  const lineas: string[] = [];
  const propuestas: string[] = [];
  let enPropuestas = false;
  for (const linea of nota.texto.split(/\r?\n/)) {
    if (/^#{1,6}\s+Propuestas\s*#*\s*$/i.test(linea.trim())) {
      enPropuestas = true;
      continue;
    }
    if (/^#{1,6}\s/.test(linea)) enPropuestas = false;
    const propuesta = enPropuestas && /^\s*[-*]\s+(.+)$/.exec(linea);
    if (propuesta) propuestas.push(propuesta[1].trim());
    else if (!enPropuestas || linea.trim()) lineas.push(linea);
  }
  return { nota: { ...nota, texto: lineas.join('\n').trim() }, propuestas: [...new Set(propuestas.filter(Boolean))] };
}
