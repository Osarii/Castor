import type { FilaConsumo, Recibo } from './consumo';

export function recibosParaConteo(fila: FilaConsumo): Recibo[] {
  if (fila.en_curso) return fila.recibos;
  const total = fila.invocaciones ?? (fila.recibos.length || 1);
  let faltan = Math.max(0, total - fila.recibos.length);
  const recibos = [...fila.recibos];
  for (const [agent, conteo] of Object.entries(fila.proveedores_sin_recibo ?? {})) {
    const cantidad = Math.min(faltan, conteo);
    faltan -= cantidad;
    for (let i = 0; i < cantidad; i++) recibos.push({ agent, role: '', uso: null });
  }
  for (let i = 0; i < faltan; i++) recibos.push({ agent: '', role: '', uso: null });
  return recibos;
}
