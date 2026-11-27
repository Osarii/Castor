export type VentanaUso = { usedPercent?: number | null; windowDurationMins?: number | null; resetsAt?: number | null; resetText?: string | null };
export type LimitesUso = { primary?: VentanaUso | null; secondary?: VentanaUso | null };
export type GrupoUso = LimitesUso & { name: string; marca: string };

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

export function reinicio(ventana?: VentanaUso | null): string | null {
  if (ventana?.resetsAt && ventana.resetsAt > 0) return new Date(ventana.resetsAt * 1000).toLocaleString('es', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  const texto = ventana?.resetText;
  if (!texto) return null;
  const fecha = Date.parse(texto);
  if (texto.match(/^\d{4}-\d{2}-\d{2}T/) && Number.isFinite(fecha) && fecha > 0) return new Date(fecha).toLocaleString('es', { day: 'numeric', month: 'short', hour: '2-digit', minute: '2-digit' });
  const partes = texto.match(/^(Jan|Feb|Mar|Apr|May|Jun|Jul|Aug|Sep|Oct|Nov|Dec) (\d{1,2}) at (\d{1,2})(?::(\d{2}))?(am|pm) \([^)]+\)$/);
  if (!partes) return null;
  const meses: Record<string, string> = { Jan: 'ene', Feb: 'feb', Mar: 'mar', Apr: 'abr', May: 'may', Jun: 'jun', Jul: 'jul', Aug: 'ago', Sep: 'sep', Oct: 'oct', Nov: 'nov', Dec: 'dic' };
  const hora = Number(partes[3]);
  if (Number(partes[2]) > 31 || hora < 1 || hora > 12) return null;
  return `${partes[2]} ${meses[partes[1]]}, ${hora}${partes[4] ? `:${partes[4]}` : ''} ${partes[5] === 'am' ? 'a. m.' : 'p. m.'}`;
}
