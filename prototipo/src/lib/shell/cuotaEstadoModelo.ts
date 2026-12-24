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

export type CuotaBarra = { proveedor: string; cuentas: (number | null)[]; texto: string; agotada: boolean; detalle: string };

/** Una barra por cuenta y un solo número por proveedor: lo que queda en la cuenta con más cuota. */
export function cuotasBarra(cuentas: Iterable<CuotaCuenta>, ahora: number): CuotaBarra[] {
  const grupos = new Map<CuotaCuenta['proveedor'], CuotaCuenta[]>();
  for (const cuenta of cuentas) grupos.set(cuenta.proveedor, [...(grupos.get(cuenta.proveedor) ?? []), cuenta]);
  return [...grupos].map(([proveedor, filas]) => {
    const leidas = filas.map(({ lectura }) => {
      const vigentes = ventanas(lectura, ahora).filter(v => v.restante !== null && !v.reinicioPasado);
      // Una cuenta rinde lo que permita su ventana más gastada, y vuelve cuando se reinicia la última agotada.
      const vacias = vigentes.filter(v => v.restante === 0);
      const marcas = vacias.map(v => v.marcaReinicio);
      const vuelve = marcas.length && marcas.every(m => m !== null && Number.isFinite(m)) ? Math.max(...marcas as number[]) : null;
      return { restante: vigentes.length ? Math.min(...vigentes.map(v => v.restante!)) : null, vuelve };
    });
    const conDato = leidas.flatMap(l => l.restante === null ? [] : [l.restante]);
    const mejor = conDato.length ? Math.max(...conDato) : null;
    // Con una cuenta sin leer no se puede afirmar que se acabaron todas.
    const agotada = mejor === 0 && conDato.length === filas.length;
    const vueltas = leidas.flatMap(l => l.vuelve === null ? [] : [l.vuelve]);
    const texto = mejor === null ? 'sin dato' : agotada
      ? vueltas.length ? textoReinicio(Math.min(...vueltas), ahora).replace('reinicia', 'vuelve') : 'sin cuota'
      : `${mejor.toLocaleString('es-CR')} %`;
    return { proveedor: nombres[proveedor], cuentas: leidas.map(l => l.restante), texto, agotada, detalle: resumirCuotas(filas, ahora).detalles.join('\n') };
  });
}
