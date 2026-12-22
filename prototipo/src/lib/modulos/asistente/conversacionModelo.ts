export type MensajeBot = { id: string; rol: 'usuario' | 'asistente'; texto: string; fecha: number };
export type ConversacionBot = { id: string; titulo?: string; proyecto?: string; mensajes: MensajeBot[] };

export const MAX_TITULO_CONVERSACION = 70;

export function normalizarTitulo(titulo: unknown): string | undefined {
  if (typeof titulo !== 'string') return undefined;
  const limpio = titulo.trim().replace(/\s+/g, ' ').slice(0, MAX_TITULO_CONVERSACION).trim();
  return limpio || undefined;
}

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
    const titulo = normalizarTitulo(chat.titulo);
    const proyecto = typeof chat.proyecto === 'string' && chat.proyecto ? { proyecto: chat.proyecto } : {};
    return mensajes.length ? [{ id: chat.id, ...(titulo ? { titulo } : {}), ...proyecto, mensajes }] : [];
  });
}

export function agregarMensaje(conversaciones: readonly ConversacionBot[], id: string, mensaje: MensajeBot, proyecto?: string): ConversacionBot[] {
  const existente = conversaciones.find(chat => chat.id === id);
  const vinculo = existente?.proyecto ?? proyecto;
  const titulo = normalizarTitulo(existente?.titulo);
  const actual = {
    id,
    ...(titulo ? { titulo } : {}),
    ...(vinculo ? { proyecto: vinculo } : {}),
    mensajes: [...(existente?.mensajes ?? []), mensaje],
  };
  return [actual, ...conversaciones.filter(chat => chat.id !== id)];
}

export function renombrarConversacion(conversaciones: readonly ConversacionBot[], id: string, titulo: string): ConversacionBot[] {
  const limpio = normalizarTitulo(titulo);
  return conversaciones.map(chat => {
    if (chat.id !== id) return chat;
    const { titulo: _anterior, ...resto } = chat;
    return limpio ? { ...resto, titulo: limpio } : resto;
  });
}

/** Mensajes recientes, sin el que se está enviando, para que se entiendan las preguntas de seguimiento. */
export function mensajesPrevios(mensajes: readonly MensajeBot[]): Pick<MensajeBot, 'rol' | 'texto'>[] {
  return mensajes.slice(0, -1).slice(-4).map(({ rol, texto }) => ({ rol, texto: texto.slice(0, 600) }));
}

export function tituloConversacion(chat: ConversacionBot): string {
  const propio = normalizarTitulo(chat.titulo);
  if (propio) return propio;
  const texto = chat.mensajes.find(m => m.rol === 'usuario')?.texto.trim().replace(/\s+/g, ' ');
  return texto?.slice(0, MAX_TITULO_CONVERSACION) || 'Conversación';
}

export function formatearConversacion(chat: ConversacionBot): string {
  return chat.mensajes
    .map(m => `${m.rol === 'usuario' ? 'Tú' : 'Quimera'}: ${m.texto.trim()}`)
    .join('\n\n');
}

export function recuperarConversaciones(guardadas: ConversacionBot[], actuales: readonly ConversacionBot[]): ConversacionBot[] {
  let resultado = guardadas;
  for (const chat of [...actuales].reverse()) {
    const guardada = guardadas.find(g => g.id === chat.id);
    const ids = new Set(guardada?.mensajes.map(m => m.id));
    for (const mensaje of chat.mensajes) {
      if (!ids.has(mensaje.id)) resultado = agregarMensaje(resultado, chat.id, mensaje, chat.proyecto);
    }
    if (chat.titulo && !guardada?.titulo) resultado = renombrarConversacion(resultado, chat.id, chat.titulo);
  }
  return resultado;
}
