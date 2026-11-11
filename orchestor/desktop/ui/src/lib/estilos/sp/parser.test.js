import { describe, expect, test } from 'bun:test';
import { parseSp, serializeSp } from './parser.js';

describe('Parser y Serializador de formato .sp', () => {
  const ejemploSp = `# Style Pack de prueba
sp 1
pack castor-minimal "Minimalista"
autor "Castor Taller"
licencia personal
precio 0
descripcion "Un pack minimalista y ligero."
incluir componentes

token color.fondo #ffffff
token color.texto #111111
token color.acento #2255ff
token fuente.base "Inter, sans-serif"
token espacio.1 4px
token espacio.2 8px
token radio.m 8px
token ancho.max 960px

comp button.primary 101
  html <a class="btn btn-primary" href="{href}">{texto}</a>
  css .btn-primary{background:var(--color-acento);color:var(--color-fondo);padding:var(--espacio-2) var(--espacio-4);border-radius:var(--radio-m)}
  variante grande css .btn-primary{padding:var(--espacio-4) var(--espacio-6)}

regla ancho.max 960px
evitar sombras duras
evitar fuentes fuera de fuente.base
`;

  test('parsea correctamente un archivo .sp completo', () => {
    const ast = parseSp(ejemploSp);
    expect(ast.version).toBe(1);
    expect(ast.id).toBe('castor-minimal');
    expect(ast.nombre).toBe('Minimalista');
    expect(ast.autor).toBe('Castor Taller');
    expect(ast.licencia).toBe('personal');
    expect(ast.precio).toBe(0);
    expect(ast.descripcion).toBe('Un pack minimalista y ligero.');
    expect(ast.incluye).toEqual(['componentes']);

    // Tokens
    expect(ast.tokens['color.fondo']).toBe('#ffffff');
    expect(ast.tokens['color.texto']).toBe('#111111');
    expect(ast.tokens['color.acento']).toBe('#2255ff');
    expect(ast.tokens['fuente.base']).toBe('Inter, sans-serif');
    expect(ast.tokens['ancho.max']).toBe('960px');

    // Componentes
    expect(ast.componentes['button.primary']).toBeDefined();
    const btn = ast.componentes['button.primary'];
    expect(btn.alias).toBe(101);
    expect(btn.html).toBe('<a class="btn btn-primary" href="{href}">{texto}</a>');
    expect(btn.huecos).toEqual(['href', 'texto']);
    expect(btn.css).toContain('var(--color-acento)');
    expect(btn.variantes.grande.css).toContain('var(--espacio-6)');

    // Alias map
    expect(ast.aliasMap[101]).toBe('button.primary');

    // Reglas y evitar
    expect(ast.reglas).toEqual(['ancho.max 960px']);
    expect(ast.evitar).toEqual(['sombras duras', 'fuentes fuera de fuente.base']);
  });

  test('ida y vuelta (roundtrip): parse -> serialize -> parse produce estructuras idénticas', () => {
    const ast1 = parseSp(ejemploSp);
    const serialized = serializeSp(ast1);
    const ast2 = parseSp(serialized);

    expect(ast2.version).toBe(ast1.version);
    expect(ast2.id).toBe(ast1.id);
    expect(ast2.nombre).toBe(ast1.nombre);
    expect(ast2.autor).toBe(ast1.autor);
    expect(ast2.licencia).toBe(ast1.licencia);
    expect(ast2.precio).toBe(ast1.precio);
    expect(ast2.descripcion).toBe(ast1.descripcion);
    expect(ast2.incluye).toEqual(ast1.incluye);
    expect(ast2.tokens).toEqual(ast1.tokens);
    expect(ast2.componentes).toEqual(ast1.componentes);
    expect(ast2.aliasMap).toEqual(ast1.aliasMap);
    expect(ast2.reglas).toEqual(ast1.reglas);
    expect(ast2.evitar).toEqual(ast1.evitar);
  });

  test('preserva valores hexadecimales con # sin confundirlos con comentarios', () => {
    const sp = `
sp 1
token color.acento #336699
token color.borde #e5e7eb
# Este sí es un comentario
comp badge 201
  html <span style="background: #336699;">{texto}</span>
  css .badge{border-color: #e5e7eb}
`;
    const ast = parseSp(sp);
    expect(ast.tokens['color.acento']).toBe('#336699');
    expect(ast.tokens['color.borde']).toBe('#e5e7eb');
    expect(ast.componentes.badge.html).toContain('#336699');
    expect(ast.componentes.badge.css).toContain('#e5e7eb');
  });

  test('lanza error con número de línea para líneas inválidas', () => {
    const sp = `sp 1
instruccion_totalmente_invalida parametro
`;
    expect(() => parseSp(sp)).toThrow(/Línea 2: Instrucción no reconocida/);
  });

  test('lanza error con número de línea para identificador de componente duplicado', () => {
    const sp = `sp 1
comp button.primary 101
  html <button>{texto}</button>
comp button.primary 102
  html <button>{texto}</button>
`;
    expect(() => parseSp(sp)).toThrow(/Línea 4: Identificador de componente duplicado: "button.primary"/);
  });

  test('lanza error con número de línea para alias numérico duplicado', () => {
    const sp = `sp 1
comp button.primary 101
  html <button>{texto}</button>
comp button.ghost 101
  html <a>{texto}</a>
`;
    expect(() => parseSp(sp)).toThrow(/Línea 4: Alias numérico duplicado: "101"/);
  });

  test('lanza error con número de línea para hueco sin cerrar en la plantilla HTML', () => {
    const sp = `sp 1
comp button.primary 101
  html <button class="{clase">{texto}</button>
`;
    expect(() => parseSp(sp)).toThrow(/Línea 3: Hueco sin cerrar en la plantilla HTML/);
  });

  test('lanza error para instrucciones indentadas fuera de componente', () => {
    const sp = `sp 1
  html <div>fuera</div>
`;
    expect(() => parseSp(sp)).toThrow(/Línea 2: Instrucción indentada fuera de la definición de un componente/);
  });
});

test('pack con versión, página y props conserva ida y vuelta', () => {
  const fuente = 'sp 1\nversion 2.1.0\npack nuevo\nalias-de viejo\ncomp hero 102\n  prop titulo texto\n  html <section class="sp-hero">{titulo}</section>\n  css .sp-hero{color:var(--color-texto)}\npagina\n  hero titulo="Hola"\n';
  const ast = parseSp(fuente);
  const vuelta = parseSp(serializeSp(ast));
  expect(vuelta.versionPack).toBe('2.1.0');
  expect(vuelta.aliasDe).toEqual(['viejo']);
  expect(vuelta.pagina).toEqual(['hero titulo="Hola"']);
  expect(vuelta.componentes.hero.props.titulo).toBe('texto');
  expect(() => parseSp('sp 2\npack nuevo')).toThrow(/Formato sp 2/);
});
