export function esTauri() {
  return typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);
}

export function extraerMensajeError(err) {
  if (!err) return 'Error desconocido al comunicarse con el motor.';
  if (typeof err === 'string') return err;
  if (typeof err === 'object') {
    if (typeof err.mensaje === 'string') return err.mensaje;
    if (typeof err.message === 'string') return err.message;
    try {
      return JSON.stringify(err);
    } catch {
      return 'Error de comunicación con el motor.';
    }
  }
  return String(err);
}

export async function llamarComando(comando, args = {}) {
  if (esTauri()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      return await invoke(comando, args);
    } catch (err) {
      throw new Error(extraerMensajeError(err));
    }
  }

  // Modo Web (HTTP fetch)
  try {
    const resp = await fetch(`/api/${comando}`, {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
      },
      credentials: 'same-origin',
      body: JSON.stringify(args),
    });

    const data = await resp.json().catch(() => null);

    if (resp.status === 401 && typeof window !== 'undefined' && !esTauri()) window.dispatchEvent(new Event('weir:unauthorized'));

    if (!resp.ok) {
      const msg = data ? (data.mensaje || data.error || data.codigo) : `HTTP ${resp.status}`;
      throw new Error(msg || 'Error al invocar la API del servidor.');
    }

    return data;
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

export function crearProyectoTickets() {
  return llamarComando('crear_proyecto_tickets');
}

export function cancelarMision(id) {
  return llamarComando('cancelar_mision', { id });
}

export function configurarPuenteCastor(activo) {
  return llamarComando('configurar_puente_castor', { activo: Boolean(activo) });
}

export function obtenerConfiguracion() {
  return llamarComando('obtener_configuracion');
}

export function guardarConfiguracionOllama(url) {
  return llamarComando('guardar_configuracion_ollama', { url: String(url) });
}

export function probarConexionOllama(url) {
  return llamarComando('probar_conexion_ollama', { url: String(url) });
}

export function guardarConfiguracionCastor(url) {
  return llamarComando('guardar_configuracion_castor', { url: String(url) });
}

export function probarConexionCastor(url, token) {
  return llamarComando('probar_conexion_castor', { url: String(url), token: token || null });
}

export function guardarTokenCastor(token) {
  return llamarComando('guardar_token_castor', { token: String(token) });
}

/**
 * Escucha eventos de misiones en tiempo real.
 * En Tauri usa listen('mision_evento', ...).
 * En navegador web usa Server-Sent Events (/api/eventos).
 */
export function escucharEventos(callback) {
  if (esTauri()) {
    let unlistenFn = null;
    let cancelado = false;
    import('@tauri-apps/api/event').then(({ listen }) => {
      if (cancelado) return;
      listen('mision_evento', (event) => {
        callback(event.payload || event);
      }).then(fn => {
        if (cancelado) fn();
        else unlistenFn = fn;
      });
    }).catch(() => {});
    return () => {
      cancelado = true;
      if (unlistenFn) unlistenFn();
    };
  }

  // Modo Web: Server-Sent Events
  if (typeof window !== 'undefined' && window.EventSource) {
    const es = new EventSource('/api/eventos');
    es.onmessage = (e) => {
      try {
        const evento = JSON.parse(e.data);
        callback(evento);
      } catch {}
    };
    return () => {
      es.close();
    };
  }

  return () => {};
}

export function objetivos(accion, datos = {}) {
  return llamarComando('objetivos', { accion, datos });
}
