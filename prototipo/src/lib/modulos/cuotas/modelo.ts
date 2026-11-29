import { presentarVentana, type LimitesCodex } from '../ajustes/limitesConsumo';

export type Proveedor = 'codex' | 'claude' | 'agy';
export type CuentaCuota = { proveedor: Proveedor; id: string; nombre: string };
export type Lectura = {
  proveedor: Proveedor;
  cuenta: string;
  recibidoEn: number | null;
  motivo: string | null;
  datos: LimitesCodex | null;
};
export const nombres: Record<Proveedor, string> = { codex: 'Codex', claude: 'Claude', agy: 'Gravity' };

export function ventanas(lectura: Lectura | null, ahora = Date.now()) {
  const datos = [lectura?.datos?.primary, lectura?.datos?.secondary];
  return [{ nombre: 'Sesión', minutos: 300 }, { nombre: 'Semana', minutos: 10080 }].map(({ nombre, minutos }) => {
    const dato = datos.find(d => d?.windowDurationMins === minutos);
    const vista = presentarVentana(dato, ahora);
    return { nombre, ...vista, motivo: lectura?.motivo || (!dato ? 'El proveedor no informó esta ventana con duración verificable.' : 'El proveedor no informó un porcentaje válido.') };
  });
}
