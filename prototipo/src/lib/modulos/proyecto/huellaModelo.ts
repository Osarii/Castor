import type { RespuestaActividadCorrida } from '$lib/servicios/vistaFases';

export function avisoHuella(resumen: RespuestaActividadCorrida['huella_sistema']) {
  const escrituras = resumen?.escrituras_bloqueadas ?? 0;
  if (escrituras > 0) return { bloqueo: true, texto: escrituras === 1
    ? 'El agente intentó escribir fuera de su alcance una vez'
    : `El agente intentó escribir fuera de su alcance ${escrituras} veces` };
  return resumen?.no_disponible ? { bloqueo: false, texto: 'Huella del sistema no disponible' } : undefined;
}

/** «No disponible» se dice una sola vez, con la fase más reciente. Los intentos bloqueados quedan uno por fase. */
export function juntarHuellas<T extends { aviso: string; bloqueo: boolean }>(avisos: T[]): T[] {
  const sin = avisos.filter(a => !a.bloqueo), ultima = sin.at(-1);
  return [...avisos.filter(a => a.bloqueo), ...(ultima ? [{ ...ultima, aviso: sin.length > 1 ? `${ultima.aviso} en ${sin.length} fases` : ultima.aviso }] : [])];
}
