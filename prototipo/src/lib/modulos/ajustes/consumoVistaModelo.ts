import { METRICAS, agrupar, costoEstimado, proveedor, sumar, type FilaConsumo, type Precios, type Recibo, type Total } from '$lib/servicios/consumo';

const formatoDia = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });

function diaRegistrado(recibo: Recibo) {
  return recibo.fecha_ms ? formatoDia.format(recibo.fecha_ms) : null;
}

export function diasRegistrados(filas: FilaConsumo[]) {
  const fechas = filas.flatMap(fila => fila.recibos.flatMap(recibo => recibo.fecha_ms ? [recibo.fecha_ms] : []));
  return [...new Set(fechas.sort((a, b) => b - a).map(fecha => formatoDia.format(fecha)))];
}

export function consumoDelDia(filas: FilaConsumo[], dia: string) {
  if (!dia) return filas;
  return filas.flatMap(fila => {
    const recibos = fila.recibos.filter(recibo => diaRegistrado(recibo) === dia);
    return recibos.length ? [{ ...fila, recibos, invocaciones: recibos.length }] : [];
  });
}

function tokens(total: Total): number | null {
  return METRICAS.some(m => total.valores[m] != null)
    ? METRICAS.reduce((suma, m) => suma + (total.valores[m] ?? 0), 0) : null;
}

export function resumirConsumo(filas: FilaConsumo[], precios: Precios) {
  const agentes = agrupar(filas, 'proveedor');
  const recibos = agentes.flatMap(grupo => grupo.recibos);
  const total = sumar(recibos);
  const conTokens = recibos.filter(r => r.uso && METRICAS.some(m => {
    const valor = r.uso?.[m];
    return typeof valor === 'number' && Number.isFinite(valor) && valor >= 0;
  })).length;
  const compactar = (grupos: typeof agentes) => grupos.map(grupo => {
    const total = sumar(grupo.recibos);
    return { ...grupo, total, tokens: tokens(total), costo: costoEstimado(grupo.recibos, precios) };
  });
  return {
    llamadas: recibos.length,
    proveedores: agentes.filter(grupo => grupo.clave !== 'sin proveedor').length,
    total,
    tokens: tokens(total),
    costo: costoEstimado(recibos, precios),
    conTokens,
    sinAgente: recibos.filter(r => !r.agent).length,
    sinModelo: recibos.filter(r => !r.modelo).length,
    sinFecha: recibos.filter(r => !r.fecha_ms).length,
    agentes: compactar(agentes),
    modelos: compactar(agrupar(filas, 'modelo').filter(g => g.clave !== 'Modelo sin dato')),
    dias: compactar(agrupar(filas, 'dia').filter(g => g.clave !== 'Fecha sin dato')),
  };
}

export function llamadasProveedor(filas: FilaConsumo[], clave: string, precios: Precios) {
  return filas.flatMap(fila => fila.recibos.filter(recibo => proveedor(recibo.agent || 'sin proveedor') === clave)
    .map(recibo => ({ fila, recibo, total: sumar([recibo]), costo: costoEstimado([recibo], precios) })))
    .sort((a, b) => (b.recibo.fecha_ms ?? 0) - (a.recibo.fecha_ms ?? 0));
}
