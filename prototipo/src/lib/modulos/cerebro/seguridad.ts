export interface EstadoSeguridad { activo: boolean }
export interface InformeSeguridad {
  base: string;
  paquetes: { ecosistema: string; nombre: string; version: string }[];
  hallazgos: { nivel: 'bien' | 'revisar' | 'rompe'; mensaje: string; archivo: string | null; linea: number | null }[];
}
export function resumenSeguridad(i: InformeSeguridad): string {
  if (i.hallazgos.some(h => h.nivel === 'rompe')) return 'Rompe: hay secretos, vulnerabilidades o posibles suplantaciones.';
  if (i.hallazgos.some(h => h.nivel === 'revisar')) return 'Revisar: faltan comprobaciones o versiones exactas.';
  return 'Sin riesgos identificados en lo comprobado. No garantiza ausencia de secretos ni vulnerabilidades.';
}
