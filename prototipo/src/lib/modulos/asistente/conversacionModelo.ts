export type MensajeBot = { id: string; rol: 'usuario' | 'asistente'; texto: string; fecha: number };
export type ConversacionBot = { id: string; proyecto?: string; mensajes: MensajeBot[] };

export function leerConversaciones(texto: string): ConversacionBot[] {
  const datos: unknown = JSON.parse(texto);
  if (!Array.isArray(datos)) throw new Error('El historial local no tiene un formato válido.');
  const vistos = new Set<string>();
  return datos.flatMap(chat => {
    if (!chat || typeof chat.id !== 'string' || vistos.has(chat.id) || !Array.isArray(chat.mensajes)) return [];
    vistos.add(chat.id);
    const mensajes: MensajeBot[] = [];
    const ids = new Set<string>();
    for (const m of chat.mensajes) {
      if (!m || typeof m.id !== 'string' || ids.has(m.id) || (m.rol !== 'usuario' && m.rol !== 'asistente') ||
        typeof m.texto !== 'string' || !Number.isFinite(m.fecha) || Math.abs(m.fecha) > 8.64e15) continue;
      ids.add(m.id);
      mensajes.push({ id: m.id, rol: m.rol, texto: m.texto, fecha: m.fecha });
    }
    const proyecto = typeof chat.proyecto === 'string' && chat.proyecto ? { proyecto: chat.proyecto } : {};
    return mensajes.length ? [{ id: chat.id, ...proyecto, mensajes }] : [];
  });
}

export function agregarMensaje(conversaciones: readonly ConversacionBot[], id: string, mensaje: MensajeBot, proyecto?: string): ConversacionBot[] {
  const existente = conversaciones.find(chat => chat.id === id);
  const vinculo = existente?.proyecto ?? proyecto;
  const actual = { id, ...(vinculo ? { proyecto: vinculo } : {}), mensajes: [...(existente?.mensajes ?? []), mensaje] };
  return [actual, ...conversaciones.filter(chat => chat.id !== id)];
}

export function tituloConversacion(chat: ConversacionBot): string {
  const texto = chat.mensajes.find(m => m.rol === 'usuario')?.texto.trim().replace(/\s+/g, ' ');
  return texto?.slice(0, 70) || 'Conversación';
}

export function recuperarConversaciones(guardadas: ConversacionBot[], actuales: readonly ConversacionBot[]): ConversacionBot[] {
  let resultado = guardadas;
  for (const chat of [...actuales].reverse()) {
    const ids = new Set(guardadas.find(g => g.id === chat.id)?.mensajes.map(m => m.id));
    for (const mensaje of chat.mensajes) {
      if (!ids.has(mensaje.id)) resultado = agregarMensaje(resultado, chat.id, mensaje, chat.proyecto);
    }
  }
  return resultado;
}
