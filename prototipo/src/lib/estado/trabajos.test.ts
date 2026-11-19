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
  aprobarHitoLocal,
  cargarTrabajos,
  enviarMensajeLocal,
  filtrarSector,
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
    expect(perfil.senales.length).toBe(5);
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

describe('estado de Castor Trabajos', () => {
  beforeEach(() => {
    reiniciarTrabajosEjemplo();
    trabajos.lista = [];
    trabajos.perfil = null;
    trabajos.cargado = false;
    trabajos.sectorActivo = 'Todos';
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

  test('filtrarSector filtra el tablero por sector y vuelve a Todos', async () => {
    await cargarTrabajos();
    filtrarSector('Salud');
    expect(trabajosFiltrados().map((t) => t.id)).toEqual(['clinica-citas']);

    filtrarSector('Servicios');
    expect(trabajosFiltrados()).toEqual([]);

    filtrarSector('Todos');
    expect(trabajosFiltrados().length).toBe(3);
  });

  test('abrirTrabajo selecciona el trabajo y cambia la vista a detalle', async () => {
    await cargarTrabajos();
    abrirTrabajo('clinica-citas');
    expect(trabajos.vista).toBe('detalle');
    expect(trabajoSeleccionado()?.id).toBe('clinica-citas');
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

  test('aprobarHitoLocal y enviarMensajeLocal actualizan el estado en memoria', async () => {
    await cargarTrabajos();
    aprobarHitoLocal('ferreteria-inventario', 'h1');
    const trabajo = trabajoSeleccionado();
    expect(trabajo?.hitos.find((h) => h.id === 'h1')?.estado).toBe('aprobado');

    const antes = trabajo?.mensajes.length ?? 0;
    enviarMensajeLocal('ferreteria-inventario', 'Listo, revisado.');
    expect(trabajo?.mensajes.length).toBe(antes + 1);
    expect(trabajo?.mensajes.at(-1)?.texto).toBe('Listo, revisado.');
  });
});
