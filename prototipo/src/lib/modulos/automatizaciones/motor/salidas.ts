import { nombresEstado, type Automatizacion, type Corrida } from './modelo';

export function crearEntrega(deps: {
  avisosActivos: () => boolean;
  enviarAvisosSistema: (avisos: { titulo: string; cuerpo: string }[]) => Promise<void>;
  agregarMensajeChat: (proyecto: string, mensaje: { id: string; rol: 'sistema'; texto: string }) => unknown;
}) {
  return async (a: Automatizacion, c: Corrida) => {
    if (c.prueba) return;
    if (c.estado !== 'lista' && c.estado !== 'lista_con_avisos' && c.estado !== 'error') return;
    const extracto = (c.resumen?.trim() || c.error?.trim() || '').split(/\r?\n/).slice(0, 4).join('\n').slice(0, 600);
    const estado = nombresEstado[c.estado];
    const tareas: Promise<unknown>[] = [];
    if (a.salida.aviso && deps.avisosActivos()) tareas.push(deps.enviarAvisosSistema([{
      titulo: a.nombre,
      cuerpo: extracto ? `${estado}. ${extracto}` : estado,
    }]));
    if (a.salida.chat_proyecto) {
      deps.agregarMensajeChat(c.proyecto_id, {
        id: `automatizacion:${c.id}`, rol: 'sistema', texto: [a.nombre, estado, extracto].filter(Boolean).join('\n\n'),
      });
    }
    await Promise.all(tareas);
  };
}
