import { enTauri } from '$lib/util/tauri';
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
import type { OrigenCopia, RevisionCopia } from './seguridadBibliotecaModelo';
import { validarSkillsLocales, type CambioSkillLocal } from './skillsLocalesModelo';
import { validarEstadoUsoAgentes, type EstadoUsoAgentes } from './usoAgentesModelo';

async function invocarTauri(accion: string, datos: Record<string, unknown>): Promise<unknown> {
  if (!enTauri()) {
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

  async function consultarSkillsLocales(proyectoId: string | null, repo: string | null, cambios?: CambioSkillLocal[]) {
    const proy = proyectoId === null ? null : validarProyectoIdCliente(proyectoId);
    if (cambios && !proy) throw new Error('Selecciona un proyecto antes de activar skills.');
    const respuesta = await invocar(cambios ? 'seleccionar_skills_locales' : 'detectar_skills_locales',
      cambios ? { proyectoId: proy, repo, cambios } : { proyectoId: proy, repo });
    const datos = validarSkillsLocales(respuesta);
    if (datos.proyectoId !== proy) throw new Error('La selección pertenece a otro proyecto.');
    return datos;
  }

  async function guardarSkillLocal(proyectoId: string, contenido: string): Promise<{
    proyectoId: string;
    name: string;
    description: string;
    sha256Total: string;
    origen: string;
  }> {
    const proy = validarProyectoIdCliente(proyectoId);
    const respuesta = await invocar('guardar_skill_local', { proyectoId: proy, contenido });
    const v = respuesta as Record<string, unknown> | null;
    if (
      !v ||
      typeof v.proyectoId !== 'string' ||
      typeof v.name !== 'string' ||
      typeof v.description !== 'string' ||
      typeof v.sha256Total !== 'string' ||
      typeof v.origen !== 'string'
    ) {
      throw new Error('No se pudo validar el guardado de la skill local.');
    }
    return {
      proyectoId: v.proyectoId,
      name: v.name,
      description: v.description,
      sha256Total: v.sha256Total,
      origen: v.origen,
    };
  }

  async function desinstalarCopia(origen: OrigenCopia, id: string, proyectoId: string | null, repo: string | null) {
    const respuesta = await invocar('desinstalar_bloqueada', { origen, id, proyectoId, repo });
    if ((respuesta as { movido?: boolean } | null)?.movido !== true) {
      throw new Error('No se pudo mover la copia a la Papelera.');
    }
  }

  /** Skills instaladas que el proyecto marcó; `siempre` son las de todos los proyectos. */
  async function skillsMarcadas(proyectoId: string, cambios?: { id: string; marcada: boolean }[]) {
    const proy = validarProyectoIdCliente(proyectoId);
    const respuesta = await invocar(cambios ? 'marcar_skills' : 'skills_marcadas',
      cambios ? { proyectoId: proy, cambios } : { proyectoId: proy });
    const v = respuesta as { marcadas?: unknown; siempre?: unknown } | null;
    const textos = (lista: unknown): lista is string[] => Array.isArray(lista) && lista.every(x => typeof x === 'string');
    if (!v || !textos(v.marcadas) || !textos(v.siempre)) throw new Error('No se pudo leer qué skills usa el proyecto.');
    return { marcadas: v.marcadas, siempre: v.siempre };
  }

  const comparaciones = new WeakMap<RevisionCopia, Promise<boolean>>();

  function compararCopia(copia: RevisionCopia): Promise<boolean> {
    const anterior = comparaciones.get(copia);
    if (anterior) return anterior;
    const resultado = invocar('comparar_copia', { id: copia.catalogoId, hashes: copia.hashes })
      .then(respuesta => {
        const distinta = (respuesta as { distinta?: boolean } | null)?.distinta;
        if (typeof distinta !== 'boolean') throw new Error('No se pudo comparar la huella de la copia.');
        return distinta;
      })
      .catch(error => { comparaciones.delete(copia); throw error; });
    comparaciones.set(copia, resultado);
    return resultado;
  }

  return {
    consultarSkillsLocales,
    skillsMarcadas,
    guardarSkillLocal,
    desinstalarCopia,
    compararCopia,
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
