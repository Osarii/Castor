import { describe, expect, test } from 'bun:test';
import type { Dispositivo, Proyecto } from '$lib/tipos';
import { agruparPorDispositivo } from './agrupar';

const proyectoBase: Omit<Proyecto, 'id' | 'nombre' | 'dispositivo' | 'dispositivo_id'> = {
  iniciales: 'PR',
  color: '#7CB342',
  estado: 'nuevo',
  estadoTexto: 'Requisitos listos',
  subtitulo: 'Requisitos listos',
  x: 0,
  y: 0,
  resumen: { texto: 'Resumen', pasos: 2, filas: [] },
  etapas: [],
  tareas: [],
};

describe('agrupación por dispositivo en la barra lateral', () => {
  const dispMac: Dispositivo = {
    id: 'mac-quimera',
    nombre: 'Esta Mac',
    sistema: 'mac',
    detalle: 'macOS · actual',
    enLinea: true,
  };

  test('asocia proyectos a dispositivos conocidos', () => {
    const p1: Proyecto = {
      ...proyectoBase,
      id: 'proy-1',
      nombre: 'Proyecto 1',
      dispositivo: 'mac-quimera',
      dispositivo_id: 'mac-quimera',
    };

    const filas = agruparPorDispositivo([dispMac], [p1]);
    expect(filas).toHaveLength(2);
    expect(filas[0]).toEqual({
      id: 'disp-mac-quimera',
      tipo: 'disp',
      d: dispMac,
      cuenta: 1,
      plegado: false,
    });
    expect(filas[1]).toEqual({
      id: 'proy-1',
      tipo: 'proy',
      p: p1,
    });
  });

  test('crea un grupo fuera de línea si dispositivo_id no está en /dispositivos', () => {
    const pBot: Proyecto = {
      ...proyectoBase,
      id: 'proy-ferreteria',
      nombre: 'Ferretería El Roble',
      dispositivo: 'PC Windows',
      dispositivo_id: '8b620c02-b93c-471a-b2f4-c43acbd2584d',
    };

    // dispMac está en /dispositivos, pero el bot ('8b620c02-...') no
    const filas = agruparPorDispositivo([dispMac], [pBot]);

    // Debe mostrar dispMac (vacío) y un nuevo grupo para 'PC Windows'
    const cabeceras = filas.filter((f) => f.tipo === 'disp');
    expect(cabeceras).toHaveLength(2);

    const cabeceraMac = cabeceras.find((c) => c.d.id === 'mac-quimera');
    expect(cabeceraMac?.cuenta).toBe(0);

    const cabeceraBot = cabeceras.find((c) => c.d.id === '8b620c02-b93c-471a-b2f4-c43acbd2584d');
    expect(cabeceraBot).toBeDefined();
    expect(cabeceraBot?.d.nombre).toBe('PC Windows');
    expect(cabeceraBot?.d.enLinea).toBe(false);
    expect(cabeceraBot?.d.detalle).toBe('Fuera de línea');
    expect(cabeceraBot?.cuenta).toBe(1);

    // El proyecto aparece bajo el dispositivo del bot, no en Mac
    const proyFila = filas.find((f) => f.tipo === 'proy' && f.p.id === 'proy-ferreteria');
    expect(proyFila).toBeDefined();
  });

  test('agrupa múltiples proyectos bajo el mismo dispositivo no listado', () => {
    const botId = '8b620c02-b93c-471a-b2f4-c43acbd2584d';
    const p1: Proyecto = { ...proyectoBase, id: 'proy-1', nombre: 'P1', dispositivo: 'PC Windows', dispositivo_id: botId };
    const p2: Proyecto = { ...proyectoBase, id: 'proy-2', nombre: 'P2', dispositivo: 'PC Windows', dispositivo_id: botId };

    const filas = agruparPorDispositivo([dispMac], [p1, p2]);
    const cabeceraBot = filas.find((f) => f.tipo === 'disp' && f.d.id === botId);
    expect(cabeceraBot?.tipo).toBe('disp');
    if (cabeceraBot?.tipo === 'disp') {
      expect(cabeceraBot.cuenta).toBe(2);
    }

    const proyectosVisibles = filas.filter((f) => f.tipo === 'proy');
    expect(proyectosVisibles).toHaveLength(2);
  });

  test('oculta los proyectos cuando el dispositivo está plegado', () => {
    const p1: Proyecto = { ...proyectoBase, id: 'proy-1', nombre: 'P1', dispositivo: 'mac-quimera', dispositivo_id: 'mac-quimera' };
    const filas = agruparPorDispositivo([dispMac], [p1], ['mac-quimera']);

    expect(filas).toHaveLength(1);
    expect(filas[0].tipo).toBe('disp');
    if (filas[0].tipo === 'disp') {
      expect(filas[0].plegado).toBe(true);
      expect(filas[0].cuenta).toBe(1);
    }
  });
});
