import { expect, test } from 'bun:test';
import type { ReporteEscucha } from '$lib/servicios/escucha';
import { filtrarReportes } from './filtrarReportes';

const r = (o: Partial<ReporteEscucha>) => ({ id: 'abcdef1234', title: 'Error al pagar', description: 'Falla', status: 'nuevo', kind: 'bug', priority: 'alta', ...o }) as ReporteEscucha;
const todos = { consulta: '', estado: 'todos', tipo: 'todos', prioridad: 'todos' };

test('sin filtros devuelve todo', () => {
  expect(filtrarReportes([r({}), r({ id: 'x' })], todos)).toHaveLength(2);
});
test('filtra por texto, referencia y contacto', () => {
  const lista = [r({}), r({ id: '99999999zz', title: 'Idea', description: 'Otra', email: 'ana@ejemplo.com' })];
  expect(filtrarReportes(lista, { ...todos, consulta: 'PAGAR' })).toHaveLength(1);
  expect(filtrarReportes(lista, { ...todos, consulta: '9999' })).toHaveLength(1);
  expect(filtrarReportes(lista, { ...todos, consulta: 'ana@' })).toHaveLength(1);
});
test('combina estado, tipo y prioridad', () => {
  const lista = [r({}), r({ status: 'resuelto' }), r({ kind: 'recomendacion' as ReporteEscucha['kind'] })];
  expect(filtrarReportes(lista, { ...todos, estado: 'nuevo', tipo: 'bug' })).toHaveLength(1);
  expect(filtrarReportes(lista, { ...todos, prioridad: 'baja' })).toHaveLength(0);
});
