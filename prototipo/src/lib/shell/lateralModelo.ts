import type { TonoLado } from '$lib/modulos/hoy/portadaHoyModelo';

export type TonoLateral = 'trabaja' | 'necesita' | 'quieto';

/** Lo que dice cada proyecto bajo su nombre. Con una fase en juego la cuenta es la de esa fase, igual que en Hoy. */
export function estadoLateral(detalle: string | undefined, lados: readonly TonoLado[]) {
  const listas = lados.filter(l => l === 'lista').length;
  const enJuego = lados.findIndex(l => l === 'curso' || l === 'atencion');
  // Un plan en curso cuya fase falló no tiene a nadie trabajando.
  const detenido = detalle === 'Trabajando' && lados.includes('atencion') && !lados.includes('curso');
  const tono: TonoLateral = detalle === 'Requiere atención' || detenido ? 'necesita' : detalle === 'Trabajando' || detalle === 'Analizando' ? 'trabaja' : 'quieto';
  const terminado = tono === 'quieto' && lados.length > 0 && listas === lados.length;
  return {
    tono,
    texto: detenido ? 'Se detuvo' : tono === 'necesita' ? 'Te necesita' : terminado ? 'Terminado' : detalle || 'Sin dato',
    cuenta: lados.length ? `${tono !== 'quieto' && enJuego >= 0 ? enJuego + 1 : listas}/${lados.length}` : '',
  };
}
