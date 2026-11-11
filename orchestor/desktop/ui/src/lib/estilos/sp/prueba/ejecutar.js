import { mkdir, mkdtemp, readFile, writeFile, appendFile } from 'node:fs/promises';
import { readFileSync } from 'node:fs';
import { tmpdir, homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { spawn } from 'node:child_process';
import { CASTOR_MINIMAL } from '../../packs.js';
import { generarPromptEstilo } from '../../prompt.js';
import { validarCssVisual } from '../../validador.js';
import { compilarPagina } from '../compilar.js';
import { PAGINAS } from './paginas.js';
import { resumir } from './resumir.js';

const MODELO = readFileSync(join(homedir(), '.codex/config.toml'), 'utf8').match(/^model\s*=\s*"([^"]+)"/m)?.[1];
if (!MODELO) throw new Error('No se encontró el modelo por defecto en ~/.codex/config.toml');

export function guiaProsa(pack) {
  const { tokens, reglas } = pack;
  return `Estilo ${pack.nombre}. Colores permitidos: ${tokens.colores.permitidos.join(', ')}. Fuentes permitidas: ${tokens.fuentes.permitidas.join(', ')}. Espaciado: ${tokens.espaciado.join(', ')}px. Radios: ${tokens.radios.join(', ')}px. Ancho máximo: ${tokens.ancho_maximo}px. Reglas: ${reglas.verificables.join(' ')} Evitar: ${reglas.evitar.join(' ')}`;
}

export function montar(condicion, pagina) {
  const guia = condicion === 'A' ? generarPromptEstilo(CASTOR_MINIMAL) : condicion === 'B' ? guiaProsa(CASTOR_MINIMAL) : JSON.stringify(CASTOR_MINIMAL);
  const archivo = condicion === 'A' ? 'pagina.sp' : 'index.html';
  return { archivo, prompt: `${guia}\n\nTAREA: ${PAGINAS[pagina]}\nEscribe únicamente ${archivo} en el directorio actual. ${condicion === 'A' ? 'Especificación .sp: una invocación por línea; para bloques ausentes puedes usar raw { HTML }. En esta prueba raw está activado. Asegura que todos los textos y campos pedidos aparezcan.' : 'Incluye CSS en una etiqueta <style>; cumple los tokens y textos exactamente.'} No uses red ni archivos externos. No expliques la respuesta.` };
}

export function verificar(condicion, contenido) {
  if (!contenido?.trim()) throw new Error('Archivo de salida vacío');
  const compilado = condicion === 'A' ? compilarPagina(contenido, { packPredeterminado: CASTOR_MINIMAL.id, permitirRaw: true }) : null;
  const final = compilado ? compilado.documentoCompleto : contenido;
  const css = compilado ? compilado.css : (contenido.match(/<style[^>]*>([\s\S]*?)<\/style>/i)?.[1] || '');
  if (!css.trim()) throw new Error('No hay CSS para validar');
  const validacion = validarCssVisual(css, CASTOR_MINIMAL);
  if (!validacion.cumple) throw new Error(validacion.incumplimientos.join('\n'));
  return final;
}

function ejecutarCodex(carpeta, prompt) {
  return new Promise((resolve, reject) => {
    const proc = spawn('codex', ['exec', '--json', '--ephemeral', '--skip-git-repo-check', '-C', carpeta, '-m', MODELO, '-s', 'workspace-write', prompt], { env: process.env, stdio: ['ignore', 'pipe', 'pipe'] });
    let salida = '', error = '';
    proc.stdout.on('data', d => salida += d);
    proc.stderr.on('data', d => error += d);
    proc.on('error', reject);
    proc.on('close', codigo => codigo === 0 ? resolve(salida) : reject(new Error(`codex salió ${codigo}: ${error.slice(0, 600)}`)));
  });
}

export function usoEventos(jsonl) {
  let entrada = 0, cache = 0, salida = 0, modelo = null, texto = '';
  for (const linea of jsonl.split('\n').filter(Boolean)) {
    const evento = JSON.parse(linea);
    if (evento.type === 'thread.started') modelo = evento.model || modelo;
    if (evento.type === 'turn.completed') {
      const u = evento.usage || {};
      entrada += u.input_tokens || 0;
      cache += u.cached_input_tokens || 0;
      salida += u.output_tokens || 0;
    }
    if (evento.type === 'item.completed' && evento.item?.type === 'agent_message') texto += evento.item.text || '';
  }
  return { entrada, cache, salida, modelo, texto };
}

export async function ejecutar({ dryRun = false, solo, destino } = {}) {
  if (solo && !PAGINAS[solo]) throw new Error(`Página desconocida: ${solo}`);
  const base = await mkdtemp(join(tmpdir(), 'sp-prueba-'));
  const archivoResultados = destino || join(base, 'resultados.jsonl');
  await mkdir(resolve(archivoResultados, '..'), { recursive: true });
  let entradaAcumulada = 0, corridas = 0;
  for (const pagina of Object.keys(PAGINAS).filter(p => !solo || p === solo)) for (const condicion of ['A', 'B', 'C']) for (const repeticion of [1, 2]) {
    const carpeta = join(base, `${pagina}-${condicion}-${repeticion}`);
    await mkdir(carpeta);
    const montaje = montar(condicion, pagina);
    await writeFile(join(carpeta, 'instrucciones.txt'), montaje.prompt);
    if (dryRun) { if (!montaje.prompt.includes(PAGINAS[pagina]) || !montaje.archivo) throw new Error('Montaje inválido'); continue; }
    const inicio = performance.now();
    let entrada = 0, cache = 0, salida = 0, caracteresSalida = 0, final = '', intentos = 0, cumple = false, raw = 0, modelo = MODELO, error = '';
    for (let intento = 1; intento <= 3; intento++) {
      intentos = intento;
      const prompt = intento === 1 ? montaje.prompt : `${montaje.prompt}\n\nEl intento anterior falló: ${error}. Corrige ${montaje.archivo}.`;
      try {
        const eventos = usoEventos(await ejecutarCodex(carpeta, prompt));
        entrada += eventos.entrada; entradaAcumulada += eventos.entrada - eventos.cache; cache += eventos.cache; salida += eventos.salida; modelo ||= eventos.modelo;
        const contenido = await readFile(join(carpeta, montaje.archivo), 'utf8');
        caracteresSalida = contenido.length;
        raw = condicion === 'A' ? (contenido.match(/\braw\s*\{/g) || []).length : 0;
        final = verificar(condicion, contenido);
        cumple = true; break;
      } catch (e) { error = String(e.message).slice(0, 1000); }
      if (entradaAcumulada > 1_500_000) break;
    }
    corridas++;
    const fila = { condicion, pagina, repeticion, modelo, intentos: cumple ? intentos : 'no cumplió', entrada, cache, salida, caracteresSalida, caracteresFinal: final.length, segundos: Math.round((performance.now() - inicio) / 100) / 10, raw, cumple, error: cumple ? undefined : error };
    await appendFile(archivoResultados, JSON.stringify(fila) + '\n');
    console.log(JSON.stringify(fila));
    if (entradaAcumulada > 1_500_000) { console.log('Presupuesto de entrada alcanzado'); return { archivoResultados, corridas, entradaAcumulada }; }
  }
  if (!dryRun) console.log(resumir((await readFile(archivoResultados, 'utf8')).trim().split('\n').map(JSON.parse)));
  return { archivoResultados, corridas, entradaAcumulada, base };
}

if (import.meta.main) {
  const args = process.argv.slice(2);
  ejecutar({ dryRun: args.includes('--dry-run'), solo: args[args.indexOf('--solo') + 1] && args.includes('--solo') ? args[args.indexOf('--solo') + 1] : undefined, destino: process.env.SP_PRUEBA_RESULTADOS }).then(console.log).catch(e => { console.error(e); process.exitCode = 1; });
}
