import type { Turno } from '$lib/tipos';

export function resumirContradicciones(turnos: readonly Turno[]) {
  const choques = turnos.filter((turno) => turno.choque);
  const cantidad = choques.length;
  const etiqueta = cantidad ? `${cantidad} por aclarar` : 'Sin contradicciones';
  return { choques, etiqueta };
}
