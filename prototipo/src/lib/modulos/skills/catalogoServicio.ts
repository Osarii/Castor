import { enTauri } from '$lib/util/tauri';
import {
  validarDetalleElemento,
  validarRespuestaArchivo,
  validarRespuestaCatalogo,
  type DetalleElemento,
  type FiltroCatalogo,
  type RespuestaArchivo,
  type RespuestaCatalogo,
} from './catalogoModelo';
import type { Consulta } from './modelo';
import type { Resultado } from './servicio';

export type Invocador = (accion: string, datos: Record<string, unknown>) => Promise<unknown>;

async function invocarTauri(accion: string, datos: Record<string, unknown>): Promise<unknown> {
  if (!enTauri()) {
    throw new Error('El catálogo completo requiere el motor local de Quimera (Tauri).');
  }
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke('biblioteca', { accion, datos });
}

export function limpiarErrorBiblioteca(error: unknown, respaldo: string): string {
  const texto = error instanceof Error ? error.message : typeof error === 'string' ? error : '';
  if (!texto) return respaldo;
  if (texto.includes('BIBLIOTECA_')) console.error('Biblioteca:', texto);
  return texto.replace(/BIBLIOTECA_[A-Z0-9_]+\s*:?\s*/g, '').trim() || respaldo;
}

export function crearServicioCatalogo({ invocar = invocarTauri }: { invocar?: Invocador } = {}) {
  async function consultarCatalogo(filtro: FiltroCatalogo = {}, forzar = false): Promise<RespuestaCatalogo> {
    const datos: Record<string, unknown> = { forzar };
    if (filtro.tipo && filtro.tipo !== 'todos') datos.tipo = filtro.tipo;
    if (filtro.grupo && filtro.grupo !== 'todas') datos.grupo = filtro.grupo;
    if (filtro.mostrarBloqueadas) datos.mostrarBloqueadas = true;
    if (filtro.categoria && filtro.categoria !== 'todas') datos.categoria = filtro.categoria;
    if (filtro.seguridad && filtro.seguridad !== 'todos') datos.seguridad = filtro.seguridad;
    if (filtro.texto?.trim()) datos.texto = filtro.texto.trim();
    if (filtro.pagina) datos.pagina = filtro.pagina;
    if (filtro.limite) datos.limite = filtro.limite;
    const respuesta = await invocar('buscar', datos);
    return validarRespuestaCatalogo(respuesta);
  }

  async function obtenerDetalle(id: string): Promise<DetalleElemento> {
    if (!id.trim()) throw new Error('Selecciona un elemento válido.');
    const respuesta = await invocar('detalle', { id });
    return validarDetalleElemento(respuesta);
  }

  async function obtenerArchivo(id: string, rutaRepo?: string, forzar = false): Promise<RespuestaArchivo> {
    if (!id.trim()) throw new Error('Selecciona un elemento válido.');
    const datos: Record<string, unknown> = { id, forzar };
    if (rutaRepo) datos.rutaRepo = rutaRepo;
    const respuesta = await invocar('archivo', datos);
    return validarRespuestaArchivo(respuesta);
  }

  async function consultarGithub(consulta: Consulta, forzar = false): Promise<Resultado> {
    const datos: Record<string, unknown> = { vista: consulta.vista, forzar };
    if (consulta.categoria) datos.categoria = consulta.categoria;
    if (consulta.texto) datos.texto = consulta.texto;
    const respuesta = await invocar('github_buscar', datos);
    if (!respuesta || typeof respuesta !== 'object') {
      throw new Error('Respuesta de GitHub no válida.');
    }
    const r = respuesta as Record<string, unknown>;
    if (!Array.isArray(r.repos) || typeof r.fecha !== 'number' || typeof r.cache !== 'boolean') {
      throw new Error('Respuesta de GitHub incompleta.');
    }
    return {
      fecha: r.fecha,
      repos: r.repos as Resultado['repos'],
      parcial: r.parcial === true,
      cache: r.cache,
      aviso: typeof r.aviso === 'string' ? r.aviso : '',
    };
  }

  return { consultarCatalogo, obtenerDetalle, obtenerArchivo, consultarGithub };
}

let instancia: ReturnType<typeof crearServicioCatalogo> | undefined;
export function servicioCatalogo() {
  if (!instancia) instancia = crearServicioCatalogo();
  return instancia;
}
