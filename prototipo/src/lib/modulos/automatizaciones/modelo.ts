import { parsearHoraUtc } from '../persistente/horarioPresentacion';

export type Frecuencia = 'una' | 'diaria' | 'semanal';
export type Ejecucion = {
  id: string; prevista: number; registrada: number;
  estado: 'avisada' | 'pendiente' | 'enviada' | 'aceptada' | 'error' | 'cerrada';
  detalle: string;
  objetivoEjecucion?: string;
};
export type Automatizacion = {
  id: string; titulo: string; objetivo: string | null;
  frecuencia: Frecuencia; primera: number; proxima: number | null;
  pausada: boolean; historial: Ejecucion[];
};
export const MAX_HISTORIAL = 30;
export const MAX_AUTOMATIZACIONES = 100;
const DIA = 86_400_000;

export function fechaUtc(fecha: string, hora: string): number {
  parsearHoraUtc(hora);
  const valor = Date.parse(`${fecha}T${hora}:00Z`);
  if (!/^\d{4}-\d{2}-\d{2}$/.test(fecha) || !Number.isFinite(valor) ||
    new Date(valor).toISOString().slice(0, 10) !== fecha) throw new Error('Indica una fecha UTC válida.');
  return valor;
}

export function siguiente(a: Pick<Automatizacion, 'primera' | 'frecuencia'>, ahora: number): number | null {
  if (a.primera > ahora) return a.primera;
  if (a.frecuencia === 'una') return null;
  const paso = DIA * (a.frecuencia === 'semanal' ? 7 : 1);
  return a.primera + (Math.floor((ahora - a.primera) / paso) + 1) * paso;
}

/** Consume todos los vencimientos con un solo hecho; jamás llama al motor. */
export function vencer(a: Automatizacion, ahora: number, manual = false): Ejecucion | null {
  if (!manual && (a.pausada || a.proxima === null || a.proxima > ahora)) return null;
  const prevista = manual ? ahora : a.proxima!;
  if (!manual) a.proxima = siguiente(a, ahora);
  // No acumular aprobaciones ni perder una solicitud que aún requiere decisión.
  if (a.historial.some(e => e.estado === 'pendiente' || e.estado === 'enviada')) return null;
  const id = `${a.id}:${manual ? 'manual:' : ''}${prevista}`;
  if (a.historial.some(e => e.id === id)) return null;
  const e: Ejecucion = { id, prevista, registrada: ahora,
    estado: a.objetivo ? 'pendiente' : 'avisada',
    detalle: a.objetivo ? 'Pendiente de aprobación. No se ha ejecutado ningún agente.' : 'Recordatorio registrado.' };
  a.historial = [e, ...a.historial].slice(0, MAX_HISTORIAL);
  return e;
}

const instante = (v: unknown): v is number => typeof v === 'number' && Number.isFinite(v) && v >= 0 && v <= 8.64e15;
const texto = (v: unknown, max: number): v is string => typeof v === 'string' && v.length > 0 && v.length <= max;
export function leerDatos(raw: string | null): Automatizacion[] {
  if (raw === null) return [];
  if (raw.length > 2_000_000) throw new Error('El almacén de automatizaciones supera el límite.');
  const datos: unknown = JSON.parse(raw);
  if (!Array.isArray(datos) || datos.length > MAX_AUTOMATIZACIONES) throw new Error('Almacén de automatizaciones inválido.');
  const ids = new Set<string>();
  for (const a of datos) {
    if (!a || !texto(a.id, 100) || ids.has(a.id) || !texto(a.titulo, 200) ||
      !(a.objetivo === null || texto(a.objetivo, 100)) || !['una', 'diaria', 'semanal'].includes(a.frecuencia) ||
      !instante(a.primera) || !(a.proxima === null || instante(a.proxima)) || typeof a.pausada !== 'boolean' ||
      !Array.isArray(a.historial) || a.historial.length > MAX_HISTORIAL) throw new Error('Almacén de automatizaciones inválido; no se sobrescribió.');
    ids.add(a.id);
    const ejecuciones = new Set<string>();
    for (const e of a.historial) {
      if (!e || !texto(e.id, 240) || ejecuciones.has(e.id) || !instante(e.prevista) || !instante(e.registrada) ||
        !['avisada', 'pendiente', 'enviada', 'aceptada', 'error', 'cerrada'].includes(e.estado) || !texto(e.detalle, 2000) ||
        (e.objetivoEjecucion !== undefined && !texto(e.objetivoEjecucion, 100))) throw new Error('Historial inválido; no se sobrescribió.');
      ejecuciones.add(e.id);
    }
  }
  return datos;
}
