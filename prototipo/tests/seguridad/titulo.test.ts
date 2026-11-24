import { expect, test } from 'bun:test';
import { createServer } from 'vite';

test('el título de un objetivo se renderiza como texto y no como HTML', async () => {
  const vite = await createServer({
    server: { middlewareMode: true, ws: false, watch: null },
    appType: 'custom',
  });
  try {
    const { render } = await vite.ssrLoadModule('svelte/server');
    const { default: ModalEventos } = await vite.ssrLoadModule(
      '/src/lib/modulos/persistente/ModalEventos.svelte',
    );
    const titulo = '<em>Compras & ventas</em>';
    const { body } = render(ModalEventos, {
      props: { objetivoId: 'prueba', titulo, alCerrar: () => {} },
    });
    expect(body).toContain('&lt;em>Compras &amp; ventas&lt;/em>');
    expect(body).not.toContain('<em>Compras');
  } finally {
    await vite.close();
  }
}, 60_000);
