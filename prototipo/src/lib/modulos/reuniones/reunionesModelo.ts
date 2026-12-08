import type { Turno } from '$lib/tipos';
import { mapearTurnos, type DetalleSesion } from '$lib/servicios/tauri/mapeo';

export function mapearDetalleReunion(detalle: DetalleSesion) {
  const turnos = mapearTurnos(detalle);
  return {
    turnos,
    marca: ultimaMarca(turnos),
    puntos: detalle.sesion.requisitos.items,
    proyectoId: detalle.proyecto_id ?? null,
    estado: detalle.estado,
  };
}

export const etiquetasPunto: Record<string, string> = {
  requisito: 'Requisito',
  proceso: 'Proceso',
  dolor: 'Problema',
  supuesto: 'Supuesto',
  contradiccion: 'Contradicción',
  pregunta_pendiente: 'Pregunta pendiente',
  fuera_de_alcance: 'Fuera de alcance',
};

/** La marca del último turno indica hasta dónde hay texto cronometrado. */
export function ultimaMarca(turnos: readonly Pick<Turno, 't'>[]) {
  let ultima: { segundos: number; texto: string } | undefined;
  for (const { t } of turnos) {
    if (!/^(?:\d+:)?\d{1,2}:[0-5]\d(?:[.,]\d+)?$/.test(t)) continue;
    const segundos = t.replace(',', '.').split(':').reduce((total, parte) => total * 60 + Number(parte), 0);
    if (!ultima || segundos > ultima.segundos) ultima = { segundos, texto: t };
  }
  return ultima?.texto;
}
