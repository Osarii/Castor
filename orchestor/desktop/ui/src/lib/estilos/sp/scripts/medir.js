#!/usr/bin/env bun
/**
 * @fileoverview Script para medir de forma honesta y reproducible la comparación
 * de caracteres y tokens aproximados entre la especificación .sp, HTML/CSS a mano,
 * y el pack JSON equivalente.
 */

import { readFileSync } from 'node:fs';
import { resolve, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { CASTOR_MINIMAL } from '../../packs.js';

const __dirname = dirname(fileURLToPath(import.meta.url));

// 1. Especificación .sp de la página principal (ejemplo-1.sp)
const rutaEjemplo1 = resolve(__dirname, '../ejemplos/ejemplo-1.sp');
const specSp = readFileSync(rutaEjemplo1, 'utf-8').trim();

// 2. HTML/CSS manuscrito equivalente (calidad razonable, sin inflar, estéticamente idéntico)
const htmlCssManuscrito = `<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8"/>
  <meta name="viewport" content="width=device-width, initial-scale=1.0"/>
  <title>Castor Estudio</title>
  <style>
    body{margin:0;font-family:Inter,sans-serif;background:#fbfbfb;color:#111827}
    header{background:#fff;border-bottom:1px solid #e5e7eb;padding:12px 16px}
    .nav-in{max-width:1040px;margin:0 auto;display:flex;justify-content:space-between;align-items:center}
    .brand{font-weight:700;text-decoration:none;color:#111827}
    nav a{margin-left:16px;color:#6b7280;text-decoration:none;font-size:14px}
    .hero{padding:48px 16px;text-align:center;border-bottom:1px solid #e5e7eb}
    .hero h1{font-size:32px;margin:0 0 8px}
    .hero p{color:#6b7280;font-size:16px;max-width:600px;margin:0 auto 20px}
    .btn{display:inline-block;background:#18181b;color:#fff;padding:8px 16px;border-radius:6px;text-decoration:none;font-size:14px;border:none;cursor:pointer}
    .grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(260px,1fr));gap:16px;max-width:1040px;margin:0 auto;padding:32px 16px}
    .card{background:#fff;border:1px solid #e5e7eb;border-radius:6px;padding:16px}
    .card h3{margin:0 0 6px;font-size:16px}
    .card p{margin:0 0 10px;font-size:13px;color:#6b7280}
    .tag{font-size:11px;background:#f3f4f6;color:#2563eb;padding:2px 6px;border-radius:4px;font-family:monospace}
    form{max-width:480px;margin:0 auto 32px;background:#fff;border:1px solid #e5e7eb;border-radius:6px;padding:20px;display:flex;flex-direction:column;gap:12px}
    label{font-size:12px;font-weight:500}
    input,textarea{width:100%;padding:8px;border:1px solid #e5e7eb;border-radius:4px;box-sizing:border-box}
    footer{background:#fff;border-top:1px solid #e5e7eb;padding:16px;text-align:center;color:#6b7280;font-size:13px}
  </style>
</head>
<body>
  <header><div class="nav-in"><a href="#" class="brand">Castor Estudio</a><nav><a href="#inicio">Inicio</a><a href="#proyectos">Proyectos</a><a href="#contacto">Contacto</a></nav></div></header>
  <section class="hero"><h1>Diseño y Construcción</h1><p>Creamos productos digitales coherentes y medidos.</p><a href="#proyectos" class="btn">Ver proyectos</a></section>
  <div class="grid">
    <article class="card"><h3>Proyecto 1</h3><p>Solución de interfaz sobria y accesible.</p><span class="tag">2026</span></article>
    <article class="card"><h3>Proyecto 2</h3><p>Solución de interfaz sobria y accesible.</p><span class="tag">2026</span></article>
    <article class="card"><h3>Proyecto 3</h3><p>Solución de interfaz sobria y accesible.</p><span class="tag">2026</span></article>
  </div>
  <form><label>Nombre</label><input type="text" placeholder="Ana García"/><label>Mensaje</label><textarea rows="3" placeholder="Describe tu proyecto..."></textarea><button type="submit" class="btn">Contactar</button></form>
  <footer>© 2026 Castor Estilos · Demostración sin compras reales</footer>
</body>
</html>`;

// 3. Pack JSON equivalente
const packJsonStr = JSON.stringify(CASTOR_MINIMAL, null, 2);

// 4. Costo de una sola vez del pack .sp
const rutaPackSp = resolve(__dirname, '../packs/castor-minimal.sp');
const rutaCompSp = resolve(__dirname, '../componentes.sp');
const packSpTexto = readFileSync(rutaPackSp, 'utf-8');
const compSpTexto = readFileSync(rutaCompSp, 'utf-8');
const costoUnicoPack = packSpTexto.length + compSpTexto.length;

// Cálculo de tokens estimados (aproximación heurística: caracteres / 4)
const toTokens = (chars) => Math.round(chars / 4);

const carSp = specSp.length;
const tokSp = toTokens(carSp);

const carHtml = htmlCssManuscrito.length;
const tokHtml = toTokens(carHtml);

const carJson = packJsonStr.length;
const tokJson = toTokens(carJson);

const ahorroPorPagina = carHtml - carSp;
const paginasParaAmortizar = (costoUnicoPack / ahorroPorPagina).toFixed(1);

console.log('\n========================================================================');
console.log('MEDICIÓN HONESTA DE FORMATO .sp FRENTE A HTML/CSS Y PACK JSON');
console.log('========================================================================\n');

console.log('| Representación | Caracteres | Tokens aprox. (caracteres/4) |');
console.log('|---|---|---|');
console.log(`| Especificación \`.sp\` de la página | ${carSp.toLocaleString()} | ~${tokSp.toLocaleString()} |`);
console.log(`| HTML/CSS equivalente escrito a mano (completo, con su CSS) | ${carHtml.toLocaleString()} | ~${tokHtml.toLocaleString()} |`);
console.log(`| Pack JSON equivalente | ${carJson.toLocaleString()} | ~${tokJson.toLocaleString()} |`);

console.log('\n--- ANÁLISIS DE COSTO ÚNICO Y RETORNO DE INVERSIÓN ---');
console.log(`- Costo de una sola vez del Style Pack (.sp tokens + componentes compartidos):`);
console.log(`    ${costoUnicoPack.toLocaleString()} caracteres (~${toTokens(costoUnicoPack).toLocaleString()} tokens)`);
console.log(`- Ahorro neto por cada página generada:`);
console.log(`    ${ahorroPorPagina.toLocaleString()} caracteres (~${toTokens(ahorroPorPagina).toLocaleString()} tokens por página)`);
console.log(`- Reducción del tamaño de entrada por página:`);
console.log(`    ${Math.round((1 - carSp / carHtml) * 100)}% de reducción`);
console.log(`- Punto de amortización:`);
console.log(`    A partir de la ${Math.ceil(Number(paginasParaAmortizar))}ª página generada (${paginasParaAmortizar} páginas exactas),`);
console.log(`    la inversión inicial en el pack se recupera completamente y cada`);
console.log(`    página adicional ahorra más de ~${toTokens(ahorroPorPagina)} tokens al agente.\n`);
