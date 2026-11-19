// Utilidades puras para construir títulos neutros de solicitudes y validar renombrados.

export const MAX_TITULO_TRABAJO = 120;

export type PerfilBasico = {
  nombre?: string | null;
  negocio?: string | null;
};

/**
 * Construye un título neutro para una solicitud creada por el empresario:
 * - Si hay negocio: «Solicitud de {negocio}»
 * - Si no hay negocio pero sí nombre: «Solicitud de {nombre}»
 * - Si faltan ambos: «Nueva solicitud · {fecha corta en es-CR}»
 */
export function construirTituloSolicitud(
  perfil?: PerfilBasico | null,
  fecha: Date = new Date()
): string {
  const negocio = perfil?.negocio?.trim() ?? '';
  if (negocio) return `Solicitud de ${negocio}`;

  const nombre = perfil?.nombre?.trim() ?? '';
  if (nombre) return `Solicitud de ${nombre}`;

  const fechaCorta = fecha.toLocaleDateString('es-CR', {
    day: 'numeric',
    month: 'short',
  });
  return `Nueva solicitud · ${fechaCorta}`;
}

export type ResultadoValidacionTitulo =
  | { ok: true; titulo: string }
  | { ok: false; error: string };

/**
 * Valida y limpia un título editado por el FDE:
 * - Elimina espacios sobrantes al inicio, final y múltiples espacios internos.
 * - Exige entre 1 y 120 caracteres.
 */
export function validarNuevoTitulo(texto: string): ResultadoValidacionTitulo {
  const limpio = (texto ?? '').trim().replace(/\s+/g, ' ');
  if (limpio.length === 0) {
    return { ok: false, error: 'El título no puede estar vacío.' };
  }
  if (limpio.length > MAX_TITULO_TRABAJO) {
    return {
      ok: false,
      error: `El título puede tener como máximo ${MAX_TITULO_TRABAJO} caracteres.`,
    };
  }
  return { ok: true, titulo: limpio };
}
