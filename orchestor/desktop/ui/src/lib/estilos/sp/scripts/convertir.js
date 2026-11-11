#!/usr/bin/env bun
/**
 * @fileoverview Script para convertir los Style Packs JSON oficiales (packs.js)
 * a archivos compactos en formato .sp bajo src/lib/estilos/sp/packs/.
 */

import { writeFileSync, mkdirSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { STYLE_PACKS_CASTOR } from '../../packs.js';
import { convertirPackJsonASp } from '../convertidor.js';

const __dirname = dirname(fileURLToPath(import.meta.url));
const packsDir = resolve(__dirname, '../packs');

mkdirSync(packsDir, { recursive: true });

console.log('Conversión de Style Packs a formato .sp:');

for (const pack of STYLE_PACKS_CASTOR) {
  const contenidoSp = convertirPackJsonASp(pack);
  const destino = resolve(packsDir, `${pack.id}.sp`);
  writeFileSync(destino, contenidoSp, 'utf-8');
  console.log(`  ✓ ${pack.id} -> ${destino}`);
}

console.log('\nConversión finalizada con éxito.');
