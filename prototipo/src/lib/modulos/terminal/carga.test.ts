import { expect, test } from 'bun:test';
import { compile } from 'svelte/compiler';

test('panel diferido y sesión presentan errores recuperables con Reintentar', async () => {
  const panel = await Bun.file(new URL('../../shell/SeccionDiferida.svelte', import.meta.url)).text();
  expect(panel).toContain("abrirVistaDiferida(abrir)");
  expect(panel).toContain('if (!enCache) untrack(iniciar)');
  expect(panel).toContain('error={carga.error} reintentar={iniciar}');
  expect(panel).toContain('<LimiteVista mensaje={mensajes[1]}>');
  const limite = await Bun.file(new URL('../../shell/LimiteVista.svelte', import.meta.url)).text();
  expect(limite).toContain('<svelte:boundary>');
  expect(limite).toContain('reintentar={reset}');
  const fallo = await Bun.file(new URL('../../shell/FalloVista.svelte', import.meta.url)).text();
  expect(fallo).not.toContain('Ver detalle técnico');
  expect(fallo).toContain('falloTrazaLegible(');
  expect(fallo).not.toContain('<pre');
  expect(fallo).toContain('onclick={reintentar}>Reintentar');
  const sesion = await Bun.file(new URL('./TerminalSesion.svelte', import.meta.url)).text();
  expect(sesion).toMatch(/<button\b[^>]*onclick=\{iniciar\}[^>]*><EtiquetaRodante>Reintentar<\/EtiquetaRodante><\/button>/);
  expect(sesion).toContain('controlador?.destruir()');
  expect(sesion).toContain("import '@xterm/xterm/css/xterm.css'");
  for (const codigo of [panel, limite, fallo, sesion]) expect(() => compile(codigo, { generate: 'client' })).not.toThrow();
});
