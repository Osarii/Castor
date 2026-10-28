import { createHash } from 'node:crypto';
import { canonicalJson } from '../src/contracts.mjs';
import { validPhasedPath } from './mission-orchestration.mjs';
import { resolverDependencias } from '../catalog/instalar.mjs';

const hash = value => createHash('sha256').update(value).digest('hex');
const fail = detail => { const error = new Error('MODULE_CATALOG_INVALID'); error.detail = detail; throw error; };
const exact = (value, keys) => value && typeof value === 'object' && !Array.isArray(value) && Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
const ID = /^[a-z][a-z0-9-]{1,40}$/;
const FIELDS = ['schema', 'id', 'version', 'titulo', 'descripcion', 'dependencias', 'etiquetas', 'ideas_pdf', 'tablas', 'rutas_api', 'paginas', 'roles', 'puntos_de_ajuste'];

function validateFicha(ficha, id, ids) {
  if (!exact(ficha, [...FIELDS, ...(Object.hasOwn(ficha ?? {}, 'datos_demo') ? ['datos_demo'] : [])]) || ficha.schema !== 'castor.modulo/v1' || ficha.id !== id || !ID.test(id)) fail({ reason: 'FICHA', id });
  for (const [key, limit] of [['version', 32], ['titulo', 100], ['descripcion', 500]]) if (typeof ficha[key] !== 'string' || !ficha[key].trim() || ficha[key].length > limit) fail({ reason: 'TEXT', id, field: key });
  for (const key of ['dependencias', 'etiquetas', 'tablas', 'rutas_api', 'paginas', 'roles', 'puntos_de_ajuste']) {
    if (!Array.isArray(ficha[key]) || ficha[key].length > 30 || ficha[key].some(value => typeof value !== 'string' || !value.trim() || value.length > 240)) fail({ reason: 'ARRAY', id, field: key });
  }
  if (!Array.isArray(ficha.ideas_pdf) || ficha.ideas_pdf.length > 30 || ficha.ideas_pdf.some(value => !Number.isInteger(value) || value < 1 || value > 100)) fail({ reason: 'IDEAS_PDF', id });
  if (ficha.datos_demo !== undefined && (typeof ficha.datos_demo !== 'string' || ficha.datos_demo.length > 300)) fail({ reason: 'TEXT', id, field: 'datos_demo' });
  if (ficha.dependencias.some(dep => !ids.has(dep))) fail({ reason: 'DEPENDENCY_UNKNOWN', id, dependencies: ficha.dependencias.filter(dep => !ids.has(dep)) });
  return ficha;
}

/** Reads only blobs pinned by runtimeIdentity.head; the disposable project never supplies catalog code. */
export function readRuntimeCatalog(git, head, allowedPrefixes, catalogRoot = 'orchestor/catalog/modulos') {
  const entries = git.run(['ls-tree', '-r', '-z', head, '--', catalogRoot]).split('\0').filter(Boolean).map(line => {
    const match = /^(\d{6}) (blob|commit) ([0-9a-f]{40})\t(.+)$/.exec(line);
    if (!match) fail({ reason: 'TREE_ENTRY' });
    return { mode: match[1], type: match[2], sha: match[3], path: match[4] };
  });
  const byManifest = new Map();
  for (const entry of entries) {
    const match = new RegExp(`^${catalogRoot.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}\/([a-z][a-z0-9-]{1,40})\/(modulo\\.json|archivos\\/(.+))$`).exec(entry.path);
    if (!match) continue;
    if (entry.type !== 'blob' || !['100644', '100755'].includes(entry.mode)) fail({ reason: 'NON_REGULAR_FILE', path: entry.path });
    const content = git.run(['show', `${head}:${entry.path}`], { encoding: 'buffer' });
    if (content.length > (match[2] === 'modulo.json' ? 16_384 : 1_048_576)) fail({ reason: 'FILE_TOO_LARGE', path: entry.path });
    const module = byManifest.get(match[1]) ?? { id: match[1], files: [] };
    if (match[2] === 'modulo.json') {
      let ficha; try { ficha = JSON.parse(content.toString('utf8')); } catch { fail({ reason: 'FICHA_JSON', path: entry.path }); }
      module.ficha = ficha; module.fichaSha256 = hash(content);
    } else {
      const destination = match[3];
      if (destination.split('/').some(part => !part || part === '.' || part === '..')) fail({ reason: 'PATH_NOT_ALLOWED', path: destination });
      module.files.push({ path: destination, content, sha256: hash(content) });
    }
    byManifest.set(match[1], module);
  }
  const modules = [...byManifest.values()].sort((a, b) => a.id.localeCompare(b.id));
  const ids = new Set(modules.map(module => module.id));
  for (const module of modules) {
    if (!module.ficha) fail({ reason: 'FICHA_MISSING', id: module.id });
    validateFicha(module.ficha, module.id, ids);
    module.files.sort((a, b) => a.path.localeCompare(b.path));
    if (!module.files.length || module.files.reduce((sum, file) => sum + file.content.length, 0) > 8_388_608) fail({ reason: 'MODULE_SIZE', id: module.id });
  }
  try { resolverDependencias(modules.map(module => ({ ...module.ficha, files: module.files })), modules.map(module => module.id)); }
  catch (error) { fail({ reason: 'DEPENDENCY_GRAPH', message: error.message }); }
  const catalog_sha256 = hash(canonicalJson(modules.map(module => ({ id: module.id, ficha: module.fichaSha256, files: module.files.map(({ path, sha256 }) => ({ path, sha256 })) }))));
  const available = new Set(modules.filter(module => module.files.every(file => validPhasedPath(file.path, allowedPrefixes))).map(module => module.id));
  let changed;
  do { changed = false; for (const module of modules) if (available.has(module.id) && module.ficha.dependencias.some(id => !available.has(id))) { available.delete(module.id); changed = true; } } while (changed);
  return Object.freeze({ modules: Object.freeze(modules.filter(module => available.has(module.id)).map(module => Object.freeze({ ...module, ficha: Object.freeze(module.ficha), files: Object.freeze(module.files) }))), catalog_sha256 });
}

export function resolveModuleSelection(catalog, requested) {
  if (!Array.isArray(requested) || requested.length > 12 || new Set(requested).size !== requested.length) fail({ reason: 'MODULE_SELECTION' });
  let resolved;
  try { resolved = resolverDependencias(catalog.modules.map(module => ({ ...module.ficha, files: module.files })), requested); }
  catch (error) { fail({ reason: 'MODULE_SELECTION', message: error.message }); }
  return resolved.map(module => module.id);
}

export const modulePromptLines = catalog => catalog.modules.map(({ ficha }) =>
  `- ${ficha.id}: ${ficha.titulo} — ${ficha.descripcion}; deps=${(ficha.dependencias ?? []).join(',') || 'ninguna'}; tablas=${ficha.tablas.join(',')}; API=${ficha.rutas_api.join(',')}; páginas=${ficha.paginas.join(',')}; ajustes=${ficha.puntos_de_ajuste.join('; ')}`);
