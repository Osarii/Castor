export const CLAVE_VERSIONES = 'quimera:notas-versiones:v1';
export const MAX_VERSIONES = 10;
export const MAX_TEXTO = 64 * 1024;
export const MAX_TOTAL = 256 * 1024;

export type VersionNota = Readonly<{ id: string; fecha: string; texto: string }>;
export type HistorialNotas = Readonly<{
  versiones: readonly VersionNota[];
  error: string;
}>;
type Almacen = Pick<Storage, 'getItem' | 'setItem'>;

function validar(valor: unknown): asserts valor is VersionNota[] {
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

export function leerVersiones(almacen?: Almacen): HistorialNotas {
  try {
    const guardado = (almacen ?? localStorage).getItem(CLAVE_VERSIONES);
    const versiones: unknown = guardado === null ? [] : JSON.parse(guardado);
    validar(versiones);
    return { versiones, error: '' };
  } catch {
    return { versiones: [], error: 'No se pudo leer el historial o contiene datos inválidos. No se modificará. Tus apuntes siguen disponibles.' };
  }
}

function comprobar(historial: HistorialNotas) {
  if (historial.error) throw Error(historial.error);
}

function persistir(versiones: readonly VersionNota[], almacen: Almacen): HistorialNotas {
  try { almacen.setItem(CLAVE_VERSIONES, JSON.stringify(versiones)); }
  catch { throw Error('No se pudo guardar el historial en este dispositivo. Se conservan las versiones y el borrador.'); }
  return { versiones, error: '' };
}

export function guardarVersion(historial: HistorialNotas, texto: string, almacen: Almacen = localStorage): HistorialNotas {
  comprobar(historial);
  if (texto.length === 0) throw Error('Escribe un apunte antes de guardar una versión.');
  if (historial.versiones.at(-1)?.texto === texto) throw Error('El texto ya existe en la última versión.');
  if (historial.versiones.length >= MAX_VERSIONES) throw Error('El límite es de 10 versiones. Elimina una versión para liberar espacio.');
  const encoder = new TextEncoder();
  const bytes = encoder.encode(texto).byteLength;
  if (bytes > MAX_TEXTO) throw Error('La versión supera los 64 KiB de texto UTF-8.');
  const total = historial.versiones.reduce((suma, version) => suma + encoder.encode(version.texto).byteLength, bytes);
  if (total > MAX_TOTAL) throw Error('El historial superaría los 256 KiB de texto UTF-8. Elimina una versión para liberar espacio.');
  const version = { id: crypto.randomUUID(), fecha: new Date().toISOString(), texto };
  return persistir([...historial.versiones, version], almacen);
}

export function eliminarVersion(historial: HistorialNotas, id: string, confirmado: boolean, almacen: Almacen = localStorage): HistorialNotas {
  comprobar(historial);
  if (!confirmado) return historial;
  if (!historial.versiones.some(version => version.id === id)) throw Error('La versión ya no está disponible.');
  return persistir(historial.versiones.filter(version => version.id !== id), almacen);
}

export function seleccionarVersion(historial: HistorialNotas, id: string): VersionNota | undefined {
  return historial.versiones.find(version => version.id === id);
}
