import { test, expect } from 'bun:test';
import { parseSp } from './parser.js';
import { fusionarComponentes, validarPack, validarHtmlLibre, validarCss } from './pack.js';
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
const packCon = (campo, valor) => parseSp(`sp 1\npack prueba\ncomp hero 102\n  html ${campo === 'html' ? valor : '<div class="sp-hero">x</div>'}\n  css ${campo === 'css' ? valor : '.sp-hero{color:red}'}`);
const rechaza = (campo, valor, mensaje) => expect(() => validarPack(packCon(campo, valor))).toThrow(new RegExp(`packs/prueba\\.sp:3:.*${mensaje}`));

test('CSS no puede romper style con etiquetas', () => rechaza('css', '.sp-x{color:red}</style><script>x</script>', 'carácter prohibido'));
test('cada selector de una lista requiere prefijo', () => rechaza('css', '.sp-a,body{color:red}', 'selector sin prefijo'));
test('valida selectores anidados en media y supports', () => {
  for (const grupo of ['@media(max-width:600px)', '@supports(display:grid)']) rechaza('css', `${grupo}{body{color:red}}`, 'selector sin prefijo');
});
test('rechaza funciones, escapes y propiedades CSS peligrosas', () => {
  for (const css of ['.sp-x{width:expression(alert(1))}', '.sp-x{background:\\75rl(x)}', '.sp-x{color:javascript:x}', '.sp-x{behavior:x}', '.sp-x{-moz-binding:x}']) rechaza('css', css, 'prohibido');
});
test('rechaza URL literales peligrosas y permite huecos', () => {
  for (const scheme of ['javascript:', 'data:', 'vbscript:']) rechaza('html', `<a class="sp-x" href="${scheme}x">x</a>`, 'URL');
  for (const attr of ['src', 'action']) rechaza('html', `<a class="sp-x" ${attr}="javascript:x">x</a>`, `atributo ${attr} prohibido`);
  expect(() => validarPack(packCon('html', '<a class="sp-x" href="{destino}">x</a>'))).not.toThrow();
});
test('tokeniza atributos separados por barra, sin comillas o repetidos', () => {
  rechaza('html', '<div class="sp-x"/onclick=1>x</div>', 'atributo HTML mal formado');
  rechaza('html', '<div class=sp-x>x</div>', 'sin comillas');
  rechaza('html', '<div class="sp-x" class="sp-y">x</div>', 'repetido');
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

const DOC_LIMPIO = `<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
  <title>Página Limpia</title>
  <style>
    body { margin: 0; color: #111827; }
    h1 { font-size: 24px; }
    .hero { padding: 16px; }
    @media (max-width: 600px) {
      .hero { padding: 8px; }
    }
  </style>
</head>
<body>
  <header><nav><a href="#inicio">Inicio</a><a href="/contacto">Contacto</a></nav></header>
  <main><section class="hero"><h1>Título</h1><p>Descripción</p><button type="submit">Acción</button></section></main>
  <footer>© 2026</footer>
</body>
</html>`;

test('validarHtmlLibre permite documento limpio completo', () => {
  expect(validarHtmlLibre(DOC_LIMPIO)).toBe(true);
});

test('validarHtmlLibre rechaza script, onclick, javascript: en href e iframe', () => {
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('<h1>Título</h1>', '<script>alert(1)</script>'))).toThrow(/etiqueta <script> prohibida/);
  expect(() => validarHtmlLibre('<script>alert(1)</script>')).toThrow(/etiqueta <script> prohibida/);
  expect(() => validarHtmlLibre('<SCRIPT>alert(1)</SCRIPT>')).toThrow(/etiqueta <SCRIPT> prohibida/);
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('<button', '<button onclick="alert(1)"'))).toThrow(/atributo onclick prohibido/);
  expect(() => validarHtmlLibre('<button onclick="x">x</button>')).toThrow(/atributo onclick prohibido/);
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('href="/contacto"', 'href="javascript:alert(1)"'))).toThrow(/URL href no permitida/);
  expect(() => validarHtmlLibre('<a href="javascript:alert(1)">x</a>')).toThrow(/URL href no permitida/);
  expect(() => validarHtmlLibre('<a href="data:text/html,x">x</a>')).toThrow(/URL href no permitida/);
  expect(() => validarHtmlLibre('<a href="vbscript:x">x</a>')).toThrow(/URL href no permitida/);
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('<h1>Título</h1>', '<iframe src="https://evil.com"></iframe>'))).toThrow(/etiqueta <iframe> prohibida/);
  expect(() => validarHtmlLibre('<iframe></iframe>')).toThrow(/etiqueta <iframe> prohibida/);
});

test('validarHtmlLibre rechaza romper style con etiquetas y funciones o URLs en style', () => {
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('color: #111827;', '</style><script>alert(1)</script>'))).toThrow();
  expect(() => validarHtmlLibre('<style>.x{color:red}</style><script>alert(1)</script>')).toThrow(/etiqueta <script> prohibida/);
  expect(() => validarHtmlLibre('<style>.x{color:red</style><script>x</script></style>')).toThrow();
  expect(() => validarHtmlLibre(DOC_LIMPIO.replace('color: #111827;', 'background: url(https://evil.com/x.png);'))).toThrow(/url\( prohibido en CSS/);
  expect(() => validarHtmlLibre('<style>body{background:url(x)}</style>')).toThrow(/url\( prohibido en CSS/);
  expect(() => validarHtmlLibre('<style>body{@import "x.css";}</style>')).toThrow(/@import prohibido en CSS/);
  expect(() => validarHtmlLibre('<style>body{width:expression(alert(1))}</style>')).toThrow(/expression\( prohibido en CSS/);
  expect(() => validarHtmlLibre('<style>body{color:\\75rl(x)}</style>')).toThrow(/carácter prohibido en CSS/);
  expect(() => validarCss('.x{color:red}</style><script>x</script>', msg => { throw new Error(msg); }, false)).toThrow(/carácter prohibido en CSS/);
  expect(() => validarCss('body{color:red;}', msg => { throw new Error(msg); }, false)).not.toThrow();
});

test('validarHtmlLibre permite atributos estándar como id y for en formularios', () => {
  expect(() => validarHtmlLibre('<form><label for="nombre">Nombre</label><input id="nombre" name="nombre" type="text"/></form>')).not.toThrow();
});

test('validarHtmlLibre rechaza javascript: ofuscado en href', () => {
  for (const v of ['&#106;avascript:alert(1)', '&Tab;javascript:x', 'java\tscript:x', '\u0001javascript:x', ' JaVaScRiPt:x', 'file:///etc/passwd'])
    expect(() => validarHtmlLibre(`<a href="${v}">x</a>`)).toThrow(/URL href no permitida/);
  for (const v of ['https://x.com/a', 'mailto:a@b.c', '/contacto', '#top', 'pagina.html'])
    expect(() => validarHtmlLibre(`<a href="${v}">x</a>`)).not.toThrow();
});
