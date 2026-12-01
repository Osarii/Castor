export type Nivel = 'bien' | 'revisar' | 'rompe';
export interface Hallazgo {
  origen: string; nivel: Nivel; mensaje: string; archivo: string | null; linea: number | null;
}
export interface Veredicto {
  nivel: Nivel; hallazgos: Hallazgo[]; no_ejecutadas: string[];
  base: string; candidato: string; destino: string; rama_destino: string; huella: string;
}
// El nivel llega calculado por contratos/; aquí solo se presenta.
export const titulosVeredicto: Record<Nivel, string> = {
  bien: 'Puedes traerlo', revisar: 'Revisa esto antes', rompe: 'No lo traigas',
};
export function agruparHallazgos(hallazgos: Hallazgo[]): { origen: string; hallazgos: Hallazgo[] }[] {
  const grupos = new Map<string, Hallazgo[]>();
  for (const h of hallazgos) {
    if (!grupos.has(h.origen)) grupos.set(h.origen, []);
    grupos.get(h.origen)!.push(h);
  }
  return [...grupos].map(([origen, hallazgos]) => ({ origen, hallazgos }));
}
export function aprobacionVeredicto(i: Veredicto, aceptarRompe: boolean) {
  if (i.nivel === 'rompe' && !aceptarRompe) throw new Error('Debes aceptar el riesgo de rompe por separado.');
  return { huella: i.huella, confirmado: true, aceptar_rompe: i.nivel === 'rompe' && aceptarRompe };
}
