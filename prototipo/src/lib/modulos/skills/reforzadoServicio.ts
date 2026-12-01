import type { Invocador } from './catalogoServicio';
import { validarProyectoIdCliente } from './instalacionModelo';
import {
  PALABRA_CONFIRMACION_ACTIVAR,
  validarDetalleReforzado,
  validarElementoReforzado,
  validarPropuestaReforzada,
  validarRespuestaReforzados,
  type DetalleReforzado,
  type ElementoReforzado,
  type FiltroTipoReforzado,
  type PropuestaReforzada,
  type RespuestaReforzados,
  type SolicitudActivacionReforzada,
  type SolicitudAprobacionReforzada,
} from './reforzadoModelo';

async function invocarTauri(accion: string, datos: Record<string, unknown>): Promise<unknown> {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
    throw new Error('La gestión de MCPs y plugins requiere el motor local de Quimera (Tauri).');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke('biblioteca', { accion, datos });
}

export function crearServicioReforzado({ invocar = invocarTauri }: { invocar?: Invocador } = {}) {
  async function prepararReforzado(
    proyectoId: string,
    id: string,
    opciones: { proyectoNombre?: string; forzarCatalogo?: boolean } = {},
  ): Promise<PropuestaReforzada> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un MCP o plugin válido.');
    const datos: Record<string, unknown> = {
      proyectoId: proy,
      id: idLimpio,
      forzarCatalogo: opciones.forzarCatalogo === true,
    };
    if (opciones.proyectoNombre?.trim()) {
      datos.proyectoNombre = opciones.proyectoNombre.trim();
    }
    const respuesta = await invocar('preparar_reforzado', datos);
    return validarPropuestaReforzada(respuesta);
  }

  async function aprobarReforzado(
    solicitud: SolicitudAprobacionReforzada,
  ): Promise<ElementoReforzado> {
    const proy = validarProyectoIdCliente(solicitud.proyectoId);
    if (!solicitud.aprobado || !solicitud.aceptoRiesgosEjecucionRed) {
      throw new Error('Se requiere confirmar qué ejecuta y a qué se conecta antes de instalar.');
    }
    const respuesta = await invocar('aprobar_reforzado', {
      proyectoId: proy,
      propuestaId: solicitud.propuestaId,
      commitSha: solicitud.commitSha,
      sha256Total: solicitud.sha256Total,
      archivosRevisados: solicitud.archivosRevisados,
      aceptoPrecaucion: solicitud.aceptoPrecaucion,
      aceptoRiesgosEjecucionRed: true,
      aprobado: true,
    });
    return validarElementoReforzado(respuesta);
  }

  async function descartarPropuestaReforzada(propuestaId: string): Promise<boolean> {
    const limpia = propuestaId.trim();
    if (!limpia) return false;
    const respuesta = await invocar('descartar_propuesta_reforzada', { propuestaId: limpia });
    return Boolean(
      respuesta &&
        typeof respuesta === 'object' &&
        (respuesta as Record<string, unknown>).descartada === true,
    );
  }

  async function activarReforzado(
    solicitud: SolicitudActivacionReforzada,
  ): Promise<ElementoReforzado> {
    const proy = validarProyectoIdCliente(solicitud.proyectoId);
    if (
      !solicitud.primeraConfirmacion ||
      !solicitud.segundaConfirmacion ||
      solicitud.confirmacionTexto.trim().toUpperCase() !== PALABRA_CONFIRMACION_ACTIVAR
    ) {
      throw new Error('Debes completar la primera y la segunda confirmación antes de activar.');
    }
    const respuesta = await invocar('activar_reforzado', {
      proyectoId: proy,
      id: solicitud.id.trim(),
      commitSha: solicitud.commitSha,
      sha256Total: solicitud.sha256Total,
      primeraConfirmacion: true,
      segundaConfirmacion: true,
      confirmacionTexto: solicitud.confirmacionTexto.trim(),
    });
    return validarElementoReforzado(respuesta);
  }

  async function desactivarReforzado(
    proyectoId: string,
    id: string,
  ): Promise<ElementoReforzado> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un MCP o plugin válido.');
    const respuesta = await invocar('desactivar_reforzado', {
      proyectoId: proy,
      id: idLimpio,
    });
    return validarElementoReforzado(respuesta);
  }

  async function listarReforzados(
    proyectoId: string,
    filtro: { tipo?: FiltroTipoReforzado; texto?: string } = {},
  ): Promise<RespuestaReforzados> {
    const proy = validarProyectoIdCliente(proyectoId);
    const datos: Record<string, unknown> = { proyectoId: proy };
    if (filtro.tipo && filtro.tipo !== 'todos') datos.tipo = filtro.tipo;
    if (filtro.texto?.trim()) datos.texto = filtro.texto.trim();
    const respuesta = await invocar('listar_reforzados', datos);
    return validarRespuestaReforzados(respuesta);
  }

  async function obtenerDetalleReforzado(
    proyectoId: string,
    id: string,
  ): Promise<DetalleReforzado> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un MCP o plugin válido.');
    const respuesta = await invocar('detalle_reforzado', {
      proyectoId: proy,
      id: idLimpio,
    });
    return validarDetalleReforzado(respuesta);
  }

  async function quitarReforzado(proyectoId: string, id: string): Promise<boolean> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un MCP o plugin válido.');
    const respuesta = await invocar('quitar_reforzado', {
      proyectoId: proy,
      id: idLimpio,
    });
    return Boolean(
      respuesta &&
        typeof respuesta === 'object' &&
        (respuesta as Record<string, unknown>).quitado === true,
    );
  }

  return {
    prepararReforzado,
    aprobarReforzado,
    descartarPropuestaReforzada,
    activarReforzado,
    desactivarReforzado,
    listarReforzados,
    obtenerDetalleReforzado,
    quitarReforzado,
  };
}

let instancia: ReturnType<typeof crearServicioReforzado> | undefined;
export function servicioReforzado() {
  if (!instancia) instancia = crearServicioReforzado();
  return instancia;
}
