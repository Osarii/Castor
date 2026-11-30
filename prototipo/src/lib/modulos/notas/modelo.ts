export const CLAVE_VERSIONES = 'quimera:notas-versiones:v1';
export const MAX_VERSIONES = 10;
export const MAX_TEXTO = 64 * 1024;
export const MAX_TOTAL = 256 * 1024;

export type VersionNota = Readonly<{ id: string; fecha: string; texto: string }>;
export type HistorialNotas = Readonly<{
  versiones: readonly VersionNota[];
  error: string;
}>;
export type Almacen = Pick<Storage, 'getItem' | 'setItem'>;

export function validarVersiones(valor: unknown): asserts valor is VersionNota[] {
  if (!Array.isArray(valor) || valor.length > MAX_VERSIONES) throw Error('Historial inválido');
  const ids = new Set<string>();
  let total = 0;
  const encoder = new TextEncoder();
  for (const version of valor) {
    if (!version || typeof version !== 'object' ||
        typeof version.id !== 'string' || !version.id.trim() || ids.has(version.id) ||
        typeof version.fecha !== 'string' || !Number.isFinite(Date.parse(version.fecha)) ||
        new Date(version.fecha).toISOString() !== version.fecha ||
        typeof version.texto !== 'string' || version.texto.length === 0) throw Error('Historial inválido');
    ids.add(version.id);
    const bytes = encoder.encode(version.texto).byteLength;
    if (bytes > MAX_TEXTO) throw Error('Revisión demasiado grande');
    total += bytes;
  }
  if (total > MAX_TOTAL) throw Error('Historial demasiado grande');
}

export function seleccionarVersion(historial: HistorialNotas, id: string): VersionNota | undefined {
  return historial.versiones.find(version => version.id === id);
}
