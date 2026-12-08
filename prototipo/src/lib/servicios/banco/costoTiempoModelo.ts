import { costoEstimado, proveedor, sumar, type Recibo } from '../consumo';

export const proyectosDelBanco = ['NØVA', 'DropZone', 'Empanadas', 'Cafetería'] as const;

export function nombreDelBanco(texto: string) {
  const normalizado = texto.normalize('NFD').replace(/\p{M}/gu, '').replace(/ø/gi, 'o').toLowerCase();
  const patrones = [/\bnova\b/, /\bdrop[\s_-]*zone\b/, /\bempanadas?\b/, /\bcafeteria\b/];
  return proyectosDelBanco[patrones.findIndex(p => p.test(normalizado))] ?? null;
}

export function duracionEventos(inicio: string | undefined, fin: string | undefined) {
  if (!inicio || !fin) return null;
  const ms = Date.parse(fin) - Date.parse(inicio);
  return Number.isFinite(ms) && ms >= 0 ? ms : null;
}

export function resumirRecibos(recibos: Recibo[], declaradas: number | undefined, observadas: Record<string, number> = {}) {
  const porRol: Record<string, number> = {};
  const porProveedor: Record<string, number> = {};
  const reparaciones = recibos.filter(r => /^(repair|reparaci[oó]n|reparar)$/i.test(r.role)).length;
  for (const recibo of recibos) {
    const agente = proveedor(recibo.agent || 'sin dato');
    const llave = `${agente}/${recibo.role || 'sin dato'}`;
    porProveedor[agente] = (porProveedor[agente] ?? 0) + 1;
    porRol[llave] = (porRol[llave] ?? 0) + 1;
  }
  for (const [nombre, total] of Object.entries(observadas)) {
    const agente = proveedor(nombre);
    const faltantes = total - (porProveedor[agente] ?? 0);
    if (faltantes > 0) {
      porProveedor[agente] = total;
      porRol[`${agente}/sin dato`] = (porRol[`${agente}/sin dato`] ?? 0) + faltantes;
    }
  }
  const atribuidas = Object.values(porProveedor).reduce((a, b) => a + b, 0);
  const sinProveedor = Math.max(0, (declaradas ?? 0) - atribuidas);
  if (sinProveedor > 0) porRol['sin dato/sin dato'] = (porRol['sin dato/sin dato'] ?? 0) + sinProveedor;
  const coste = costoEstimado(recibos);
  return {
    llamadas: declaradas == null && atribuidas === 0 ? null : atribuidas + sinProveedor,
    porProveedor, porRol,
    reparaciones: recibos.length ? reparaciones : null,
    roles_incompletos: sinProveedor > 0 || Object.keys(porRol).some(k => k.endsWith('/sin dato')),
    tokens: sumar(recibos),
    usd_api: coste.disponible ? coste.valor : null,
    usd_parcial: coste.parcial || atribuidas + sinProveedor > recibos.length,
    modelos: [...new Set(recibos.flatMap(r => r.modelo ? [r.modelo] : []))]
  };
}
