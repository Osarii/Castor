import { invoke } from '@tauri-apps/api/core';

export function extraerMensajeError(err) {
  if (!err) return 'Error desconocido al comunicarse con el motor.';
  if (typeof err === 'string') return err;
  if (typeof err === 'object') {
    if (typeof err.mensaje === 'string') return err.mensaje;
    if (typeof err.message === 'string') return err.message;
    try {
      return JSON.stringify(err);
    } catch {
      return 'Error de invocación de comando Tauri.';
    }
  }
  return String(err);
}

async function llamarComando(comando, args = {}) {
  try {
    return await invoke(comando, args);
  } catch (err) {
    throw new Error(extraerMensajeError(err));
  }
}

export function estadoServicios() {
  return llamarComando('estado_servicios');
}

export function listarProyectos() {
  return llamarComando('listar_proyectos');
}

export function listarMisiones(proyecto = null) {
  const args = proyecto ? { proyecto } : {};
  return llamarComando('listar_misiones', args);
}

export function detalleMision(id) {
  return llamarComando('detalle_mision', { id });
}

export function validarManifiesto(manifiesto) {
  return llamarComando('validar_manifiesto', { manifiesto });
}

export function crearMision(manifiesto) {
  return llamarComando('crear_mision', { manifiesto });
}

export function cancelarMision(id) {
  return llamarComando('cancelar_mision', { id });
}

export function configurarPuenteCastor(activo) {
  return llamarComando('configurar_puente_castor', { activo: Boolean(activo) });
}
