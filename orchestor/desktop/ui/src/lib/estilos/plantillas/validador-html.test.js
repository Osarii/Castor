import { test, expect } from 'bun:test';
import { validarHtmlLibre, validarCss } from './validador-html.js';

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
