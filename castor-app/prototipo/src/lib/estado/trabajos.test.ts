import { beforeEach, describe, expect, test } from 'bun:test';
import { servicios } from '$lib/servicios';
import { reiniciarTrabajosEjemplo } from '$lib/servicios/ejemplo';

// Configura el entorno de runes para bun test si no está compilado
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

describe('servicios de ejemplo de Castor Trabajos', () => {
  beforeEach(() => {
    reiniciarTrabajosEjemplo();
  });

  test('listarTrabajos devuelve trabajos abiertos con hitos y presupuesto', async () => {
    const lista = await servicios.listarTrabajos();
    expect(lista.length).toBeGreaterThanOrEqual(3);
    expect(lista[0].id).toBe('ferreteria-inventario');
    expect(lista[0].estado).toBe('abierto');
    expect(lista[0].hitos.length).toBe(3);
  });

  test('obtenerPerfilFde devuelve la puntuación y señales del FDE', async () => {
    const perfil = await servicios.obtenerPerfilFde();
    expect(perfil.nombre).toBe('Ana Mora');
    expect(perfil.puntuacion).toBe(4.8);
    expect(perfil.senales.length).toBeGreaterThanOrEqual(3);
    expect(perfil.recientes.length).toBe(3);
  });

  test('aceptarTrabajo cambia el estado a en_curso y falla si el id no existe', async () => {
    const actualizado = await servicios.aceptarTrabajo('ferreteria-inventario');
    expect(actualizado.estado).toBe('en_curso');

    const lista = await servicios.listarTrabajos();
    expect(lista.find((t) => t.id === 'ferreteria-inventario')?.estado).toBe('en_curso');

    await expect(servicios.aceptarTrabajo('no-existe')).rejects.toThrow('Trabajo no encontrado');
  });
});

describe('estado de Castor Trabajos (flujo FDE de 3 pantallas)', () => {
  beforeEach(() => {
    reiniciarTrabajosEjemplo();
    trabajos.lista = [];
    trabajos.perfil = null;
    trabajos.cargado = false;
    trabajos.sectorActivo = null;
    trabajos.busqueda = '';
    trabajos.seleccionadoId = null;
    trabajos.vista = 'tablero';
    trabajos.error = null;
  });

  test('cargarTrabajos carga la lista, el perfil y selecciona el primer trabajo', async () => {
    await cargarTrabajos();
    expect(trabajos.cargado).toBe(true);
    expect(trabajos.lista.length).toBe(3);
    expect(trabajos.perfil?.nombre).toBe('Ana Mora');
    expect(trabajoSeleccionado()?.id).toBe('ferreteria-inventario');
  });

  test('alternarSector filtra por sector y al repetir quita el filtro', async () => {
    await cargarTrabajos();
    alternarSector('Salud');
    expect(trabajosFiltrados().map((t) => t.id)).toEqual(['clinica-citas']);

    alternarSector('Salud');
    expect(trabajos.sectorActivo).toBeNull();
    expect(trabajosFiltrados().length).toBe(3);
  });

  test('buscarTrabajos filtra por texto en título o sector', async () => {
    await cargarTrabajos();
    buscarTrabajos('ferretería');
    expect(trabajosFiltrados().map((t) => t.id)).toEqual(['ferreteria-inventario']);

    buscarTrabajos('inexistente');
    expect(trabajosFiltrados()).toEqual([]);

    buscarTrabajos('');
    expect(trabajosFiltrados().length).toBe(3);
  });

  test('abrirTrabajo selecciona el trabajo y navega a detalle; irVistaTrabajos recorre el flujo del FDE', async () => {
    await cargarTrabajos();
    expect(trabajos.vista).toBe('tablero');

    abrirTrabajo('clinica-citas');
    expect(trabajos.vista).toBe('detalle');
    expect(trabajoSeleccionado()?.id).toBe('clinica-citas');

    irVistaTrabajos('perfil');
    expect(trabajos.vista).toBe('perfil');

    irVistaTrabajos('tablero');
    expect(trabajos.vista).toBe('tablero');
  });

  test('aceptarTrabajoActual pasa el trabajo a en_curso en el estado local', async () => {
    await cargarTrabajos();
    const res = await aceptarTrabajoActual('ferreteria-inventario');
    expect(res?.estado).toBe('en_curso');
    expect(trabajos.lista.find((t) => t.id === 'ferreteria-inventario')?.estado).toBe('en_curso');
    expect(trabajos.error).toBeNull();
  });

  test('si aceptarTrabajo falla, registra el error sin cambiar el estado del trabajo', async () => {
    await cargarTrabajos();
    const orig = servicios.aceptarTrabajo;
    servicios.aceptarTrabajo = async () => {
      throw new Error('Error simulado');
    };
    try {
      const res = await aceptarTrabajoActual('ferreteria-inventario');
      expect(res).toBeNull();
      expect(trabajos.error).toContain('Error simulado');
      expect(trabajos.lista.find((t) => t.id === 'ferreteria-inventario')?.estado).toBe('abierto');
    } finally {
      servicios.aceptarTrabajo = orig;
    }
  });
});
