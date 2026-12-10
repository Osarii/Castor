import { crearCliente } from './servicio';
import { crearStore } from './store';
import { crearEntrega } from './salidas';

export const motor = crearStore(crearCliente(), async (a, c) => {
  if (!a.salida.aviso && !a.salida.chat_proyecto) return;
  const [{ avisosActivos, enviarAvisosSistema }, { agregarMensajeChat, chats }] = await Promise.all([
    import('$lib/servicios/vigilanteAvisos'), import('$lib/estado'),
  ]);
  await crearEntrega({
    avisosActivos,
    enviarAvisosSistema,
    agregarMensajeChat(proyecto, mensaje) {
      if (!chats.porProyecto[proyecto]?.mensajes.some(m => m.id === mensaje.id)) agregarMensajeChat(proyecto, mensaje);
    },
  })(a, c);
});
