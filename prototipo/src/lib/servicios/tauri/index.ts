import { invoke } from '@tauri-apps/api/core';
import type { Servicios } from '../tipos';
import { mapearCasos, mapearDispositivos, mapearPropuesta, mapearProyectos, mapearReuniones, mapearTurnos } from './mapeo';

export const serviciosTauri: Servicios = {
  async listarDispositivos() { return mapearDispositivos(await invoke('listar_dispositivos')); },
  async listarProyectos() { return mapearProyectos(await invoke('listar_proyectos')); },
  async propuestaPendiente() { return mapearPropuesta(await invoke('propuesta_pendiente')); },
  async listarReuniones() { return mapearReuniones(await invoke('listar_reuniones')); },
  async obtenerTranscripcion(id) { return mapearTurnos(await invoke('obtener_transcripcion', { id })); },
  async buscarCasos(consulta) { return mapearCasos(await invoke('buscar_casos', { consulta })); },
  async recientesCastor() { return mapearCasos(await invoke('recientes_castor')); },
  async aceptarSesion(id) { return invoke('aceptar_sesion', { id }); },
};
