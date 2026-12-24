import { nombres, ventanas, type CuentaCuota, type Lectura } from './modelo';

export const periodosCuota = ['Sesión', 'Semana'] as const;
export type PeriodoCuota = typeof periodosCuota[number];

export function resumirCuotas(cuentas: CuentaCuota[], lecturas: Record<string, Lectura>, periodo: PeriodoCuota, ahora = Date.now()) {
  const filas = cuentas.map(cuenta => {
    const id = `${cuenta.proveedor}:${cuenta.id}`;
    const lectura = lecturas[id];
    const ventana = ventanas(lectura, ahora).find(v => v.nombre === periodo)!;
    return { id, cuenta, lectura, ventana };
  });
  return {
    filas,
    proveedores: new Set(cuentas.map(cuenta => cuenta.proveedor)).size,
    conDatos: filas.filter(fila => fila.ventana.usado !== null || fila.ventana.tokensLocales !== null).length,
  };
}

export type FilaCuota = { id: string; cuenta: CuentaCuota; lectura?: Lectura; ventanas: ReturnType<typeof ventanas>; agotada: boolean; restante: number | null; vuelve: number | null };

export function filasCuota(cuentas: CuentaCuota[], lecturas: Record<string, Lectura>, ahora = Date.now()): FilaCuota[] {
  return cuentas.map(cuenta => {
    const id = `${cuenta.proveedor}:${cuenta.id}`, lectura = lecturas[id], lista = ventanas(lectura, ahora);
    // Una ventana que ya se reinició no dice nada de lo que queda ahora.
    const vigentes = lista.filter(v => v.restante !== null && !v.reinicioPasado);
    const sinCuota = vigentes.filter(v => v.restante === 0);
    const marcas = sinCuota.map(v => v.marcaReinicio);
    return {
      id, cuenta, lectura, ventanas: lista, agotada: sinCuota.length > 0,
      restante: vigentes.length ? Math.min(...vigentes.map(v => v.restante!)) : null,
      // Con las dos ventanas agotadas, vuelve cuando se reinicia la última.
      vuelve: marcas.length && marcas.every(m => m !== null) ? Math.max(...marcas as number[]) : null,
    };
  });
}

const cuando = (marca: number, weekday: 'long' | 'short' = 'long') => new Date(marca).toLocaleString('es-CR', { weekday, hour: 'numeric', minute: '2-digit' });
export const nombreCuenta = (c: CuentaCuota) => `${nombres[c.proveedor]}, ${c.nombre}`;

/** Lo primero que se lee en Cuotas. */
export function focoCuotas(filas: FilaCuota[]) {
  const agotadas = filas.filter(f => f.agotada), conDato = filas.filter(f => f.restante !== null);
  const vuelve = agotadas.map(f => f.vuelve).filter(m => m !== null).sort((a, b) => a - b)[0] ?? null;
  const pueden = conDato.length > agotadas.length;
  if (agotadas.length) return {
    titulo: agotadas.length === 1 ? `${nombres[agotadas[0].cuenta.proveedor]} se quedó sin cuota` : `${agotadas.length} cuentas sin cuota`,
    detalle: [agotadas.length === 1 ? `Cuenta ${agotadas[0].cuenta.nombre}.` : '', vuelve === null ? 'No se sabe cuándo vuelve.' : `${agotadas.length === 1 ? 'Vuelve' : 'La primera vuelve'} el ${cuando(vuelve).replace(/\.$/, '')}.`, pueden ? 'Las otras pueden seguir.' : ''].filter(Boolean).join(' '),
    mal: true, vuelve: vuelve === null ? 'Sin dato' : cuando(vuelve, 'short'),
  };
  if (!conDato.length) return { titulo: 'Todavía no hay lecturas', detalle: 'Elegí una cuenta y consultá su cuota.', mal: false, vuelve: '—' };
  const baja = conDato.reduce((a, b) => b.restante! < a.restante! ? b : a);
  return { titulo: 'Hay cuota', detalle: `La que va más baja es ${nombreCuenta(baja.cuenta)}: le queda ${Math.round(baja.restante!)} %.`, mal: false, vuelve: '—' };
}
