import { enTauri } from '$lib/util/tauri';
import type { Invocador } from './catalogoServicio';
import {
  urlExternaSegura,
  validarDetalleEmpresa,
  validarRespuestaEmpresas,
  validarRespuestaRanking,
  validarRespuestaRankingsResumen,
  type DetalleEmpresa,
  type FiltroEmpresas,
  type FiltroRanking,
  type FiltroTipoRanking,
  type RespuestaEmpresas,
  type RespuestaRanking,
  type RespuestaRankingsResumen,
} from './rankingsModelo';

async function invocarTauri(accion: string, datos: Record<string, unknown>): Promise<unknown> {
  if (!enTauri()) {
    throw new Error('Los rankings y empresas requieren el motor local de Quimera (Tauri).');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke('biblioteca', { accion, datos });
}

export function crearServicioRankings({ invocar = invocarTauri }: { invocar?: Invocador } = {}) {
  async function consultarRanking(
    filtro: FiltroRanking = {},
    forzar = false,
  ): Promise<RespuestaRanking> {
    const datos: Record<string, unknown> = { forzar };
    if (filtro.mostrarBloqueadas) datos.mostrarBloqueadas = true;
    if (filtro.lista) datos.lista = filtro.lista;
    if (filtro.tipo && filtro.tipo !== 'todos') datos.tipo = filtro.tipo;
    if (typeof filtro.limite === 'number' && Number.isFinite(filtro.limite)) {
      datos.limite = Math.trunc(filtro.limite);
    }
    const respuesta = await invocar('ranking', datos);
    return validarRespuestaRanking(respuesta);
  }

  async function consultarResumenRankings(
    tipo: FiltroTipoRanking = 'todos',
    limite = 10,
    forzar = false,
    mostrarBloqueadas = false,
  ): Promise<RespuestaRankingsResumen> {
    const datos: Record<string, unknown> = { forzar };
    if (tipo !== 'todos') datos.tipo = tipo;
    if (Number.isFinite(limite)) datos.limite = Math.trunc(limite);
    if (mostrarBloqueadas) datos.mostrarBloqueadas = true;
    const respuesta = await invocar('rankings_resumen', datos);
    return validarRespuestaRankingsResumen(respuesta);
  }

  async function consultarEmpresas(
    filtro: FiltroEmpresas = {},
    forzar = false,
  ): Promise<RespuestaEmpresas> {
    const datos: Record<string, unknown> = { forzar };
    if (filtro.origen && filtro.origen !== 'todas') datos.origen = filtro.origen;
    if (filtro.texto?.trim()) datos.texto = filtro.texto.trim();
    if (filtro.orden) datos.orden = filtro.orden;
    if (typeof filtro.limite === 'number' && Number.isFinite(filtro.limite)) {
      datos.limite = Math.trunc(filtro.limite);
    }
    const respuesta = await invocar('empresas', datos);
    return validarRespuestaEmpresas(respuesta);
  }

  async function obtenerDetalleEmpresa(
    slug: string,
    opciones: { forzar?: boolean; cargarCatalogo?: boolean; mostrarBloqueadas?: boolean } = {},
  ): Promise<DetalleEmpresa> {
    const limpio = slug.trim().toLowerCase();
    if (!limpio || !/^[a-z0-9][a-z0-9_.-]{0,79}$/.test(limpio)) {
      throw new Error('Selecciona una empresa válida.');
    }
    const datos: Record<string, unknown> = {
      slug: limpio,
      forzar: opciones.forzar === true,
    };
    if (typeof opciones.cargarCatalogo === 'boolean') {
      datos.cargarCatalogo = opciones.cargarCatalogo;
    }
    if (opciones.mostrarBloqueadas) datos.mostrarBloqueadas = true;
    const respuesta = await invocar('empresa_detalle', datos);
    return validarDetalleEmpresa(respuesta);
  }

  async function abrirUrlEmpresa(url: string): Promise<void> {
    const segura = urlExternaSegura(url);
    if (!segura || !segura.startsWith('https://')) {
      throw new Error('Solo se abren enlaces externos con HTTPS.');
    }
    if (invocar === invocarTauri && !enTauri()) {
      if (typeof window !== 'undefined') window.open(segura, '_blank', 'noopener,noreferrer');
      return;
    }
    await invocar('abrir_url_empresa', { url: segura });
  }

  return {
    consultarRanking,
    consultarResumenRankings,
    consultarEmpresas,
    obtenerDetalleEmpresa,
    abrirUrlEmpresa,
  };
}

let instancia: ReturnType<typeof crearServicioRankings> | undefined;
export function servicioRankings() {
  if (!instancia) instancia = crearServicioRankings();
  return instancia;
}
