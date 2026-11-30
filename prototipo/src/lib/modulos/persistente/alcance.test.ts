import { expect, test } from 'bun:test';
import { alcanceTarea, leerAlcance, puedeAmpliarAlcance, resumirAlcance } from './alcance';
import type { TareaObjetivo } from '$lib/servicios/objetivos';

const limitada = { estado: 'pendiente', archivos_aceptacion: [], variantes: [{ agente: 'codex', manifiesto: { authorized_files: ['src/**', 'tests/**', 'docs/**'] } }] } as unknown as TareaObjetivo;

test('el resumen dice todo el proyecto y conserva las restricciones explícitas', () => {
  expect(resumirAlcance(['**'])).toBe('Todo el proyecto');
  expect(resumirAlcance(['index.html', 'package.json'])).toBe('index.html, package.json');
  expect(resumirAlcance(undefined)).toBe('Sin alcance informado');
  expect(alcanceTarea(limitada)).toBe('src/**, tests/**, docs/**');
});

test('ofrece ampliar tareas limitadas sin entrega y conserva evidencia y aceptación', () => {
  expect(puedeAmpliarAlcance(limitada)).toBe(true);
  for (const cambio of [{ estado: 'en_curso' }, { estado: 'verificada' }, { commit_fase: 'sha' }, { checkpoint: { run_id: 'r' } }, { archivos_aceptacion: ['tests/aceptacion.rs'] }, { variantes: [{ agente: 'codex', manifiesto: { authorized_files: ['**'] } }] }]) {
    expect(puedeAmpliarAlcance({ ...limitada, ...cambio } as TareaObjetivo)).toBe(false);
  }
});

test('sin rellenar Avanzado el alcance es todo el proyecto; las restricciones son explícitas', () => {
  expect(leerAlcance('')).toEqual(['**']);
  expect(leerAlcance(' \n ')).toEqual(['**']);
  expect(leerAlcance('src/**\n tests/**\n')).toEqual(['src/**', 'tests/**']);
});
