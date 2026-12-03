import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';

const interfaz = readFileSync(new URL('./Tablero.svelte', import.meta.url), 'utf8');

describe('diagnóstico del tablero (sin modificar su implementación)', () => {
  test('las listas de proyectos y tareas conservan claves estables', () => {
    expect(interfaz).toContain('{#each vista.grupos as grupo (grupo.proyecto.id)}');
    expect(interfaz).toContain('{#each grupo.filas as fila (fila.tarea.id)}');
  });

  test('expone errores de carga y estado de actualización', () => {
    expect(interfaz).toContain('role="alert"');
    expect(interfaz).toContain('role="status"');
    expect(interfaz).toContain('proyectos.error || tareasUI.error');
  });

  test('el tablero se limita a presentar y filtrar datos; sincronización y arrastre quedan por validar', () => {
    expect(interfaz).toContain('armarTablero(proyectos.lista, tareasVisibles())');
    expect(interfaz).toContain('filtrarTablero(tablero, filtro, busqueda)');
    expect(interfaz).not.toMatch(/ondrag|ondrop|Trello/i);
  });
});
