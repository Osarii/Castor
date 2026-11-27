import { invoke } from '@tauri-apps/api/core';
import type { Servicios } from '../tipos';
import { mapearCasos, mapearDispositivos, mapearPropuesta, mapearProyecto, mapearProyectos, mapearReuniones, mapearTurnos } from './mapeo';

export const serviciosTauri: Servicios = {
  async listarDispositivos() { return mapearDispositivos(await invoke('listar_dispositivos')); },
  async listarProyectos() { return mapearProyectos(await invoke('listar_proyectos')); },
  async crearProyecto(datos) {
    const res = await invoke('crear_proyecto', {
      nombre: datos.nombre,
      repo: datos.repo ?? null,
      baseCommit: datos.base_commit ?? null,
    });
    return mapearProyecto(res);
  },
  async eliminarProyecto(id) { await invoke('eliminar_proyecto', { id }); },
  async propuestaPendiente() { return mapearPropuesta(await invoke('propuesta_pendiente')); },
  async listarReuniones() { return mapearReuniones(await invoke('listar_reuniones')); },
  async obtenerTranscripcion(id) { return mapearTurnos(await invoke('obtener_transcripcion', { id })); },
  async buscarCasos(consulta) { return mapearCasos(await invoke('buscar_casos', { consulta })); },
  async recientesQuimera() { return mapearCasos(await invoke('recientes_quimera')); },
  async aceptarSesion(id) { return invoke('aceptar_sesion', { id }); },
  // Pendiente: conectar con comandos Tauri cuando Quimera Trabajos tenga respaldo en servidor.
  async listarTrabajos() { throw new Error('Pendiente: listar_trabajos no implementado en Tauri'); },
  async obtenerPerfilFde() { throw new Error('Pendiente: obtener_perfil_fde no implementado en Tauri'); },
  async aceptarTrabajo() { throw new Error('Pendiente: aceptar_trabajo no implementado en Tauri'); },
  async crearTrabajo() { throw new Error('Pendiente: crear_trabajo no implementado en Tauri'); },
  async enviarInstruccionTrabajo() { throw new Error('Pendiente: enviar_instruccion_trabajo no implementado en Tauri'); },
  async listarAvisos() { throw new Error('Pendiente: listar_avisos no implementado en Tauri'); },
  async resolverAviso() { throw new Error('Pendiente: resolver_aviso no implementado en Tauri'); },
  async generarCodigoVinculacion() { throw new Error('Pendiente: generar_codigo_vinculacion no implementado en Tauri'); },
  async vincularDispositivo() { throw new Error('Pendiente: vincular_dispositivo no implementado en Tauri'); },
  async desvincularDispositivo() { throw new Error('Pendiente: desvincular_dispositivo no implementado en Tauri'); },
};
