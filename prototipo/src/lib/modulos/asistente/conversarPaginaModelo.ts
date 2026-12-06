import type { ConversacionBot } from './conversacionModelo';

export function contarMensajes(conversaciones: readonly ConversacionBot[]): number {
  return conversaciones.reduce((total, conversacion) => total + conversacion.mensajes.length, 0);
}
