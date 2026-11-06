#!/usr/bin/env node
// Resume la bitácora de Castor MCP de un run (llamadas.jsonl): llamadas por agente, % con resultado, errores registrados.
// Uso: node bin/castor-resumen.mjs <carpeta-del-run | llamadas.jsonl> [--json]
import { existsSync, readFileSync, statSync } from 'node:fs';
import { join } from 'node:path';

export function resumir(lineas) {
  const agentes = {};
  let invalidas = 0;
  for (const linea of lineas) {
    if (!linea.trim()) continue;
    let e; try { e = JSON.parse(linea); } catch { invalidas++; continue; }
    const a = agentes[e.agente || '(sin agente)'] ??= { busquedas: 0, con_resultado: 0, fallidas: 0, registrados: 0, latencias: [], consultas: [] };
    if (e.herramienta === 'buscar_error') {
      a.busquedas++; if (e.error) a.fallidas++; else if (e.resultados > 0) a.con_resultado++;
      a.latencias.push(e.latencia_ms ?? 0); a.consultas.push({ consulta: e.consulta, resultados: e.resultados, primero: e.fingerprints?.[0] ?? null, error: e.error ?? null });
    } else if (e.herramienta === 'registrar_error' && !e.error) a.registrados++;
  }
  const p = (xs, q) => { if (!xs.length) return null; const s = [...xs].sort((x, y) => x - y); return s[Math.min(s.length - 1, Math.floor(q * s.length))]; };
  const total = { busquedas: 0, con_resultado: 0, fallidas: 0, registrados: 0 };
  const porAgente = Object.fromEntries(Object.entries(agentes).map(([nombre, a]) => {
    for (const k of Object.keys(total)) total[k] += a[k];
    return [nombre, { busquedas: a.busquedas, con_resultado: a.con_resultado, pct_con_resultado: a.busquedas ? Math.round(100 * a.con_resultado / a.busquedas) : null,
      fallidas: a.fallidas, registrados: a.registrados, latencia_p50_ms: p(a.latencias, 0.5), latencia_p95_ms: p(a.latencias, 0.95), consultas: a.consultas }];
  }));
  return { total: { ...total, pct_con_resultado: total.busquedas ? Math.round(100 * total.con_resultado / total.busquedas) : null }, por_agente: porAgente, lineas_invalidas: invalidas };
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const destino = process.argv[2];
  if (!destino) { console.error('Uso: node bin/castor-resumen.mjs <carpeta-del-run | llamadas.jsonl> [--json]'); process.exit(2); }
  const ruta = existsSync(destino) && statSync(destino).isDirectory() ? join(destino, 'llamadas.jsonl') : destino;
  const r = resumir(existsSync(ruta) ? readFileSync(ruta, 'utf8').split('\n') : []);
  if (process.argv.includes('--json')) { console.log(JSON.stringify(r, null, 2)); process.exit(0); }
  console.log(`Bitácora: ${ruta}${existsSync(ruta) ? '' : ' (no existe: ningún agente llamó a Castor)'}`);
  console.log(`Total: ${r.total.busquedas} búsquedas, ${r.total.con_resultado} con resultado (${r.total.pct_con_resultado ?? '—'} %), ${r.total.fallidas} fallidas, ${r.total.registrados} errores registrados.`);
  for (const [agente, a] of Object.entries(r.por_agente)) {
    console.log(`\n${agente}: ${a.busquedas} búsquedas, ${a.pct_con_resultado ?? '—'} % con resultado, ${a.fallidas} fallidas, ${a.registrados} registrados, p50 ${a.latencia_p50_ms ?? '—'} ms, p95 ${a.latencia_p95_ms ?? '—'} ms`);
    for (const c of a.consultas) console.log(`  - ${c.error ? 'ERROR' : `${c.resultados} res.`}${c.primero ? ` (1.º ${c.primero.slice(0, 12)})` : ''}: ${String(c.consulta).slice(0, 120)}`);
  }
  if (r.lineas_invalidas) console.log(`\n${r.lineas_invalidas} líneas inválidas ignoradas.`);
}
