import { expect, test } from 'bun:test';
import { focoDialogo } from './focoDialogo';

test('el diálogo conserva Tab, cierra con Escape y devuelve el foco', async () => {
  let activo: { focus: () => void; isConnected?: boolean } | undefined;
  const control = () => ({ isConnected: true, focus() { activo = this; } });
  const origen = control(), primero = control(), ultimo = control();
  let listener: ((e: KeyboardEvent) => void) | undefined, cierres = 0;
  const nodo = {
    querySelectorAll: () => [primero, ultimo],
    addEventListener: (_: string, fn: (e: KeyboardEvent) => void) => { listener = fn; },
    removeEventListener: () => { listener = undefined; },
    focus() { activo = nodo; },
  } as unknown as HTMLElement;
  const previo = Object.getOwnPropertyDescriptor(globalThis, 'document');
  Reflect.set(globalThis, 'document', { get activeElement() { return activo; } });
  activo = origen;
  try {
    const accion = focoDialogo(nodo, () => { cierres++; });
    await new Promise<void>(resolve => queueMicrotask(resolve));
    expect(activo).toBe(primero);
    let evitado = false;
    listener?.({ key: 'Tab', shiftKey: true, preventDefault() { evitado = true; } } as KeyboardEvent);
    expect(evitado).toBe(true);
    expect(activo).toBe(ultimo);
    listener?.({ key: 'Escape', preventDefault() {} } as KeyboardEvent);
    expect(cierres).toBe(1);
    accion.destroy();
    expect(activo).toBe(origen);
  } finally {
    if (previo) Object.defineProperty(globalThis, 'document', previo);
    else Reflect.deleteProperty(globalThis, 'document');
  }
});
