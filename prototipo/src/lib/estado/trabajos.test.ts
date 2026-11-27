import { afterEach, beforeEach, describe, expect, test } from 'bun:test';
import { configurarServicios, restablecerServicios, type Servicios } from '$lib/servicios';
import type { PerfilFde, Trabajo } from '$lib/tipos';

if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const {
  abrirTrabajo,
  aceptarTrabajoActual,
  alternarSector,
  buscarTrabajos,
  cargarTrabajos,
  irVistaTrabajos,
  trabajos,
  trabajosFiltrados,
  trabajoSeleccionado,
} = await import('./trabajos.svelte');

function trabajosPrueba(): Trabajo[] {
  return [
    {
      id: 't-comercio',
      titulo: 'Inventario en ferretería',
      sector: 'Comercio',
      publicado: 'Hoy',
      encaje: 90,
      resumenCorto: 'Resumen',
      resumenCompleto: 'Resumen',
      requisitos: 10,
      requisitosCumplidos: 2,
      porAclarar: 0,
      contradicciones: [],
      fueraDeAlcance: [],
      presupuestoMin: 500,
      presupuestoMax: 800,
      estado: 'abierto',
      empresario: { nombre: 'Cliente A', calificacion: 0, trabajos: 1 },
      hitos: [],
      mensajes: [],
    },
    {
      id: 't-salud',
      titulo: 'Agenda para clínica',
      sector: 'Salud',
      publicado: 'Hoy',
      encaje: 75,
      resumenCorto: 'Resumen',
      resumenCompleto: 'Resumen',
      requisitos: 5,
      requisitosCumplidos: 0,
      porAclarar: 0,
      contradicciones: [],
      fueraDeAlcance: [],
      presupuestoMin: 400,
      presupuestoMax: 600,
      estado: 'abierto',
      empresario: { nombre: 'Cliente B', calificacion: 0, trabajos: 1 },
      hitos: [],
      mensajes: [],
    },
  ];
}

const perfilPrueba: PerfilFde = {
  id: 'fde-1',
  nombre: 'Consultor Prueba',
  iniciales: 'CP',
  verificado: true,
  especialidad: 'Consultor FDE',
  pais: '',
  idiomas: ['Español'],
  puntuacion: 0,
  nivel: 'Sin calificaciones todavía',
  senales: [],
  recientes: [],
};

function crearDobleTrabajos(fallarAceptar = false): Servicios {
  const lista = trabajosPrueba();
  return {
    async listarDispositivos() { return []; },
    async listarProyectos() { return []; },
    async crearProyecto() { throw new Error('no usado'); },
    async eliminarProyecto() { throw new Error('no usado'); },
    async propuestaPendiente() { return null; },
    async listarReuniones() { return []; },
    async obtenerTranscripcion() { return []; },
    async buscarCasos() { return []; },
    async recientesQuimera() { return []; },
    async aceptarSesion() { return {}; },
    async listarTrabajos() { return structuredClone(lista); },
    async obtenerPerfilFde() { return structuredClone(perfilPrueba); },
    async aceptarTrabajo(id) {
      if (fallarAceptar) throw new Error('Error al aceptar');
      const t = lista.find((x) => x.id === id);
      if (!t) throw new Error(`Trabajo no encontrado: ${id}`);
      t.estado = 'en_curso';
      t.etapaActual = 'En revisión';
      return structuredClone(t);
    },
    async crearTrabajo() { throw new Error('no usado'); },
    async enviarInstruccionTrabajo() { throw new Error('no usado'); },
    async listarAvisos() { return []; },
    async resolverAviso() { throw new Error('no usado'); },
    async generarCodigoVinculacion() { throw new Error('no usado'); },
    async vincularDispositivo() { throw new Error('no usado'); },
    async desvincularDispositivo() {},
  };
}

describe('estado de Quimera Trabajos (con doble en memoria)', () => {
  beforeEach(() => {
    configurarServicios(crearDobleTrabajos());
    trabajos.lista = [];
    trabajos.perfil = null;
    trabajos.cargado = false;
    trabajos.sectorActivo = null;
    trabajos.busqueda = '';
    trabajos.seleccionadoId = null;
    trabajos.vista = 'tablero';
    trabajos.error = null;
  });

  afterEach(() => {
    restablecerServicios();
  });

  test('cargarTrabajos carga la lista, el perfil sin calificaciones y selecciona el primero', async () => {
    await cargarTrabajos();
    expect(trabajos.cargado).toBe(true);
    expect(trabajos.lista.length).toBe(2);
    expect(trabajos.perfil?.puntuacion).toBe(0);
    expect(trabajoSeleccionado()?.id).toBe('t-comercio');
  });

  test('alternarSector y buscarTrabajos filtran correctamente', async () => {
    await cargarTrabajos();
    alternarSector('Salud');
    expect(trabajosFiltrados().map((t) => t.id)).toEqual(['t-salud']);
    alternarSector('Salud');

    buscarTrabajos('ferretería');
    expect(trabajosFiltrados().map((t) => t.id)).toEqual(['t-comercio']);
  });

  test('abrirTrabajo navega a detalle y aceptarTrabajoActual pasa el trabajo a en_curso (revisión)', async () => {
    await cargarTrabajos();
    abrirTrabajo('t-salud');
    expect(trabajos.vista).toBe('detalle');
    expect(trabajoSeleccionado()?.id).toBe('t-salud');

    const res = await aceptarTrabajoActual('t-salud');
    expect(res?.estado).toBe('en_curso');
    expect(res?.etapaActual).toBe('En revisión');

    irVistaTrabajos('perfil');
    expect(trabajos.vista).toBe('perfil');
  });

  test('si aceptarTrabajo falla, registra el error sin cambiar el estado', async () => {
    configurarServicios(crearDobleTrabajos(true));
    await cargarTrabajos();
    const res = await aceptarTrabajoActual('t-comercio');
    expect(res).toBeNull();
    expect(trabajos.error).toContain('Error al aceptar');
    expect(trabajos.lista[0].estado).toBe('abierto');
  });
});
