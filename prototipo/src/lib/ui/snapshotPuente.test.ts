import { expect, test } from 'bun:test';

test('ui_snapshot prioriza nombres accesibles en pestañas, menús e interruptores', async () => {
  const script = await Bun.file(new URL('../../../src-tauri/src/ui_bridge/snapshot.js', import.meta.url)).text();
  function elemento(tagName: string, datos: {
    texto?: string; tipo?: string; valor?: string; etiqueta?: string; atributos?: Record<string, string>;
  }) {
    return {
      tagName, type: datos.tipo, value: datos.valor, innerText: datos.texto ?? '',
      labels: datos.etiqueta ? [{ innerText: datos.etiqueta }] : [],
      getAttribute: (nombre: string) => datos.atributos?.[nombre],
      setAttribute() {},
      closest: () => null,
      getBoundingClientRect: () => ({ width: 32, height: 32 }),
    };
  }
  const controles = [
    elemento('BUTTON', { texto: 'Lienzo', atributos: { role: 'tab' } }),
    elemento('SUMMARY', { atributos: { 'aria-label': 'Carpeta y fuente de los datos' } }),
    elemento('BUTTON', { atributos: { 'aria-label': 'Actualizar consumo' } }),
    elemento('SUMMARY', { texto: '…', atributos: { 'aria-label': 'Más acciones' } }),
    elemento('INPUT', { tipo: 'checkbox', valor: 'on', etiqueta: 'Limitar invocaciones por día', atributos: { role: 'switch' } }),
    elemento('INPUT', { tipo: 'checkbox', valor: 'on', etiqueta: 'Comprobé que esta cuenta volvió a tener cuota' }),
    elemento('BUTTON', { texto: 'Otro', atributos: { 'aria-labelledby': 'titulo' } }),
  ];
  const ejecutar = new Function('document', 'location', 'getComputedStyle', `return ${script}`);
  const respuesta = ejecutar({
    querySelectorAll: (selector: string) => selector === '[data-castor-ref]' ? [] : controles,
    getElementById: (id: string) => id === 'titulo' ? { textContent: 'Presupuesto' } : null,
  }, { href: 'tauri://localhost' }, () => ({ visibility: 'visible', display: 'block' }));
  expect(respuesta.elementos.map(({ rol, texto }: { rol: string; texto: string }) => [rol, texto])).toEqual([
    ['tab', 'Lienzo'], ['button', 'Carpeta y fuente de los datos'], ['button', 'Actualizar consumo'],
    ['button', 'Más acciones'], ['switch', 'Limitar invocaciones por día'],
    ['checkbox', 'Comprobé que esta cuenta volvió a tener cuota'], ['button', 'Presupuesto'],
  ]);
});
