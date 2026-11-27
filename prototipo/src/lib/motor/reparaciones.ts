// Regla de las 3 reparaciones de Quimera.
// Módulo puro: no depende de Svelte, de Supabase ni del reloj.

/** Fases posibles de un trabajo dentro de la regla de reparaciones. */
export type EstadoTrabajo = 'en_marcha' | 'reparando' | 'pausado' | 'terminado';

/** Estado de entrada de la regla: la fase actual y las reparaciones ya usadas. */
export type EstadoActual = {
  estado: EstadoTrabajo;
  reparaciones: number;
};

/** Resultado de un intento del agente: terminó bien o falló con un motivo. */
export type ResultadoIntento =
  | { ok: true }
  | { ok: false; motivo: string };

/** Decisión que toma la regla después de cada intento. */
export type Paso = {
  estado: EstadoTrabajo;
  reparaciones: number;
  avisarFde: boolean;
};

export const MAX_REPARACIONES = 3;

const FASES: readonly EstadoTrabajo[] = [
  'en_marcha',
  'reparando',
  'pausado',
  'terminado',
];

/**
 * Calcula el siguiente paso de un trabajo.
 *
 * - Un intento correcto termina el trabajo.
 * - Un fallo suma una reparación y deja el trabajo «reparando».
 * - Al fallar la tercera reparación, el trabajo queda «pausado» y hay que avisar al FDE.
 * - Un trabajo pausado o terminado ya no admite más intentos.
 *
 * Lanza `TypeError` o `RangeError` si la entrada no es válida. Así el llamador
 * no puede corromper el contador ni saltarse la regla por accidente.
 */
export function siguientePaso(estado: EstadoActual, resultado: ResultadoIntento): Paso {
  if (estado === null || typeof estado !== 'object') {
    throw new TypeError('El estado del trabajo es obligatorio.');
  }
  if (!FASES.includes(estado.estado)) {
    throw new TypeError(`Estado de trabajo inválido: ${String(estado.estado)}.`);
  }
  if (!Number.isInteger(estado.reparaciones) || estado.reparaciones < 0) {
    throw new RangeError('Las reparaciones usadas deben ser un entero mayor o igual a 0.');
  }
  if (estado.reparaciones > MAX_REPARACIONES) {
    throw new RangeError(`Las reparaciones usadas no pueden superar ${MAX_REPARACIONES}.`);
  }

  if (resultado === null || typeof resultado !== 'object' || typeof resultado.ok !== 'boolean') {
    throw new TypeError('El resultado del intento debe indicar ok: true o ok: false.');
  }
  if (!resultado.ok && (typeof resultado.motivo !== 'string' || resultado.motivo.trim() === '')) {
    throw new TypeError('Un intento fallido debe incluir un motivo no vacío.');
  }

  if (estado.estado === 'pausado') {
    throw new Error('El trabajo está pausado: no se puede reparar de nuevo.');
  }
  if (estado.estado === 'terminado') {
    throw new Error('El trabajo ya terminó: no admite más intentos.');
  }

  if (resultado.ok) {
    return { estado: 'terminado', reparaciones: estado.reparaciones, avisarFde: false };
  }

  if (estado.reparaciones === MAX_REPARACIONES) {
    return { estado: 'pausado', reparaciones: MAX_REPARACIONES, avisarFde: true };
  }
  const reparaciones = estado.reparaciones + 1;
  return { estado: 'reparando', reparaciones, avisarFde: false };
}
