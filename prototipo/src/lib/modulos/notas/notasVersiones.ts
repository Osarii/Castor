import { CLAVE_VERSIONES, MAX_VERSIONES, MAX_TEXTO, MAX_TOTAL, validarVersiones, type VersionNota, type HistorialNotas, type Almacen } from './modelo';

export function leerVersiones(almacen?: Almacen): HistorialNotas {
  try {
    const guardado = (almacen ?? localStorage).getItem(CLAVE_VERSIONES);
    const versiones: unknown = guardado === null ? [] : JSON.parse(guardado);
    validarVersiones(versiones);
    return { versiones, error: '' };
  } catch {
    return { versiones: [], error: 'No se pudo leer el historial o contiene datos inválidos. No se modificará. Tus apuntes siguen disponibles.' };
  }
}

function comprobar(historial: HistorialNotas, almacen: Almacen) {
  if (historial.error) throw Error(historial.error);
  const actual = leerVersiones(almacen);
  if (actual.error) throw Error(actual.error);
  if (JSON.stringify(actual.versiones) !== JSON.stringify(historial.versiones)) {
    throw Error('El historial cambió en otra ventana. Recarga las versiones antes de reintentar. Los apuntes se conservan.');
  }
}

export function conHistorialExclusivo<T>(accion: () => T): Promise<T> {
  if (typeof navigator === 'undefined' || !navigator.locks) return Promise.reject(Error('Este entorno no permite bloquear el historial. No se modificará.'));
  return navigator.locks.request(CLAVE_VERSIONES, accion);
}

function persistir(versiones: readonly VersionNota[], almacen: Almacen): HistorialNotas {
  try { almacen.setItem(CLAVE_VERSIONES, JSON.stringify(versiones)); }
  catch { throw Error('No se pudo guardar el historial en este dispositivo. Se conservan las versiones y el borrador.'); }
  return { versiones, error: '' };
}

export function guardarVersion(historial: HistorialNotas, texto: string, almacen: Almacen = localStorage): HistorialNotas {
  comprobar(historial, almacen);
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
  comprobar(historial, almacen);
  if (!confirmado) return historial;
  if (!historial.versiones.some(version => version.id === id)) throw Error('La versión ya no está disponible.');
  return persistir(historial.versiones.filter(version => version.id !== id), almacen);
}

