export type VentanaUso = { usedPercent?: number | null; windowDurationMins?: number | null; resetsAt?: number | null };
export type LimitesUso = { primary?: VentanaUso | null; secondary?: VentanaUso | null };

export function porcentaje(ventana?: VentanaUso | null): number | null {
  const valor = ventana?.usedPercent;
  return typeof valor === 'number' && Number.isFinite(valor) && valor >= 0 && valor <= 100 ? valor : null;
}

export function nombreVentana(ventana?: VentanaUso | null): string {
  const minutos = ventana?.windowDurationMins;
  if (minutos == null || !Number.isFinite(minutos) || minutos <= 0) return 'Ventana sin dato';
  if (minutos % 10080 === 0) return `${minutos / 10080 * 7} d`;
  if (minutos % 60 === 0) return `${minutos / 60} h`;
  return `${minutos} min`;
}
