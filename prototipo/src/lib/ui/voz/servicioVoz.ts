import { Channel, invoke } from '@tauri-apps/api/core';
import type { ModeloVoz } from './dictadoModelo';

const clave = 'quimera-modelo-voz-v1';
export const modeloVozGuardado = (): ModeloVoz => {
  try { return localStorage.getItem(clave) === 'rapido' ? 'rapido' : 'preciso'; }
  catch { return 'preciso'; }
};
export const guardarModeloVoz = (modelo: ModeloVoz) => localStorage.setItem(clave, modelo);

export const vozEstado = (modelo: ModeloVoz) =>
  invoke<{ activo: ModeloVoz; instalado: boolean; bytes: number }>('voz_estado', { modelo });

export function descargarVoz(modelo: ModeloVoz, alProgreso: (bytes: number) => void) {
  const progreso = new Channel<number>();
  progreso.onmessage = alProgreso;
  return invoke<void>('voz_descargar_modelo', { modelo, progreso });
}

export function transcribirAudio(pcm: Float32Array, modelo: ModeloVoz) {
  return invoke<{ texto: string; segundos_audio: number; segundos_proceso: number }>(
    'transcribir_audio',
    new Uint8Array(pcm.buffer, pcm.byteOffset, pcm.byteLength),
    { headers: { 'x-quimera-voz': modelo } },
  );
}
