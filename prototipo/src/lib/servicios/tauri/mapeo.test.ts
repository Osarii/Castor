import { describe, expect, test } from 'bun:test';
import sesion from './__fixtures__/sesion.json';
import busqueda from './__fixtures__/busqueda.json';
import listados from './__fixtures__/listados.json';
import { mapearCasos, mapearDispositivos, mapearPropuesta, mapearProyecto, mapearProyectos, mapearReuniones, mapearTurnos } from './mapeo';

const detalle = { sesion, estado: 'pendiente', recibida: sesion.creada, proyecto_id: null };

describe('respuestas del contrato', () => {
  test('conserva sin_pista como «sin» (no se atribuye al empresario) y marca ambas citas contradictorias', () => {
    const turnos = mapearTurnos(detalle);
    expect(turnos[0].quien).toBe('sin');
    expect(turnos[0].t).toBe('');
    expect(turnos.filter((t) => t.choque)).toHaveLength(2);
  });

  test('construye la propuesta de la sesión', () => {
    const propuesta = mapearPropuesta(detalle);
    expect(propuesta?.proyecto.nombre).toBe('Panadería La Espiga');
    expect(propuesta?.proyecto.dispositivo).toBe('pc');
    expect(propuesta?.proyecto.dispositivo_id).toBe('pc');
    expect(propuesta?.proyecto.sesion_id).toBe(sesion.id);
  });

  test('usa similitud y respeta hay_caso', () => {
    expect(mapearCasos(busqueda)[0].sim).toBe(0.78);
    expect(mapearCasos({ ...busqueda, hay_caso: false })).toEqual([]);
  });

  test('adapta dispositivos, proyectos y sesiones', () => {
    expect(mapearDispositivos(listados as Parameters<typeof mapearDispositivos>[0]).at(0)?.enLinea).toBe(true);
    expect(mapearProyectos({ proyectos: listados.proyectos as Parameters<typeof mapearProyectos>[0]['proyectos'] }).at(0)?.estadoTexto).toBe('Requisitos listos');
    const r = mapearReuniones({ sesiones: [{ id: sesion.id, creada: sesion.creada, cliente: sesion.cliente, estado: 'pendiente', hallazgos: 7, contradicciones: 1 }] }).at(0);
    expect(r?.id).toBe(sesion.id);
    expect(r?.cliente).toBe('Panadería La Espiga');

    const nuevo = mapearProyecto({
      id: 'proy-creado',
      nombre: 'Proyecto Nuevo',
      estado_texto: 'Proyecto creado',
      repo: '/home/user/repo',
      base_commit: 'abc1234',
    });
    expect(nuevo.id).toBe('proy-creado');
    expect(nuevo.nombre).toBe('Proyecto Nuevo');
    expect(nuevo.estadoTexto).toBe('Proyecto creado');
    expect(nuevo.iniciales).toBe('PN');
    expect(nuevo.repo).toBe('/home/user/repo');
    expect(nuevo.base_commit).toBe('abc1234');
  });
});
