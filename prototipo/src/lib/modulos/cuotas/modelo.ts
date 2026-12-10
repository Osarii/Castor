import { costoApiAproximado, tokensLocales, type UsoLocal } from './usoLocalModelo';

export type Ventana = {
  usedPercent?: number | null;
  windowDurationMins?: number | null;
  resetsAt?: number | null;
};
export type LimitesCodex = { planType?: string | null; primary?: Ventana | null; secondary?: Ventana | null };

export function presentarVentana(ventana?: Ventana | null, ahora = Date.now()) {
  const usado = ventana?.usedPercent;
  const valido = typeof usado === 'number' && Number.isFinite(usado) && usado >= 0 && usado <= 100;
  const minutos = ventana?.windowDurationMins;
  const segundos = ventana?.resetsAt;
  const fecha = typeof segundos === 'number' && Number.isFinite(segundos) && segundos >= 0
    ? new Date(segundos * 1000) : null;
  const reinicio = fecha && Number.isFinite(fecha.getTime()) ? fecha : null;
  return {
    usado: valido ? usado : null,
    restante: valido ? 100 - usado : null,
    duracion: typeof minutos === 'number' && Number.isFinite(minutos) && minutos > 0
      ? `${minutos.toLocaleString('es-CR')} min` : 'Sin dato',
    reinicio: reinicio ? reinicio.toLocaleString('es-CR') : 'Sin dato',
    marcaReinicio: reinicio?.getTime() ?? null,
    reinicioPasado: reinicio !== null && reinicio.getTime() <= ahora
  };
}

export type Proveedor = 'codex' | 'claude' | 'agy';
export type CuentaCuota = { proveedor: Proveedor; id: string; nombre: string };
export type Lectura = {
  proveedor: Proveedor;
  cuenta: string;
  recibidoEn: number | null;
  motivo: string | null;
  datos: LimitesCodex | null;
  usoLocal?: UsoLocal | null;
};
export const nombres: Record<Proveedor, string> = { codex: 'Codex', claude: 'Claude', agy: 'Gravity' };

export function fechaLectura(lectura?: Lectura | null) {
  const fecha = lectura?.recibidoEn;
  return typeof fecha === 'number' && Number.isFinite(fecha) && fecha >= 0 && Number.isFinite(new Date(fecha).getTime())
    ? new Date(fecha).toLocaleString('es-CR') : '—';
}

export function ventanas(lectura?: Lectura | null, ahora = Date.now()) {
  const datos = [lectura?.datos?.primary, lectura?.datos?.secondary];
  return [{ nombre: 'Sesión', minutos: 300 }, { nombre: 'Semana', minutos: 10080 }].map(({ nombre, minutos }) => {
    const dato = datos.find(d => d?.windowDurationMins === minutos);
    const vista = presentarVentana(dato, ahora);
    const tokens = tokensLocales(lectura?.usoLocal, minutos);
    return { nombre, ...vista, tokensLocales: tokens, costoApi: costoApiAproximado(lectura?.usoLocal, minutos, ahora),
      motivo: tokens !== null ? 'Uso local' : !lectura ? 'Sin consultar' : lectura.motivo ? 'Cuota no disponible' : !dato ? 'Ventana no informada' : 'Porcentaje no válido' };
  });
}
