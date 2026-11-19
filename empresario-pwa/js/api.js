/* ============================================================
   Castor · Capa de API aislada (simulada localmente por ahora)
   Lista para conectarse a un servidor real sin tocar la interfaz.
   ============================================================ */

/**
 * Publica el trabajo del empresario de forma simulada (sin red).
 * Cuando exista el backend, solo se reemplaza el cuerpo de esta función.
 *
 * @param {{
 *   resumen: string,
 *   presupuestoMin: number,
 *   presupuestoMax: number,
 *   duracionSeg?: number,
 *   mimeType?: string,
 *   tieneAudio?: boolean
 * }} payload
 */
export async function enviarTrabajo(payload) {
  await new Promise((resolve) => setTimeout(resolve, 260));

  return {
    id: 'trab-' + Date.now().toString(36),
    estado: 'En curso',
    titulo: 'Inventario y ventas conectados',
    consultoresVieron: 4,
    consultorAsignado: 'Ana Mora · 4.8 ★',
    hitoActual: '1 de 3 · Diseño ($300)',
    avancePorcentaje: 33,
    publicadoEn: new Date().toISOString(),
    resumenEnviado: payload.resumen,
    tieneAudio: Boolean(payload.tieneAudio),
  };
}
