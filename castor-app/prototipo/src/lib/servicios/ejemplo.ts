import { casos } from '$lib/datos/casos';
import { dispositivos } from '$lib/datos/dispositivos';
import { propuestaFarmacia } from '$lib/datos/propuesta';
import { proyectosIniciales } from '$lib/datos/proyectos';
import { reuniones } from '$lib/datos/reuniones';
import { perfilFdeInicial, trabajosIniciales } from '$lib/datos/trabajos';
import { transcripcion } from '$lib/datos/transcripciones';
import type { Servicios } from './tipos';
import { UMBRAL_CASO } from './tipos';

const normalizar = (s: string) => s.toLowerCase().normalize('NFD').replace(/[̀-ͯ]/g, '');
const VACIAS = new Set(['para', 'como', 'esta', 'esto', 'tiene', 'cliente', 'desde', 'entre', 'sobre']);
const copia = <T>(v: T): T => structuredClone(v);

let trabajosEnMemoria = copia(trabajosIniciales);

/** Restablece los trabajos de ejemplo en memoria (útil para pruebas). */
export function reiniciarTrabajosEjemplo() {
  trabajosEnMemoria = copia(trabajosIniciales);
}

/** Implementación en memoria para el prototipo. */
export const serviciosEjemplo: Servicios = {
  async listarDispositivos() { return copia(dispositivos); },
  async listarProyectos() { return copia(proyectosIniciales); },
  async propuestaPendiente() { return copia(propuestaFarmacia); },
  async listarReuniones() { return copia(reuniones); },
  async obtenerTranscripcion() { return copia(transcripcion); },
  async recientesCastor() { return copia(casos); },
  async aceptarSesion(id: string) {
    const p = propuestaFarmacia.proyecto;
    if (p && (p.id === id || id === 'farmacia' || p.sesion_id === id)) {
      if (!proyectosIniciales.some((x) => x.id === p.id)) {
        proyectosIniciales.unshift(structuredClone(p));
      }
    }
    return { id, estado: 'aceptada' };
  },
  async buscarCasos(consulta) {
    // Simula la búsqueda semántica: coincidencia por palabras + umbral
    const palabras = normalizar(consulta).split(/\s+/).filter((w) => w.length > 3 && !VACIAS.has(w));
    if (!palabras.length) return [];
    return copia(casos.filter((c) => c.sim >= UMBRAL_CASO && palabras.some((w) => normalizar(c.k).includes(w))));
  },
  async listarTrabajos() {
    return copia(trabajosEnMemoria);
  },
  async obtenerPerfilFde() {
    return copia(perfilFdeInicial);
  },
  async aceptarTrabajo(id: string) {
    const trabajo = trabajosEnMemoria.find((t) => t.id === id);
    if (!trabajo) throw new Error(`Trabajo no encontrado: ${id}`);
    trabajo.estado = 'en_curso';
    return copia(trabajo);
  },
};
