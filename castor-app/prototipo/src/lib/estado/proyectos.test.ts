import { beforeEach, describe, expect, test } from 'bun:test';
import { servicios } from '$lib/servicios';
import { propuestaFarmacia } from '$lib/datos/propuesta';

// Configura el entorno de runes para bun test si no está compilado
if (typeof (globalThis as any).$state === 'undefined') {
  const s = ((val: any) => val) as any;
  s.snapshot = (val: any) => val;
  (globalThis as any).$state = s;
}

const { cargarProyectos, crearDesdePropuesta, propuesta, proyectos } = await import('./proyectos.svelte');

describe('aceptar sesión y crear proyecto', () => {
  beforeEach(() => {
    proyectos.lista = [];
    proyectos.cargado = false;
    propuesta.datos = structuredClone(propuestaFarmacia);
    propuesta.fase = 'lista';
    propuesta.pasosHechos = [];
    propuesta.error = null;
  });

  test('servicios.aceptarSesion registra el proyecto en ejemplo', async () => {
    const res = await servicios.aceptarSesion('farmacia');
    expect(res).toEqual({ id: 'farmacia', estado: 'aceptada' });
    const listado = await servicios.listarProyectos();
    expect(listado.some((p) => p.id === 'farmacia')).toBe(true);
  });

  test('crearDesdePropuesta llama a aceptarSesion y recarga proyectos del servidor', async () => {
    expect(propuesta.fase).toBe('lista');
    await crearDesdePropuesta();
    expect(propuesta.fase).toBe('creada');
    expect(propuesta.error).toBeNull();
    expect(proyectos.lista.some((p) => p.id === 'farmacia')).toBe(true);
    expect(propuesta.datos?.proyecto.id).toBe('farmacia');
  });

  test('si aceptarSesion falla, muestra el error y no marca creada', async () => {
    const origAceptar = servicios.aceptarSesion;
    servicios.aceptarSesion = async () => {
      throw new Error('Sesión descartada o conflicto');
    };

    try {
      await crearDesdePropuesta();
      expect(propuesta.fase).toBe('lista');
      expect(propuesta.error).toContain('Sesión descartada o conflicto');
      expect(propuesta.fase).not.toBe('creada');
    } finally {
      servicios.aceptarSesion = origAceptar;
    }
  });
});
