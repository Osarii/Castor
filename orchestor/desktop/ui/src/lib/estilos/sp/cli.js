#!/usr/bin/env bun
/**
 * @fileoverview CLI del compilador determinista .sp.
 * Uso: bun run sp:compilar <archivo.sp> [--pack <id>] [--out <directorio>]
 */

import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { compilarPagina } from './compilar.js';
import { parseSp } from './parser.js';

const args = process.argv.slice(2);

if (args.length === 0 || args.includes('-h') || args.includes('--help')) {
  console.log(`
Compilador determinista Castor .sp
Uso:
  bun run sp:compilar <archivo.sp> [opciones]

Opciones:
  --pack <id|archivo.sp>   Forzar Style Pack (ej. castor-minimal, castor-aurea, castor-monolito)
  --permitir-raw Activa bloques raw de la página
  --out <dir>   Directorio de salida (por omisión: dist-sp/)
  --help, -h    Mostrar esta ayuda
`);
  process.exit(0);
}

let rutaEntrada = null;
let packOverride = null;
let outDir = 'dist-sp';

for (let i = 0; i < args.length; i++) {
  const arg = args[i];
  if (arg === '--pack' && i + 1 < args.length) {
    packOverride = args[++i];
  } else if (arg === '--out' && i + 1 < args.length) {
    outDir = args[++i];
  } else if (!arg.startsWith('-') && !rutaEntrada) {
    rutaEntrada = arg;
  }
}

if (!rutaEntrada) {
  console.error('Error: Debe especificar un archivo de entrada .sp.');
  process.exit(1);
}

try {
  const rutaAbsoluta = resolve(process.cwd(), rutaEntrada);
  const contenido = readFileSync(rutaAbsoluta, 'utf-8');

  const resultado = compilarPagina(contenido, {
    packPredeterminado: packOverride?.endsWith('.sp') ? undefined : packOverride,
    packAst: packOverride?.endsWith('.sp') ? parseSp(readFileSync(resolve(process.cwd(), packOverride), 'utf-8')) : undefined,
    permitirRaw: args.includes('--permitir-raw'),
  });

  const outAbs = resolve(process.cwd(), outDir);
  mkdirSync(outAbs, { recursive: true });

  const rutaHtml = resolve(outAbs, 'index.html');
  const rutaTokens = resolve(outAbs, 'tokens.css');

  writeFileSync(rutaHtml, resultado.documentoCompleto, 'utf-8');
  writeFileSync(rutaTokens, resultado.tokensCss, 'utf-8');

  console.log(`Compilación exitosa (.sp -> HTML/CSS):`);
  console.log(`  Pack utilizado: ${resultado.packId} v${resultado.versionPack} #${resultado.hashPack}`);
  console.log(`  HTML:           ${rutaHtml} (${resultado.documentoCompleto.length} caracteres)`);
  console.log(`  Tokens CSS:     ${rutaTokens} (${resultado.tokensCss.length} caracteres)`);
} catch (err) {
  console.error(`\nError de compilación: ${err.message}`);
  process.exit(1);
}
