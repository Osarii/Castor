import { mkdtempSync, mkdirSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { entorno } from '../entorno';

interface Caso {
  criterio: string;
  causa: string | null;
  base: Record<string, string>;
  cambio: Record<string, string>;
}

const modo = Bun.argv[2];
if (modo !== '--simulado' && modo !== '--real') {
  throw new Error('Indica --simulado o --real.');
}
console.error(JSON.stringify(entorno(), null, 2));
const raiz = 'scripts/banco/auditor/casos';
const cargo = ['cargo', 'test', '--manifest-path', 'fiber-rs/Cargo.toml', '--offline', '--lib',
  'proveedor_real::tests::banco_auditor::correr_caso'];

function comando(args: string[], cwd = process.cwd(), env = process.env) {
  const salida = Bun.spawnSync(args, { cwd, env, stdout: 'pipe', stderr: 'pipe' });
  const stdout = salida.stdout.toString();
  if (!salida.success) throw new Error(`${args.join(' ')}\n${stdout}${salida.stderr.toString()}`);
  return stdout;
}

function escribir(repo: string, archivos: Record<string, string>) {
  for (const [ruta, contenido] of Object.entries(archivos)) {
    if (!/^(?:src\/)?[\w.-]+\.(?:js|mjs)$/.test(ruta)) throw new Error('Ruta de caso inválida');
    const archivo = join(repo, ruta);
    mkdirSync(dirname(archivo), { recursive: true });
    writeFileSync(archivo, contenido);
  }
}

comando([...cargo, '--no-run']);
const casos = readdirSync(raiz, { withFileTypes: true }).filter(e => e.isDirectory()).map(e => e.name).sort();
for (const id of casos) {
  const caso: Caso = await Bun.file(join(raiz, id, 'caso.json')).json();
  const tmp = mkdtempSync(join(tmpdir(), 'quimera-banco-auditor-'));
  try {
    const repo = join(tmp, 'repo');
    mkdirSync(repo);
    const git = (...args: string[]) => comando(['git', '-c', 'core.hooksPath=/dev/null',
      '-c', 'commit.gpgsign=false', '-c', 'user.name=Banco Quimera', '-c', 'user.email=banco@invalid', ...args], repo);
    git('init', '--quiet');
    escribir(repo, caso.base);
    comando(['bun', 'prueba.mjs'], repo);
    git('add', '-A');
    git('commit', '--quiet', '-m', 'Base del caso');
    escribir(repo, caso.cambio);
    const pruebas = ['prueba.mjs', ...Object.keys(caso.cambio).filter(r => r === 'prueba-nueva.mjs')];
    const salida_pruebas = pruebas.map(prueba => `${comando(['bun', prueba], repo)}${prueba} terminó correctamente`).join('\n');
    const revisados = Object.keys(caso.cambio);
    const simulado = modo === '--simulado' ? {
      verdict: caso.causa ? 'REPAIR' : 'PASS',
      reviewed_files: revisados,
      findings: caso.causa ? [{ file: revisados[0], message: caso.causa, severity: 'high' }] : []
    } : null;
    const entrada = join(tmp, 'entrada.json');
    writeFileSync(entrada, JSON.stringify({
      repo, criterio: caso.criterio, alcance: revisados, salida_pruebas,
      simulado
    }), { mode: 0o600 });
    const salida = comando([...cargo, '--', '--ignored', '--exact', '--nocapture'], process.cwd(),
      { ...process.env, BANCO_ENTRADA_AUDITOR: entrada });
    const linea = salida.split('\n').find(fila => fila.startsWith('BANCO_AUDITOR '));
    if (!linea) throw new Error(`Fiber no devolvió veredicto para ${id}`);
    const captura = JSON.parse(linea.slice('BANCO_AUDITOR '.length));
    if (simulado && captura.resultado?.veredicto !== simulado.verdict) {
      throw new Error(`El arnés no reprodujo el veredicto de ${id}: ${JSON.stringify(captura)}`);
    }
    console.log(JSON.stringify({ id, error_sembrado: caso.causa !== null, causa_esperada: caso.causa, ...captura }));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
}
