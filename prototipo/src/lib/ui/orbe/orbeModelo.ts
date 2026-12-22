import type { Estado } from '$lib/modulos/asistente/modelo';
import type { Gesto } from './figura';

export const estilosOrbe = {
  reposo: { gesto: 'reposo', tono: '--txt2', velocidad: 1, limite: Infinity, etiqueta: 'Disponible' },
  escuchando: { gesto: 'pulsos', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Escuchando' },
  pensando: { gesto: 'rodar', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Pensando' },
  razonando: { gesto: 'rodar', tono: '--pri', velocidad: .7, limite: Infinity, etiqueta: 'Razonando' },
  herramienta: { gesto: 'pasos', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Usando herramienta' },
  resultado: { gesto: 'abrir', tono: '--pri', velocidad: 1.4, limite: Infinity, etiqueta: 'Leyendo resultado' },
  escribiendo: { gesto: 'relevo', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Escribiendo' },
  esperando: { gesto: 'abrir', tono: '--atn', velocidad: .8, limite: Infinity, etiqueta: 'Esperando tu respuesta' },
  segundoPlano: { gesto: 'rodar', tono: '--pri', velocidad: .5, limite: Infinity, etiqueta: 'Trabajando en segundo plano' },
  reintentando: { gesto: 'retroceso', tono: '--atn', velocidad: 1, limite: Infinity, etiqueta: 'Reintentando' },
  compactando: { gesto: 'compactar', tono: '--pri', velocidad: 1, limite: Infinity, etiqueta: 'Resumiendo el contexto' },
  error: { gesto: 'rota', tono: '--rojo', velocidad: 0, limite: 0, etiqueta: 'Error' },
  listo: { gesto: 'armar', tono: '--pri', velocidad: 1, limite: 5, etiqueta: 'Listo' },
} as const satisfies Record<string, { gesto: Gesto; tono: string; velocidad: number; limite: number; etiqueta: string }>;

export type EstadoOrbe = keyof typeof estilosOrbe;

/** Cuadros por segundo: en reposo la figura sigue girando, pero a la mitad para gastar poco. */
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
