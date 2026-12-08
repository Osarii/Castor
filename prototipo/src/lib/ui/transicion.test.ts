import { expect, test } from 'bun:test';
import { modalNativo } from './transicion';

test('el modal abre en la capa nativa y se cierra al desmontarse', () => {
  const acciones: string[] = [];
  const nodo = { showModal: () => acciones.push('abrir'), close: () => acciones.push('cerrar') } as unknown as HTMLDialogElement;
  const accion = modalNativo(nodo);
  expect(acciones).toEqual(['abrir']);
  accion.destroy();
  expect(acciones).toEqual(['abrir', 'cerrar']);
});

const fuente = await Bun.file(new URL('./transicion.ts', import.meta.url)).text();
const codigo = new Bun.Transpiler({ loader: 'ts' }).transformSync(fuente.replace(/^import .*\n/m, '').replaceAll('export function', 'function'));

function detalles(popover: boolean) {
  const escuchas = new Map<string, (evento: object) => void>();
  const eventos = {
    addEventListener: (nombre: string, fn: (evento: object) => void) => escuchas.set(nombre, fn),
    removeEventListener: (nombre: string) => escuchas.delete(nombre),
  };
  let focos = 0;
  class Elemento {
    constructor(private selector: string) {}
    closest(selector: string) { return selector.split(',').includes(this.selector) ? this : null; }
    focus() { focos++; }
    querySelector() { return null; }
  }
  const resumen = new Elemento('summary'), contenido = new Elemento('button'), exterior = new Elemento('div');
  const nodo = { ...eventos, open: false, querySelector: () => resumen, contains: (el: Elemento) => el === contenido };
  const crear = new Function('window', 'Node', 'Element', 'HTMLElement', 'document', 'getComputedStyle', 'puedeAnimar', `${codigo}; return plegable;`);
  const accion = crear(eventos, Elemento, Elemento, Elemento, { activeElement: contenido }, () => ({ listStyleType: 'none' }), () => false)(nodo, { popover });
  return { nodo, resumen, contenido, exterior, accion, escuchas, focos: () => focos };
}

test('details deja alternar al summary nativo y devuelve el foco al cerrar desde el resumen', () => {
  const { nodo, resumen, contenido, escuchas, accion, focos } = detalles(false);
  const click = escuchas.get('click')!;
  const preventDefault = () => { throw new Error('El clic debe conservar su acción nativa'); };
  click({ target: resumen, preventDefault });
  expect(nodo.open).toBe(false);
  expect(focos()).toBe(0);
  nodo.open = true;
  click({ target: contenido, preventDefault });
  click({ target: resumen, defaultPrevented: true, preventDefault });
  expect(focos()).toBe(0);
  click({ target: resumen, preventDefault });
  expect(nodo.open).toBe(true);
  expect(focos()).toBe(1);
  accion.destroy();
  expect(escuchas.size).toBe(0);
});

test('el menú cierra con Escape, clic fuera o foco fuera y libera sus escuchas', () => {
  const { nodo, contenido, exterior, escuchas, accion, focos } = detalles(true);
  nodo.open = true;
  escuchas.get('pointerdown')!({ composedPath: () => [contenido, nodo] });
  escuchas.get('focusout')!({ relatedTarget: contenido });
  expect(nodo.open).toBe(true);
  let prevenido = false, propagado = true;
  escuchas.get('keydown')!({ key: 'Escape', preventDefault: () => prevenido = true, stopPropagation: () => propagado = false });
  expect([nodo.open, focos(), prevenido, propagado]).toEqual([false, 1, true, false]);
  nodo.open = true;
  escuchas.get('focusout')!({ relatedTarget: exterior });
  expect(nodo.open).toBe(false);
  nodo.open = true;
  escuchas.get('pointerdown')!({ composedPath: () => [exterior] });
  expect(nodo.open).toBe(false);
  accion.destroy();
  expect(escuchas.size).toBe(0);
});
