import { nombres, ventanas, type CuentaCuota, type Lectura } from '$lib/modulos/cuotas/modelo';
import { textoReinicio } from './armazonModelo';

export type CuotaCuenta = Pick<CuentaCuota, 'proveedor' | 'nombre'> & { lectura?: Lectura };

export function resumirCuotas(cuentas: Iterable<CuotaCuenta>, ahora: number) {
  let menor: { restante: number; proveedor: string; cuenta: string; ventana: string; reinicio: string } | undefined;
  const detalles = [...cuentas].flatMap(({ proveedor, nombre, lectura }) => {
    const cuenta = `${nombres[proveedor]} · ${nombre}`;
    const vigentes = ventanas(lectura, ahora).filter(v => v.restante !== null && !v.reinicioPasado);
    if (!vigentes.length) return [`${cuenta} · cuota sin dato`];
    return vigentes.map(v => {
      const restante = v.restante!;
      const ventana = v.nombre.toLocaleLowerCase('es-CR');
      const reinicio = textoReinicio(v.marcaReinicio, ahora);
      if (!menor || restante < menor.restante) menor = { restante, proveedor: nombres[proveedor], cuenta, ventana, reinicio };
      return `${cuenta} · ${ventana} ${restante.toLocaleString('es-CR')} % · ${reinicio}`;
    });
  });
  return {
    detalles,
    menor,
    cuota: menor ? {
      texto: `Cuota más baja: ${menor.proveedor} ${menor.restante.toLocaleString('es-CR')} % · ${menor.reinicio}`,
      detalle: `${menor.cuenta} · ${menor.ventana} ${menor.restante.toLocaleString('es-CR')} % · ${menor.reinicio}`,
      agotada: menor.restante === 0,
    } : { texto: 'Cuota sin dato', detalle: 'Ver cuotas por cuenta', agotada: false },
  };
}
