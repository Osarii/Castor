import type { Estado } from '$lib/modulos/asistente/modelo';
import type { OrbState } from './motor/types';

export const estilosOrbe = {
  reposo: { modo: 'breathing', tono: '--txt2', velocidad: .6, limite: 5, etiqueta: 'Disponible' },
  escuchando: { modo: 'listening', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Escuchando' },
  pensando: { modo: 'working', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Pensando' },
  razonando: { modo: 'solving', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Razonando' },
  herramienta: { modo: 'searching', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Usando herramienta' },
  resultado: { modo: 'connecting', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Leyendo resultado' },
  escribiendo: { modo: 'composing', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Escribiendo' },
  esperando: { modo: 'shaping', tono: '--atn', velocidad: .8, limite: Infinity, etiqueta: 'Esperando tu respuesta' },
  error: { modo: 'breathing', tono: '--rojo', velocidad: 0, limite: 0, etiqueta: 'Error' },
  listo: { modo: 'breathing', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Listo' },
} as const satisfies Record<string, { modo: OrbState; tono: string; velocidad: number; limite: number; etiqueta: string }>;

export type EstadoOrbe = keyof typeof estilosOrbe;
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
