// Manejo y normalización de errores provenientes del servidor de Quimera (Go/Rust local en 127.0.0.1:8080).

export type TipoErrorServidor = 'sin_conexion' | 'no_autorizado' | 'sin_token' | 'servidor' | 'desconocido';

export interface ErrorServidorQuimera {
  tipo: TipoErrorServidor;
  mensaje: string;
}

/**
 * Normaliza cualquier error del backend (ErrorServicio de Tauri o excepciones JS)
 * a una estructura tipada y predecible.
 */
export function normalizarErrorServidor(err: unknown): ErrorServidorQuimera {
  if (typeof err === 'object' && err !== null) {
    const obj = err as Record<string, unknown>;
    if (typeof obj.tipo === 'string') {
      const tipo = (['sin_conexion', 'no_autorizado', 'sin_token', 'servidor'].includes(obj.tipo)
        ? obj.tipo
        : 'servidor') as TipoErrorServidor;
      return {
        tipo,
        mensaje:
          typeof obj.mensaje === 'string' && obj.mensaje
            ? obj.mensaje
            : 'No se pudo conectar con el servidor de Quimera.',
      };
    }
    if (typeof obj.message === 'string') {
      const msg = obj.message;
      if (msg.includes('sin_conexion') || msg.includes('ECONNREFUSED') || msg.includes('Failed to fetch') || msg.includes('timeout')) {
        return { tipo: 'sin_conexion', mensaje: msg };
      }
      if (msg.includes('no_autorizado') || msg.includes('401')) {
        return { tipo: 'no_autorizado', mensaje: msg };
      }
      if (msg.includes('sin_token')) {
        return { tipo: 'sin_token', mensaje: msg };
      }
      return { tipo: 'servidor', mensaje: msg };
    }
  }
  if (typeof err === 'string') {
    if (err.includes('sin_conexion') || err.includes('ECONNREFUSED') || err.includes('Failed to fetch')) {
      return { tipo: 'sin_conexion', mensaje: err };
    }
    if (err.includes('no_autorizado')) {
      return { tipo: 'no_autorizado', mensaje: err };
    }
    if (err.includes('sin_token')) {
      return { tipo: 'sin_token', mensaje: err };
    }
    return { tipo: 'servidor', mensaje: err };
  }
  return { tipo: 'servidor', mensaje: 'No se pudo conectar con el servidor de Quimera.' };
}
