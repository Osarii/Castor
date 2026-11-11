/**
 * @fileoverview Almacenamiento local tolerante a fallos para la biblioteca de Style Packs
 * y el estilo activo asignado a proyectos en Castor.
 */

const CLAVE_BIBLIOTECA = 'castor_estilos_biblioteca';
const CLAVE_PACK_ACTIVO = 'castor_estilos_pack_activo';

/**
 * Memoria volátil de respaldo en caso de que localStorage no esté disponible
 * (por ejemplo en entornos de prueba o restricciones de seguridad del navegador).
 */
const memoriaRespaldo = {
  biblioteca: new Set(['castor-minimal']), // El pack gratuito viene en la biblioteca por omisión
  packActivo: 'castor-minimal',
};

/**
 * Verifica si localStorage está disponible y operativo.
 * @returns {boolean}
 */
function esStorageDisponible() {
  try {
    if (typeof window === 'undefined' || !window.localStorage) {
      return false;
    }
    const prueba = '__castor_storage_test__';
    window.localStorage.setItem(prueba, '1');
    window.localStorage.removeItem(prueba);
    return true;
  } catch {
    return false;
  }
}

/**
 * Obtiene la lista de IDs de Style Packs presentes en la biblioteca del usuario.
 * @returns {string[]}
 */
export function obtenerBiblioteca() {
  if (!esStorageDisponible()) {
    return Array.from(memoriaRespaldo.biblioteca);
  }

  try {
    const raw = window.localStorage.getItem(CLAVE_BIBLIOTECA);
    if (!raw) {
      // Inicializar con el pack gratuito disponible por defecto
      const inicial = ['castor-minimal'];
      window.localStorage.setItem(CLAVE_BIBLIOTECA, JSON.stringify(inicial));
      return inicial;
    }
    const parseado = JSON.parse(raw);
    if (Array.isArray(parseado)) {
      return parseado.filter((id) => typeof id === 'string');
    }
    return ['castor-minimal'];
  } catch {
    return Array.from(memoriaRespaldo.biblioteca);
  }
}

/**
 * Comprueba si un pack específico está adquirido/obtenido en la biblioteca.
 * @param {string} id
 * @returns {boolean}
 */
export function estaEnBiblioteca(id) {
  if (!id) return false;
  const lista = obtenerBiblioteca();
  return lista.includes(id);
}

/**
 * Agrega un pack a la biblioteca del usuario de forma idempotente y tolerante a fallos.
 * @param {string} id
 * @returns {string[]} Lista actualizada de IDs en la biblioteca.
 */
export function agregarABiblioteca(id) {
  if (!id || typeof id !== 'string') {
    return obtenerBiblioteca();
  }

  const actual = new Set(obtenerBiblioteca());
  actual.add(id);
  const arr = Array.from(actual);

  memoriaRespaldo.biblioteca.add(id);

  if (esStorageDisponible()) {
    try {
      window.localStorage.setItem(CLAVE_BIBLIOTECA, JSON.stringify(arr));
    } catch {
      // Ignorar fallo de almacenamiento si la cuota está excedida
    }
  }

  return arr;
}

/**
 * Obtiene el ID del Style Pack actualmente seleccionado para usarse en proyectos.
 * @returns {string|null}
 */
export function obtenerPackActivo() {
  if (!esStorageDisponible()) {
    return memoriaRespaldo.packActivo;
  }

  try {
    const activo = window.localStorage.getItem(CLAVE_PACK_ACTIVO);
    return activo || memoriaRespaldo.packActivo || 'castor-minimal';
  } catch {
    return memoriaRespaldo.packActivo;
  }
}

/**
 * Guarda el Style Pack seleccionado para aplicar en los proyectos.
 * @param {string} id
 */
export function guardarPackActivo(id) {
  if (!id || typeof id !== 'string') return;
  memoriaRespaldo.packActivo = id;

  if (esStorageDisponible()) {
    try {
      window.localStorage.setItem(CLAVE_PACK_ACTIVO, id);
    } catch {
      // Fallback tolerante
    }
  }
}
