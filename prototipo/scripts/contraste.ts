// scripts/contraste.ts
// Calcula las razones de contraste WCAG 2.1 para la paleta cobre y azul grisáceo en claro y oscuro.
// Umbrales WCAG AA: >= 4.5:1 para texto normal, >= 3.0:1 para componentes de UI, iconos y bordes.
// Ejecutar con: bun scripts/contraste.ts

export interface ColorRGB {
  r: number;
  g: number;
  b: number;
}

export function parseHex(hex: string): ColorRGB {
  let h = hex.trim().replace(/^#/, '');
  if (h.length === 3) {
    h = h.split('').map((c) => c + c).join('');
  }
  const num = parseInt(h, 16);
  return {
    r: (num >> 16) & 255,
    g: (num >> 8) & 255,
    b: num & 255,
  };
}

export function relativeLuminance(rgb: ColorRGB): number {
  const srgb = [rgb.r, rgb.g, rgb.b].map((val) => {
    const s = val / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * srgb[0] + 0.7152 * srgb[1] + 0.0722 * srgb[2];
}

export function contrastRatio(c1: string, c2: string): number {
  const l1 = relativeLuminance(parseHex(c1));
  const l2 = relativeLuminance(parseHex(c2));
  const lighter = Math.max(l1, l2);
  const darker = Math.min(l1, l2);
  return (lighter + 0.05) / (darker + 0.05);
}

// Se lee la fuente real para que una modificación del CSS invalide la prueba.
const css = await Bun.file(new URL('../src/app.css', import.meta.url)).text();
export function leerTokens(tema: 'claro' | 'oscuro'): Record<string, string> {
  const selector = tema === 'claro' ? ":root[data-tema='claro']" : ":root[data-tema='oscuro']";
  const inicio = css.indexOf(selector);
  const bloque = css.slice(css.indexOf('{', inicio) + 1, css.indexOf('}', inicio));
  const tokens = Object.fromEntries([...bloque.matchAll(/--([\w-]+):\s*(#[\da-f]{6});/gi)].map(m => [m[1], m[2]]));
  if (!tokens.bg || !tokens.pri) throw new Error('Faltan los tokens del tema ' + tema);
  return tokens;
}
export const tokensOscuro = leerTokens('oscuro');
export const tokensClaro = leerTokens('claro');

export interface EvaluacionPar {
  tema: 'claro' | 'oscuro';
  elemento: string;
  fondo: string;
  c1: string;
  c2: string;
  ratio: number;
  umbral: number;
  tipo: 'texto' | 'icono/borde';
  pasa: boolean;
}

export function evaluarPares(tema: 'claro' | 'oscuro', tokens: Record<string, string>): EvaluacionPar[] {
  const res: EvaluacionPar[] = [];

  const check = (elem: string, fondo: string, tipo: 'texto' | 'icono/borde', umbral: number) => {
    const c1 = tokens[elem];
    const c2 = tokens[fondo];
    const ratio = contrastRatio(c1, c2);
    res.push({
      tema,
      elemento: elem,
      fondo,
      c1,
      c2,
      ratio,
      umbral,
      tipo,
      pasa: ratio >= umbral,
    });
  };

  // Texto, incluidos campos, selección, hover y tarjeta elevada (4.5:1).
  for (const fondo of ['centro', 'panel', 'tarjeta-elevada', 'campo', 'sel', 'hover', 'secundario-hover']) {
    for (const elem of ['txt', 'txt2', 'txt3']) {
      check(elem, fondo, 'texto', 4.5);
    }
  }

  // 2. pri-t sobre fondos (centro, panel, bg, riel) (texto, umbral 4.5:1)
  for (const fondo of ['centro', 'panel', 'bg', 'riel', 'sel', 'secundario-hover']) {
    check('pri-t', fondo, 'texto', 4.5);
  }

  // 3. pri sobre fondos (centro, panel, bg, riel) (iconos/bordes, umbral 3.0:1)
  for (const fondo of ['centro', 'panel', 'bg', 'riel']) {
    check('pri-t', fondo, 'icono/borde', 3.0);
  }

  // 4. sobre-pri sobre pri (texto sobre botón primario, umbral 4.5:1)
  check('sobre-pri', 'pri', 'texto', 4.5);
  // 4b. texto blanco sobre el botón principal liso (estilo Linear)
  check('sobre-boton-pri', 'boton-pri', 'texto', 4.5);
  check('sobre-boton-pri', 'boton-pri-hover', 'texto', 4.5);

  // Los estados también aparecen como texto normal: se exige 4.5:1.
  for (const fondo of ['centro', 'panel', 'tarjeta-elevada']) {
    for (const elem of ['atn', 'ok', 'rojo']) {
      check(elem, fondo, 'texto', 4.5);
    }
  }

  check('sobre-error', 'rojo', 'texto', 4.5);
  check('sobre-aviso', 'atn', 'texto', 4.5);
  check('sobre-secundario', 'secundario', 'texto', 4.5);
  for (const fondo of ['centro', 'panel', 'campo', 'sel']) {
    check('linea2', fondo, 'icono/borde', 3);
    check('focus-line', fondo, 'icono/borde', 3);
  }
  check('atn', 'atnf', 'texto', 4.5);
  check('traza-en-curso', 'centro', 'texto', 4.5);
  check('traza-en-curso', 'panel', 'texto', 4.5);
  check('traza-en-curso', 'tarjeta-elevada', 'texto', 4.5);
  check('traza-en-curso', 'fondo-informativo', 'texto', 4.5);
  check('txt', 'fondo-informativo', 'texto', 4.5);
  check('focus-line', 'tarjeta-elevada', 'icono/borde', 3);
  for (const fondo of ['centro', 'sel', 'hover']) {
    for (const estado of ['traza-en-curso', 'traza-cache', 'ok', 'rojo', 'linea2', 'txt2']) check(estado, fondo, 'icono/borde', 3);
    check('rojo', fondo, 'texto', 4.5);
  }
  return res;
}

function imprimirTabla() {
  console.log('='.repeat(80));
  console.log('REVISIÓN DE CONTRASTE WCAG 2.1 — PALETA COBRE Y AZUL GRISÁCEO');
  console.log('='.repeat(80));

  const filasOscuro = evaluarPares('oscuro', tokensOscuro);
  const filasClaro = evaluarPares('claro', tokensClaro);
  const todas = [...filasOscuro, ...filasClaro];

  console.log(
    'Tema'.padEnd(8) +
    'Par'.padEnd(24) +
    'Hex'.padEnd(20) +
    'Ratio'.padEnd(10) +
    'Umbral'.padEnd(10) +
    'Tipo'.padEnd(14) +
    'Estado'
  );
  console.log('-'.repeat(80));

  let fallos = 0;
  for (const f of todas) {
    const par = `${f.elemento} sobre ${f.fondo}`;
    const hex = `${f.c1} / ${f.c2}`;
    const ratioStr = `${f.ratio.toFixed(2)}:1`;
    const umbralStr = `>= ${f.umbral.toFixed(1)}:1`;
    const estado = f.pasa ? '✓ Pasa' : '✗ Falla';
    if (!f.pasa) fallos++;

    console.log(
      f.tema.padEnd(8) +
      par.padEnd(24) +
      hex.padEnd(20) +
      ratioStr.padEnd(10) +
      umbralStr.padEnd(10) +
      f.tipo.padEnd(14) +
      estado
    );
  }

  console.log('-'.repeat(80));
  console.log(`Total pares analizados: ${todas.length}. Fallos: ${fallos}.`);
  if (fallos === 0) {
    console.log('✓ Todos los pares evaluados cumplen o superan los requisitos WCAG.');
  } else {
    console.error(`✗ Se encontraron ${fallos} pares que no cumplen el contraste WCAG.`);
    process.exit(1);
  }
}

if (import.meta.main) {
  imprimirTabla();
}
