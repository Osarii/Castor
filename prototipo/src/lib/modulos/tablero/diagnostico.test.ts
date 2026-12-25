import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';

const interfaz = readFileSync(new URL('./Tablero.svelte', import.meta.url), 'utf8');
const lista = readFileSync(new URL('./ListaFases.svelte', import.meta.url), 'utf8');

describe('diagnóstico del tablero (sin modificar su implementación)', () => {
  test('las listas de proyectos y tareas conservan claves estables', () => {
    expect(lista).toContain('{#each vista.grupos as grupo (grupo.proyecto.id)}');
    expect(lista).not.toContain('each grupo.filas');
    expect(lista.match(/@render filaTarea/g)).toHaveLength(1);
    expect(lista).toContain('grupo.principal');
    const detalle = readFileSync(new URL('./DetalleFases.svelte', import.meta.url), 'utf8');
    expect(detalle).toContain('{#each orden as ronda (ronda.id)}');
    expect(detalle).toContain('JSON.stringify([ronda.id, f.id])');
    expect(detalle).toContain('alAbrirFase(ronda.id, f.id, e)');
  });

  test('expone errores de carga y estado de actualización', () => {
    expect(interfaz).toContain('role="alert"');
    expect(interfaz).toContain('role="status"');
    expect(interfaz).toContain('proyectos.error || tareasUI.error');
  });

  test('el tablero se limita a presentar y filtrar datos; sincronización y arrastre quedan por validar', () => {
    expect(interfaz).toContain('armarTablero(proyectos.lista, tareasVisibles(), resumidos)');
    expect(interfaz).toContain('filtrarTablero(tablero, filtro, busqueda)');
    expect(interfaz + lista).not.toMatch(/ondrag|ondrop|Trello/i);
  });
});
