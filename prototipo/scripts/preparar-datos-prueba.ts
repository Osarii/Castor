import { existsSync, mkdirSync, realpathSync, rmSync, statSync } from 'node:fs';
import { homedir } from 'node:os';
import { basename, dirname, join, resolve } from 'node:path';
import { pathToFileURL } from 'node:url';
import type { ImportacionProyecto, ResultadoImportacion } from '../src/lib/modulos/importacion/importacionModelo';

const usuario = 'quimera-prueba-ui';
const origen = join(homedir(), 'Library/Application Support/cr.castor.fde');
const webkit = join(homedir(), 'Library/WebKit/cr.castor.fde/WebsiteData/Default');
const claveContextos = 'castor:chats-contexto:v1';
type Registro = Extract<ResultadoImportacion, { estado: 'importado' }>['proyecto'];
type Contexto = {
  repo: string;
  base_commit: string;
  archivos_codigo: string[];
  archivos_pruebas: string[];
  importacion?: ImportacionProyecto;
};

function ejecutar(comando: string, argumentos: string[]) {
  const resultado = Bun.spawnSync([comando, ...argumentos], { stdout: 'pipe', stderr: 'pipe' });
  if (!resultado.success) throw new Error(`${comando}: ${resultado.stderr.toString().trim()}`);
  return resultado.stdout.toString();
}

function huella(ruta: string) {
  return [ruta, ruta + '-wal'].map(archivo => {
    const stat = statSync(archivo, { bigint: true, throwIfNoEntry: false });
    return stat ? `${stat.ino}/${stat.size}/${stat.mtimeNs}/${stat.ctimeNs}` : '';
  }).join(':');
}

function leerSqlite(ruta: string, consulta: string) {
  // immutable evita abrir el SHM para escritura. SQLite lee también el WAL, si existe.
  // Verificamos que la base y el WAL sigan siendo los mismos durante la lectura.
  const antes = huella(ruta);
  const salida = ejecutar('sqlite3', [
    '-bail', '-readonly', '-json', pathToFileURL(ruta).href + '?immutable=1', consulta,
  ]);
  if (huella(ruta) !== antes) {
    throw new Error(`La base cambió mientras se copiaba (${basename(ruta)}). Vuelve a intentar.`);
  }
  return salida;
}

function leerWebKit() {
  const valores: Record<string, string> = {};
  if (!existsSync(webkit)) return valores;
  const decodificar = new TextDecoder('utf-16le', { fatal: true });
  for (const archivo of new Bun.Glob('*/*/LocalStorage/localstorage.sqlite3').scanSync({ cwd: webkit })) {
    const salida = leerSqlite(join(webkit, archivo), `
      SELECT key, hex(value) AS valor FROM ItemTable
      WHERE key IN ('castor:tareas-ui:v1', 'castor:recorrido-visto', 'castor:chats:v1',
                    'castor:chats:indice:v2', 'castor:chats-contexto:v1')
         OR key GLOB 'castor:chats:v2:*'
    `);
    for (const { key, valor } of JSON.parse(salida || '[]') as { key: string; valor: string }[]) {
      if (Object.hasOwn(valores, key)) throw new Error('Hay claves de Quimera en varios orígenes de WebKit.');
      valores[key] = decodificar.decode(Buffer.from(valor, 'hex'));
    }
  }
  return valores;
}

async function registrarImportaciones(datos: string, valores: Record<string, string>) {
  const base = join(datos, 'fiber/live-projects/importados');
  if (!existsSync(base)) return 0;
  const contextos: Record<string, Contexto> = JSON.parse(valores[claveContextos] ?? '{}');
  const filas = leerSqlite(join(datos, 'castor.db'), 'SELECT id, datos_json FROM proyectos');
  const registrados = (JSON.parse(filas || '[]') as { id: string; datos_json: string }[])
    .map(({ id, datos_json }) => ({ id, repo: JSON.parse(datos_json).repo }));
  let cantidad = 0;
  for (const archivo of new Bun.Glob('*/importacion.json').scanSync({ cwd: base })) {
    const ruta = join(base, archivo);
    const repo = join(dirname(ruta), 'repo');
    if (!existsSync(repo) || !statSync(repo).isDirectory()) continue;
    const registro = await Bun.file(ruta).json() as Registro;
    const idServidor = registrados.find(fila => fila.repo === registro.repo_root)?.id;
    const previo = Object.entries(contextos).find(([, contexto]) =>
      contexto.importacion?.id === registro.id || contexto.repo === registro.repo_root);
    const id = idServidor ?? previo?.[0] ?? `proy-importado-${registro.id}`;
    const contexto = contextos[id] ?? previo?.[1];
    const guardado = contexto?.importacion;
    const { label, repo_root, ...importacion } = registro;
    await Bun.write(ruta, JSON.stringify({ ...registro, repo_root: repo }));
    contextos[id] = {
      ...contexto,
      repo,
      base_commit: contexto?.base_commit || registro.head,
      archivos_codigo: contexto?.archivos_codigo ?? [],
      archivos_pruebas: contexto?.archivos_pruebas ?? [],
      importacion: {
        ...importacion,
        ...guardado,
        nombre: label,
        repo,
        estado: guardado?.estado === 'aceptado' ? 'aceptado' :
          existsSync(join(dirname(repo), 'informe.json')) ? 'listo' : 'pendiente',
        error: undefined,
        propietarioLocal: idServidor ? undefined : usuario,
      },
    };
    cantidad++;
  }
  if (cantidad) valores[claveContextos] = JSON.stringify(contextos);
  return cantidad;
}

async function preparar(destino: string) {
  const datos = join(realpathSync(dirname(resolve(destino))), basename(resolve(destino)));
  const baseReal = realpathSync(origen);
  const webkitReal = realpathSync(join(homedir(), 'Library/WebKit'));
  if ([baseReal, webkitReal].some(real => datos === real || datos.startsWith(real + '/'))) {
    throw new Error('Usa una carpeta nueva fuera de los datos de Quimera y de WebKit.');
  }
  mkdirSync(datos, { mode: 0o700 });
  try {
    const respaldo = join(datos, 'castor.db');
    if (/[\x00-\x1f\x7f]/.test(respaldo)) throw new Error('La ruta debe estar en una sola línea.');
    leerSqlite(join(baseReal, 'castor.db'), `.backup ${JSON.stringify(respaldo)}`);
    for (const carpeta of ['fiber', 'design-mode', 'biblioteca']) {
      const fuente = join(baseReal, carpeta);
      if (!existsSync(fuente)) continue;
      ejecutar('rsync', [
        '-rpt', '--exclude=fases-worktrees', '--exclude=locks-misiones',
        '--exclude=objetivos.worker.lock.guard', '--exclude=cuentas-codex',
        fuente + '/', join(datos, carpeta) + '/',
      ]);
    }
    const valores = leerWebKit();
    const cantidad = await registrarImportaciones(datos, valores);
    mkdirSync(join(datos, 'webview'), { mode: 0o700 });
    await Bun.write(join(datos, 'webview/localstorage.json'), JSON.stringify(valores));
    console.log(`Copia lista en ${datos} (${Object.keys(valores).length} claves de interfaz, ${cantidad} importaciones).`);
  } catch (error) {
    rmSync(datos, { recursive: true });
    throw error;
  }
}

const destino = process.argv[2] ?? process.env.CASTOR_DATA_DIR;
if (process.platform !== 'darwin' || !destino || process.argv.length > 3) {
  throw new Error('En macOS, usa bun scripts/preparar-datos-prueba.ts /ruta/a/carpeta-nueva');
}
await preparar(destino);
