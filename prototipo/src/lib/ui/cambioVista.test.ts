import { expect, test } from 'bun:test';
import { cambioVista } from './cambioVista';

test('no anima el arranque ni las actualizaciones de datos; repite cambios de vista y omite Diseño', () => {
  const clases = new Set<string>();
  const nodo = { classList: {
    add: (clase: string) => clases.add(clase),
    remove: (...lista: string[]) => lista.forEach(clase => clases.delete(clase)),
  } } as unknown as HTMLElement;
  const accion = cambioVista(nodo, 'inicio');
  expect(clases.size).toBe(0);
  accion.update('inicio'); expect(clases.size).toBe(0);
  accion.update('tareas'); expect([...clases]).toEqual(['vista-a']);
  accion.update('chat'); expect([...clases]).toEqual(['vista-b']);
  accion.update(null); expect(clases.size).toBe(0);
  accion.update('chat'); expect([...clases]).toEqual(['vista-a']);
});
