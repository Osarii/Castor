import type { Invocador } from './catalogoServicio';
import {
  validarDetalleInstalado,
  validarElementoInstalado,
  validarPropuestaInstalacion,
  validarProyectoIdCliente,
  validarRespuestaInstalados,
  type DetalleInstalado,
  type ElementoInstalado,
  type FiltroTipoInstalado,
  type PropuestaInstalacion,
  type RespuestaInstalados,
  type SolicitudAprobacion,
} from './instalacionModelo';
import { validarEstadoUsoAgentes, type EstadoUsoAgentes } from './usoAgentesModelo';

async function invocarTauri(accion: string, datos: Record<string, unknown>): Promise<unknown> {
  if (typeof window === 'undefined' || !('__TAURI_INTERNALS__' in window)) {
    throw new Error('La instalación por proyecto requiere el motor local de Quimera (Tauri).');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke('biblioteca', { accion, datos });
}

export function crearServicioInstalacion({ invocar = invocarTauri }: { invocar?: Invocador } = {}) {
  async function prepararInstalacion(
    proyectoId: string,
    id: string,
    opciones: { proyectoNombre?: string; forzarCatalogo?: boolean } = {},
  ): Promise<PropuestaInstalacion> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un elemento válido.');
    const datos: Record<string, unknown> = {
      proyectoId: proy,
      id: idLimpio,
      forzarCatalogo: opciones.forzarCatalogo === true,
    };
    if (opciones.proyectoNombre?.trim()) {
      datos.proyectoNombre = opciones.proyectoNombre.trim();
    }
    const respuesta = await invocar('preparar_instalacion', datos);
    return validarPropuestaInstalacion(respuesta);
  }

  async function aprobarInstalacion(solicitud: SolicitudAprobacion): Promise<ElementoInstalado> {
    const proy = validarProyectoIdCliente(solicitud.proyectoId);
    if (!solicitud.aprobado) {
      throw new Error('Se requiere aprobación explícita antes de instalar.');
    }
    const respuesta = await invocar('aprobar_instalacion', {
      proyectoId: proy,
      propuestaId: solicitud.propuestaId,
      commitSha: solicitud.commitSha,
      sha256Total: solicitud.sha256Total,
      archivosRevisados: solicitud.archivosRevisados,
      aceptoPrecaucion: solicitud.aceptoPrecaucion,
      aprobado: true,
    });
    return validarElementoInstalado(respuesta);
  }

  async function descartarPropuesta(propuestaId: string): Promise<boolean> {
    const limpia = propuestaId.trim();
    if (!limpia) return false;
    const respuesta = await invocar('descartar_propuesta', { propuestaId: limpia });
    return Boolean(
      respuesta &&
        typeof respuesta === 'object' &&
        (respuesta as Record<string, unknown>).descartada === true,
    );
  }

  async function listarInstalados(
    proyectoId: string,
    filtro: { tipo?: FiltroTipoInstalado; texto?: string } = {},
  ): Promise<RespuestaInstalados> {
    const proy = validarProyectoIdCliente(proyectoId);
    const datos: Record<string, unknown> = { proyectoId: proy };
    if (filtro.tipo && filtro.tipo !== 'todos') datos.tipo = filtro.tipo;
    if (filtro.texto?.trim()) datos.texto = filtro.texto.trim();
    const respuesta = await invocar('listar_instalados', datos);
    return validarRespuestaInstalados(respuesta);
  }

  async function obtenerDetalleInstalado(
    proyectoId: string,
    id: string,
  ): Promise<DetalleInstalado> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un elemento instalado válido.');
    const respuesta = await invocar('detalle_instalado', {
      proyectoId: proy,
      id: idLimpio,
    });
    return validarDetalleInstalado(respuesta);
  }

  async function quitarInstalado(proyectoId: string, id: string): Promise<boolean> {
    const proy = validarProyectoIdCliente(proyectoId);
    const idLimpio = id.trim();
    if (!idLimpio) throw new Error('Selecciona un elemento válido para quitar.');
    const respuesta = await invocar('quitar_instalado', {
      proyectoId: proy,
      id: idLimpio,
    });
    return Boolean(
      respuesta &&
        typeof respuesta === 'object' &&
        (respuesta as Record<string, unknown>).quitado === true,
    );
  }

  async function obtenerEstadoUsoAgentes(proyectoId: string): Promise<EstadoUsoAgentes> {
    const proy = validarProyectoIdCliente(proyectoId);
    const respuesta = await invocar('estado_agentes', { proyectoId: proy });
    return validarEstadoUsoAgentes(respuesta);
  }

  return {
    prepararInstalacion,
    aprobarInstalacion,
    descartarPropuesta,
    listarInstalados,
    obtenerDetalleInstalado,
    quitarInstalado,
    obtenerEstadoUsoAgentes,
  };
}

let instancia: ReturnType<typeof crearServicioInstalacion> | undefined;
export function servicioInstalacion() {
  if (!instancia) instancia = crearServicioInstalacion();
  return instancia;
}
