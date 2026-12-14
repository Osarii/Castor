import type { Estado } from '$lib/modulos/asistente/modelo';
import type { EstadoPuntos } from './puntos';

export const estilosOrbe = {
  reposo: { forma: 'base', variante: 'default', tono: '--txt2', velocidad: .6, limite: Infinity, etiqueta: 'Disponible' },
  escuchando: { forma: 'searching', variante: 'lighthouse', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Escuchando' },
  pensando: { forma: 'working', variante: 'default', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Pensando' },
  razonando: { forma: 'reasoning', variante: 'default', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Razonando' },
  herramienta: { forma: 'searching', variante: 'default', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Usando herramienta' },
  resultado: { forma: 'reasoning', variante: 'twins', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Leyendo resultado' },
  escribiendo: { forma: 'working', variante: 'gyro', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Escribiendo' },
  esperando: { forma: 'waiting', variante: 'default', tono: '--atn', velocidad: .8, limite: Infinity, etiqueta: 'Esperando tu respuesta' },
  segundoPlano: { forma: 'background', variante: 'spiral', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Trabajando en segundo plano' },
  reintentando: { forma: 'retrying', variante: 'default', tono: '--atn', velocidad: 1, limite: Infinity, etiqueta: 'Reintentando' },
  compactando: { forma: 'compacting', variante: 'default', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Resumiendo el contexto' },
  error: { forma: 'base', variante: 'default', tono: '--rojo', velocidad: 0, limite: 0, etiqueta: 'Error' },
  listo: { forma: 'base', variante: 'default', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Listo' },
} as const satisfies Record<string, { forma: EstadoPuntos; variante: string; tono: string; velocidad: number; limite: number; etiqueta: string }>;

export type EstadoOrbe = keyof typeof estilosOrbe;

/** Cuadros por segundo: en reposo el orbe sigue girando, pero a la mitad para gastar poco. */
export const FPS_ORBE = 60;
export const FPS_REPOSO = 30;
export function fpsOrbe(estado: EstadoOrbe): number { return estado === 'reposo' ? FPS_REPOSO : FPS_ORBE; }
export type ActividadOrbe = 'dictado' | 'razonamiento' | 'herramienta' | 'resultado' | 'texto';

export function estadoOrbe({ estado, ultimaActividad, hayBorrador, yaRespondio }: {
  estado: Estado;
  ultimaActividad?: ActividadOrbe;
  hayBorrador: boolean;
  yaRespondio: boolean;
}): EstadoOrbe {
  if (ultimaActividad === 'dictado') return 'escuchando';
  if (estado === 'error') return 'error';
  if (estado === 'esperando' || hayBorrador) return 'esperando';
  if (estado === 'pensando' || estado === 'ejecutando' || estado === 'comprobando') {
    switch (ultimaActividad) {
      case 'razonamiento': return 'razonando';
      case 'herramienta': return 'herramienta';
      case 'resultado': return 'resultado';
      case 'texto': return 'escribiendo';
    }
    return 'pensando';
  }
  return estado === 'listo' || yaRespondio ? 'listo' : 'reposo';
}
