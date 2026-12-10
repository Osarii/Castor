import { nombres, ventanas } from '$lib/modulos/cuotas/modelo';
import type { Automatizacion } from '$lib/modulos/automatizaciones/modelo';
import { consumoDelDia } from '$lib/modulos/ajustes/consumoVistaModelo';
import { costoEstimado, modeloClave, sumar, TARIFAS_CONSULTADAS_EN, type FilaConsumo, type Precios } from '$lib/servicios/consumo';
import type { CuotaCuenta } from '$lib/shell/cuotaEstadoModelo';
import type { TareaProyecto } from './hoyModelo';
import { fasesEnEspera, textoEspera } from './panoramaHoyModelo';

const dia = new Intl.DateTimeFormat('es-CR', { dateStyle: 'medium' });
export const horaHoy = new Intl.DateTimeFormat('es-CR', { hour: '2-digit', minute: '2-digit', hourCycle: 'h23' });
const fechaHora = new Intl.DateTimeFormat('es-CR', { dateStyle: 'short', timeStyle: 'short' });

export function fechaDeHoy(fecha: number, ahora: number) {
  return dia.format(fecha) === dia.format(ahora) ? horaHoy.format(fecha) : fechaHora.format(fecha);
}

export function consumoHoy(filas: FilaConsumo[], precios: Precios, hoy: Date) {
  const recibos = consumoDelDia(filas, dia.format(hoy)).flatMap(f => f.recibos);
  const horas = Array.from({ length: 24 }, (_, hora) => {
    const registros = recibos.filter(r => new Date(r.fecha_ms!).getHours() === hora);
    const { entrada, salida } = sumar(registros).valores;
    return { hora, llamadas: registros.length,
      tokens: entrada == null && salida == null ? undefined : (entrada ?? 0) + (salida ?? 0) };
  });
  const total = sumar(recibos).valores;
  const costo = costoEstimado(recibos, precios);
  const fechas = new Set(recibos.flatMap(r => {
    if (r.costo_api?.usd != null) return r.costo_api.fecha_tarifa ? [r.costo_api.fecha_tarifa] : [];
    if (r.modelo && precios[r.modelo] || !modeloClave(r.modelo) || !costoEstimado([r], precios).disponible) return [];
    return [TARIFAS_CONSULTADAS_EN];
  }));
  const personalizada = recibos.some(r => r.costo_api?.usd == null && r.modelo && precios[r.modelo] &&
    costoEstimado([r], precios).disponible);
  return { horas, llamadas: recibos.length, total, costo, fechas: [...fechas].sort(), personalizada };
}

export function cuotasHoy(cuentas: ReadonlyMap<string, CuotaCuenta>, ahora: number) {
  return [...cuentas].map(([id, { proveedor, nombre, lectura }]) => ({
    id, cuenta: `${nombres[proveedor]} · ${nombre}`,
    ventanas: ventanas(lectura, ahora).filter(v => !v.reinicioPasado && (v.restante != null || v.marcaReinicio != null)),
  }));
}

export function proximoHoy<T extends TareaProyecto>(tareas: readonly T[], cuotas: ReturnType<typeof cuotasHoy>,
  automatizaciones: readonly Automatizacion[], ahora: number) {
  type Proximo = { id: string; titulo: string; detalle: string; fecha?: number; tarea?: T; fase?: string; automatizacion?: boolean };
  const filas: Proximo[] = fasesEnEspera(tareas).map(({ tarea, fase, indice, espera }) => ({
    id: JSON.stringify([tarea.id, fase.id]), titulo: `${tarea.proyecto.nombre} · Fase ${indice + 1}`,
    detalle: `${textoEspera(espera.agente)} · ${espera.hora_conocida ? 'Reinicio' : 'Reintento previsto'}`,
    fecha: espera.hasta_unix * 1000 > ahora && Number.isFinite(espera.hasta_unix) ? espera.hasta_unix * 1000 : undefined,
    tarea, fase: fase.id,
  }));
  for (const { id, cuenta, ventanas } of cuotas) for (const ventana of ventanas) if (ventana.marcaReinicio != null) {
    filas.push({ id: JSON.stringify([id, ventana.nombre]), titulo: cuenta,
      detalle: `Reinicio de cuota · ${ventana.nombre}`, fecha: ventana.marcaReinicio });
  }
  for (const a of automatizaciones) if (!a.pausada && a.proxima != null && a.proxima > ahora) {
    filas.push({ id: a.id, titulo: a.titulo, detalle: a.objetivo ? 'Solicitud de aprobación' : 'Recordatorio',
      fecha: a.proxima, automatizacion: true });
  }
  return filas.sort((a, b) => (a.fecha ?? Infinity) - (b.fecha ?? Infinity));
}
