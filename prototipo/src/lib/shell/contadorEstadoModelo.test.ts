import { expect, test } from 'bun:test';
import { contar } from '$lib/ui/movimiento/cifra';
import { actividadConAnalisis, fraseActividad, textoAgentes, textoLlamadas, textoVerificadas } from './contadorEstadoModelo';

test('el contador incluye el análisis activo de repositorios importados', () => {
  const analisis = { nombre: 'Codex', proyecto: 'mycar' };
  const fase = { nombre: 'Claude Code', proyecto: 'mycar' };
  expect(actividadConAnalisis([], [analisis])).toEqual([analisis]);
  expect(actividadConAnalisis([fase], [analisis])).toEqual([fase, analisis]);
  expect(actividadConAnalisis([], [])).toEqual([]);
});

test('el estado muestra un solo cero y distingue el singular', () => {
  expect(textoAgentes(0)).toBe('0 agentes trabajando');
  expect(textoVerificadas(0)).toBe('0 verificadas hoy');
  expect(textoAgentes(1)).toBe('1 agente trabajando');
  expect(textoVerificadas(1)).toBe('1 verificada hoy');
  expect(textoLlamadas(1)).toBe('1 llamada registrada');
  expect(textoLlamadas(2)).toBe('2 llamadas registradas');
});

test('la cifra visible al montar un contador en cero tiene un único carácter', () => {
  const texto = { textContent: '' };
  contar(texto as HTMLElement, { valor: 0, entrada: false, cambios: true });
  expect(texto.textContent).toBe('0');
});

test('la barra dice quién trabaja y dónde', () => {
  const en = (nombre: string, proyecto: string, texto?: string) => ({ nombre, proyecto, fase: texto ? { texto } : undefined });
  expect(fraseActividad([])).toBe('Nadie está trabajando');
  expect(fraseActividad([[en('Codex', 'Glosa', 'Fase 3 de 6 · Pantallas')]])).toBe('Codex trabaja en Glosa · fase 3 de 6');
  expect(fraseActividad([[en('Codex', 'Glosa'), en('Codex', 'Política CR')]])).toBe('Codex trabaja en 2 proyectos');
  expect(fraseActividad([[en('Codex', 'Glosa')], [en('Claude', 'Glosa')]])).toBe('Codex y Claude trabajan en Glosa');
  expect(fraseActividad(['a', 'b', 'c'].map(n => [en(n, n)]))).toBe('3 agentes trabajan en 3 proyectos');
});
