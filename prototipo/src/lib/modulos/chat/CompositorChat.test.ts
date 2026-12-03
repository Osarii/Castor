import { expect, test } from 'bun:test';

// Prueba el manejador real sin DOM ni consultas a agentes.
const fuente = await Bun.file(new URL('./CompositorChat.svelte', import.meta.url)).text();
const cuerpo = fuente.split('async function enviar() {')[1].split('\n  function aplicarSugerencia')[0];
const crear = new Function('onEnviar', `
  let borrador = '  mi consulta  ', deshabilitado = false, enviando = false;
  const requestAnimationFrame = () => {}, area = undefined;
  async function enviar() { ${cuerpo}
  return { enviar, texto: () => borrador };
`);

test('conserva el borrador cuando la validación rechaza el envío', async () => {
  expect(fuente).toMatch(/type="submit"\s+class="b primario"\s+disabled=\{deshabilitado \|\| enviando \|\| !borrador\.trim\(\)\}/);
  const componente = crear(async (texto: string) => { expect(texto).toBe('mi consulta'); return false; });
  await componente.enviar();
  expect(componente.texto()).toBe('  mi consulta  ');
});

test('borra el borrador solo después de completar el envío', async () => {
  let completar!: (valor: boolean) => void;
  const componente = crear(() => new Promise<boolean>((resolve) => { completar = resolve; }));
  const envio = componente.enviar();
  expect(componente.texto()).toBe('  mi consulta  ');
  completar(true);
  await envio;
  expect(componente.texto()).toBe('');
});

test('conserva el borrador si el envío falla', async () => {
  const componente = crear(async () => { throw new Error('sin conexión'); });
  await expect(componente.enviar()).rejects.toThrow('sin conexión');
  expect(componente.texto()).toBe('  mi consulta  ');
});
