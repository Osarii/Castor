import { expect, test } from 'bun:test';

test('minimizar y cerrar activan solo una ventana visible', async () => {
  const previo = Object.getOwnPropertyDescriptor(globalThis, '$state');
  Reflect.set(globalThis, '$state', (value: unknown) => value);
  try {
    const { escritorio, abrirPanel, minimizarVentana, cerrarPanel } = await import('./escritorio.svelte');
    abrirPanel('ajustes');
    abrirPanel('reuniones');
    minimizarVentana('reuniones');
    expect(escritorio.activa).toBe('ajustes');
    minimizarVentana('ajustes');
    expect(escritorio.activa).toBe('principal');
    minimizarVentana('principal');
    expect(escritorio.activa).toBe('');
    cerrarPanel('reuniones');
    expect(escritorio.activa).toBe('');
    escritorio.paneles = [];
    escritorio.principalMinimizada = false;
    escritorio.activa = 'principal';
    escritorio.orden = ['principal'];
  } finally {
    if (previo) Object.defineProperty(globalThis, '$state', previo);
    else Reflect.deleteProperty(globalThis, '$state');
  }
});
