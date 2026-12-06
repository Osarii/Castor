import type { RespuestaActividadCorrida } from '$lib/servicios/vistaFases';

export function avisoHuella(resumen: RespuestaActividadCorrida['huella_sistema']) {
  const escrituras = resumen?.escrituras_bloqueadas ?? 0;
  if (escrituras > 0) return { bloqueo: true, texto: escrituras === 1
    ? 'El agente intentó escribir fuera de su alcance una vez'
    : `El agente intentó escribir fuera de su alcance ${escrituras} veces` };
  return resumen?.no_disponible ? { bloqueo: false, texto: 'Huella del sistema no disponible' } : undefined;
}
