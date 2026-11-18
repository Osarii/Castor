import { expect, test } from 'bun:test';
import pendientes from './capturas/pendientes.json';
import demo from './capturas/demo.json';
import ferreteria from './capturas/ferreteria.json';
import proyectos from './capturas/proyectos.json';
import dispositivos from './capturas/dispositivos.json';
import busqueda from './capturas/busqueda.json';
import { mapearCasos, mapearDispositivos, mapearPropuesta, mapearProyectos, mapearReuniones, mapearTurnos } from '../prototipo/src/lib/servicios/tauri/mapeo';

test('las capturas de sesiones producen reuniones, turnos y propuestas visibles', () => {
  const reuniones = mapearReuniones(pendientes);
  expect(reuniones).toHaveLength(2);
  expect(reuniones.every((r) => r.id && r.cliente && r.cuando && r.hora && r.detalle)).toBe(true);

  for (const detalle of [demo, ferreteria]) {
    const turnos = mapearTurnos(detalle);
    expect(turnos.length).toBeGreaterThan(0);
    expect(turnos.every((t) => ['fde', 'emp'].includes(t.quien) && typeof t.texto === 'string' && typeof t.t === 'string')).toBe(true);
    const propuesta = mapearPropuesta(detalle);
    expect(propuesta?.transcripcion).toBe(detalle.sesion.cliente.nombre);
    expect(propuesta?.datos).toHaveLength(3);
    expect(propuesta?.proyecto.etapas).toHaveLength(2);
    expect(propuesta?.proyecto.resumen.filas).toHaveLength(2);
  }
  expect(mapearTurnos(ferreteria).some((t) => t.choque)).toBe(true);
});

test('el proyecto aceptado y el dispositivo en línea llegan a las pantallas', () => {
  const vista = mapearProyectos(proyectos as Parameters<typeof mapearProyectos>[0]);
  expect(vista).toHaveLength(1);
  expect(vista[0].nombre).toBe('ferreteria');
  expect(vista[0].dispositivo_id).toBe(proyectos.proyectos[0].dispositivo_id);
  expect(vista[0].sesion_id).toBe(proyectos.proyectos[0].sesion_id);
  expect(vista[0].estadoTexto).toBeTruthy();
  expect(vista[0].etapas.length).toBeGreaterThan(0);
  expect(Number.isFinite(vista[0].x) && Number.isFinite(vista[0].y)).toBe(true);

  const equipos = mapearDispositivos(dispositivos as Parameters<typeof mapearDispositivos>[0]);
  expect(equipos).toHaveLength(1);
  expect(equipos[0].enLinea).toBe(true);
  expect(equipos[0].detalle).toContain('Último latido:');
});

test('la búsqueda sin Ollama no muestra un caso falso', () => {
  expect(busqueda.hay_caso).toBe(false);
  expect(mapearCasos(busqueda)).toEqual([]);
});
