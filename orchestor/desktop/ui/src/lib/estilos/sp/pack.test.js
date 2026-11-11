import { test, expect } from 'bun:test';
import { parseSp } from './parser.js';
import { fusionarComponentes, validarPack } from './pack.js';
import { COMPONENTES_BASE_AST, PACKS_SP_MAP, compilarPagina } from './compilar.js';

const bases = { componentes: COMPONENTES_BASE_AST };
test('sustitución conserva alias y detecta conflictos e inclusiones inexistentes', () => {
  const pack = parseSp('sp 1\npack prueba\nincluir componentes\ncomp hero 102\n  html <section class="sp-hero">{titulo}</section>\n  css .sp-hero{color:var(--color-texto)}');
  expect(fusionarComponentes(pack, bases).componentes.hero.html).toContain('section');
  pack.componentes.hero.alias = 999;
  expect(() => fusionarComponentes(pack, bases)).toThrow(/Línea 4/);
  expect(() => fusionarComponentes(parseSp('sp 1\npack prueba\nincluir ausente'), bases)).toThrow(/Incluir inexistente/);
});
test('rechaza HTML y CSS inseguros y raw por defecto', () => {
  for (const html of ['<script>x</script>', '<div onclick="x">x</div>']) {
    const pack = parseSp(`sp 1\npack prueba\ncomp hero 102\n  html ${html}`);
    expect(() => validarPack(pack)).toThrow();
  }
  const pack = parseSp('sp 1\npack prueba\ncomp hero 102\n  html <div class="sp-hero">x</div>\n  css .sp-hero{background:url(x)}');
  expect(() => validarPack(pack)).toThrow(/url/);
  expect(() => compilarPagina('raw {\nx\n}')).toThrow(/raw desactivado/);
});
test('los packs oficiales no tienen advertencias de componentes o tokens', () => {
  for (const pack of Object.values(PACKS_SP_MAP)) expect(validarPack(pack, bases).advertencias).toEqual([]);
});

test('archivo autocontenido compila con versión, hash y URL segura', () => {
  const pack = parseSp('sp 1\nversion 1.2.0\npack solo\ntoken color.fondo #fff\ncomp button.primary 103\n  prop href url\n  prop texto texto\n  html <a class="sp-btn" href="{href}">{texto}</a>\n  css .sp-btn{color:var(--color-fondo)}');
  const salida = compilarPagina('button.primary href="/contacto" texto="Ir"', { packAst: pack });
  expect(salida.versionPack).toBe('1.2.0');
  expect(salida.hashPack).toMatch(/^[0-9a-f]{8}$/);
  expect(salida.html).toContain('href="/contacto"');
  expect(() => compilarPagina('button.primary href="javascript:alert(1)" texto="Ir"', { packAst: pack })).toThrow(/URL no permitida/);
});
