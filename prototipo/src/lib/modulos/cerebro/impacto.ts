export type NivelImpacto = 'bien' | 'revisar' | 'rompe';
export interface EstadoImpacto { activo: boolean; directorio_activo: boolean }
export interface CambioImpacto {
  archivo: string;
  simbolo: string | null;
  tipo: 'archivo_borrado' | 'simbolo_borrado' | 'firma_modificada';
  usuarios: string[];
  nivel: NivelImpacto;
}
export interface InformeImpacto {
  base: string;
  archivos_antes: number;
  archivos_despues: number;
  referencias_sin_resolver: number;
  cambios: CambioImpacto[];
  hallazgos: { nivel: NivelImpacto; mensaje: string; archivo: string | null; linea: number | null }[];
  limitaciones: string[];
}
export function resumenImpacto(i: InformeImpacto): string {
  if (i.hallazgos.some(h => h.nivel === 'rompe')) return 'Rompe: se borró algo que todavía tiene usos locales.';
  if (i.hallazgos.some(h => h.nivel === 'revisar')) return 'Revisar: hay firmas modificadas o comprobaciones incompletas.';
  return i.cambios.length ? 'Sin usos locales identificados en lo borrado.' : 'Sin borrados ni cambios de firma identificados.';
}
export function nombreCambio(c: CambioImpacto): string {
  return c.tipo === 'firma_modificada' ? 'Firma o estructura modificada' : c.tipo === 'archivo_borrado' ? 'Archivo borrado' : 'Símbolo borrado';
}
