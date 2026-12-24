import { expect, test } from 'bun:test';
import { estadoLateral } from './lateralModelo';

test('cada proyecto dice su estado con palabras y cuenta sus fases', () => {
  expect(estadoLateral('Requiere atención', ['lista', 'atencion'])).toEqual({ tono: 'necesita', texto: 'Te necesita', cuenta: '2/2' });
  expect(estadoLateral('Trabajando', ['lista', 'curso', 'pendiente'])).toEqual({ tono: 'trabaja', texto: 'Trabajando', cuenta: '2/3' });
  expect(estadoLateral('En pausa', ['lista', 'pendiente'])).toMatchObject({ texto: 'En pausa', cuenta: '1/2' });
  expect(estadoLateral('En curso', ['lista', 'lista'])).toMatchObject({ tono: 'quieto', texto: 'Terminado' });
});

test('una fase detenida no dice que alguien trabaja', () => {
  expect(estadoLateral('Trabajando', ['lista', 'atencion', 'pendiente'])).toEqual({ tono: 'necesita', texto: 'Se detuvo', cuenta: '2/3' });
});

test('un proyecto sin fases no inventa una cuenta', () => {
  expect(estadoLateral(undefined, [])).toEqual({ tono: 'quieto', texto: 'Sin dato', cuenta: '' });
  expect(estadoLateral('Analizando', [])).toEqual({ tono: 'trabaja', texto: 'Analizando', cuenta: '' });
});
