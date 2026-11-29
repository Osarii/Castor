import { expect, test } from 'bun:test';

test('el retorno elimina códigos y tokens, no crea sesiones ni refleja errores remotos', async () => {
  const codigo = await Bun.file(new URL('./correoConfirmado.ts', import.meta.url)).text();
  const ejecutable = codigo.replace(/^import .+;$/gm, '');
  for (const [search, hash, fallo] of [
    ['?code=secreto', '', false],
    ['', '#access_token=secreto&refresh_token=privado', false],
    ['?error=access_denied&error_description=secreto', '', true],
    ['', '#error=otp_expired', true],
  ] as const) {
    let destino = '';
    const resultado = { textContent:'' };
    const ventana = { location:{ search, hash, pathname:'/correo-confirmado.html' },
      history:{ replaceState:(_a:unknown, _b:string, ruta:string) => { destino = ruta; } } };
    new Function('window', 'document', ejecutable)(ventana, { getElementById:() => resultado });
    expect(destino).toBe('/correo-confirmado.html');
    expect(resultado.textContent.includes('No se pudo')).toBe(fallo);
    expect(resultado.textContent).not.toContain('secreto');
  }
});
