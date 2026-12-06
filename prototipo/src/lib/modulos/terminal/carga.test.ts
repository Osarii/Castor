import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';

test('panel diferido y sesión presentan errores recuperables con Reintentar', async () => {
  const panel = await Bun.file(new URL('../../shell/SeccionDiferida.svelte', import.meta.url)).text();
  expect(panel).toContain('conPlazo(cargar()');
  expect(panel).toContain('onMount(() => despuesDePintar(() => { carga = iniciar(); }))');
  expect(panel).toContain('<svelte:boundary>');
  expect(panel).toContain('onclick={reset}>Reintentar');
  expect(panel).toContain('carga = iniciar()');
  const sesion = await Bun.file(new URL('./TerminalSesion.svelte', import.meta.url)).text();
  expect(sesion).toMatch(/<button\b[^>]*onclick=\{iniciar\}[^>]*><EtiquetaRodante>Reintentar<\/EtiquetaRodante><\/button>/);
  expect(sesion).toContain('controlador?.destruir()');
  expect(sesion).toContain("import '@xterm/xterm/css/xterm.css'");
  for (const codigo of [panel, sesion]) expect(() => compile(codigo, { generate: 'client' })).not.toThrow();
});
