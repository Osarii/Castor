export function totalEjecuciones(automatizaciones: readonly { historial: readonly unknown[] }[]): number {
  return automatizaciones.reduce((total, automatizacion) => total + automatizacion.historial.length, 0);
}

export const plantillasRecordatorio = [
  { id: 'manana', titulo: 'Revisar pendientes', detalle: 'Cada día', hora: 15, frecuencia: 'diaria' },
  { id: 'viernes', titulo: 'Revisar avances de la semana', detalle: 'Cada viernes', hora: 21, frecuencia: 'semanal' },
  { id: 'seguimiento', titulo: 'Dar seguimiento a una tarea', detalle: 'Una vez · mañana', hora: 15, frecuencia: 'una' },
] as const;

export function borradorRecordatorio(plantilla: typeof plantillasRecordatorio[number], ahora: Date) {
  const inicio = new Date(ahora);
  inicio.setUTCHours(plantilla.hora, 0, 0, 0);
  if (plantilla.id === 'viernes') {
    const dias = (5 - inicio.getUTCDay() + 7) % 7;
    inicio.setUTCDate(inicio.getUTCDate() + (dias || (inicio <= ahora ? 7 : 0)));
  } else if (plantilla.id === 'seguimiento' || inicio <= ahora) {
    inicio.setUTCDate(inicio.getUTCDate() + 1);
  }
  const iso = inicio.toISOString();
  return { titulo: plantilla.titulo, frecuencia: plantilla.frecuencia, fecha: iso.slice(0, 10), hora: iso.slice(11, 16) };
}

export function mostrarPlantillas(leyendo: boolean, error: boolean, creando: boolean, cantidad: number) {
  return !leyendo && !error && !creando && cantidad === 0;
}
