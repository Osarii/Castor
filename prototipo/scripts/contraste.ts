// scripts/contraste.ts
// Calcula las razones de contraste WCAG 2.1 para la paleta Medianoche en claro y oscuro.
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

// Tokens de la paleta Medianoche
// Ajustes realizados sobre los valores de maqueta para cumplir WCAG AA:
// 1. Oscuro --txt3: ajustado de #6A7D95 a #74879E para superar 4.5:1 sobre --panel (#0F1824, 4.85:1) y --centro (#0B121B, 5.11:1).
// 2. Oscuro --pri: ajustado de #4C82F2 a #3570E8 para que --sobre-pri (#FFFFFF) alcance 4.53:1 (umbral texto 4.5:1),
//    manteniendo >= 3.9:1 sobre los fondos oscuros (#0F1824 y #0B121B).
export const tokensOscuro: Record<string, string> = {
  bg: '#070C13',
  riel: '#05080E',
  centro: '#0B121B',
  panel: '#0F1824',
  campo: '#080D14',
  txt: '#E8EEF7',
  txt2: '#9DAEC4',
  txt3: '#74879E', // Ajustado desde #6A7D95
  pri: '#3570E8',  // Ajustado desde #4C82F2
  'pri-t': '#7FA8FF',
  'sobre-pri': '#FFFFFF',
  atn: '#F0C078',
  ok: '#5FD1A3',
  rojo: '#F2A0A0',
};

export const tokensClaro: Record<string, string> = {
  bg: '#E9EEF6',
  riel: '#DDE5F0',
  centro: '#FFFFFF',
  panel: '#F3F6FB',
  campo: '#FFFFFF',
  txt: '#0F1B2E',
  txt2: '#41536C',
  txt3: '#5A6C85',
  pri: '#1F4FD0',
  'pri-t': '#1F4FD0',
  'sobre-pri': '#FFFFFF',
  atn: '#8A5A12',
  ok: '#117A58',
  rojo: '#A13A3A',
};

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

  // 1. txt / txt2 / txt3 sobre centro y panel (texto, umbral 4.5:1)
  for (const fondo of ['centro', 'panel']) {
    for (const elem of ['txt', 'txt2', 'txt3']) {
      check(elem, fondo, 'texto', 4.5);
    }
  }

  // 2. pri-t sobre fondos (centro, panel, bg, riel) (texto, umbral 4.5:1)
  for (const fondo of ['centro', 'panel', 'bg', 'riel']) {
    check('pri-t', fondo, 'texto', 4.5);
  }

  // 3. pri sobre fondos (centro, panel, bg, riel) (iconos/bordes, umbral 3.0:1)
  for (const fondo of ['centro', 'panel', 'bg', 'riel']) {
    check('pri', fondo, 'icono/borde', 3.0);
  }

  // 4. sobre-pri sobre pri (texto sobre botón primario, umbral 4.5:1)
  check('sobre-pri', 'pri', 'texto', 4.5);

  // 5. atn, ok, rojo sobre panel y centro (estados / iconos / texto, umbral 3.0:1 mínimo)
  for (const fondo of ['centro', 'panel']) {
    for (const elem of ['atn', 'ok', 'rojo']) {
      check(elem, fondo, 'icono/borde', 3.0);
    }
  }

  return res;
}

function imprimirTabla() {
  console.log('='.repeat(80));
  console.log('REVISIÓN DE CONTRASTE WCAG 2.1 — PALETA MEDIANOCHE');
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
