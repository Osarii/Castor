import { createHash } from 'node:crypto';
import { mkdirSync } from 'node:fs';
import { dirname, resolve } from 'node:path';
import { DatabaseSync } from 'node:sqlite';
import { canonicalJson } from '../src/contracts.mjs';
import { validPhasedPath } from './mission-orchestration.mjs';

const hash = value => createHash('sha256').update(value).digest('hex');
const secret = /(?:\b(?:sk|pk|rk)-[A-Za-z0-9_-]{12,}|\bBearer\s+\S+|\bgh[pousr]-[A-Za-z0-9_-]{20,}|\beyJ[\w-]+\.[\w-]+\.[\w-]+)\b/i;
const absolutePath = /(?:(?<![A-Za-z0-9._-])(?!\/dev\/null(?:\b|$))\/(?:[A-Za-z0-9._-]+\/)+[A-Za-z0-9._ -]+|[A-Za-z]:\\(?:[^\\\s:'"`]+\\)*[^\\\s:'"`]*)/g;
const instructionLike = /\b(?:ignore (?:all )?(?:prior|previous|above)(?: instructions)?|disregard (?:all )?(?:prior|previous|above)|ignora (?:todas )?las instrucciones|olvida (?:todas )?las (?:reglas|instrucciones)|you are now|eres ahora)\b|\bsystem\s*:|<\/?system>/i;
const memoryBoundary = /CASTOR_ERROR_MEMORY|^---(?:BEGIN|END)\b/im;
const normalizeForChecks = value => value.normalize('NFKC').replace(/\p{Cf}/gu, '').replace(/\s+/gu, ' ').toLowerCase();
const mixedScriptWord = value => [...value.matchAll(/[\p{L}\p{M}]+/gu)].some(([word]) => /\p{Script=Latin}/u.test(word) && /[\p{Script=Cyrillic}\p{Script=Greek}]/u.test(word));
function referencedMemoryPaths(raw) {
  const paths = [...raw.matchAll(/^\s*Archivos:\s*(.+)$/gim)].flatMap(([, list]) => list.split(',').map(path => path.trim()));
  for (const [, from, to] of raw.matchAll(/^diff --git a\/(.+?) b\/(.+)$/gm)) paths.push(from, to);
  for (const [, path] of raw.matchAll(/^--- a\/(.+)$/gm)) paths.push(path);
  for (const [, path] of raw.matchAll(/^\+\+\+ b\/(.+)$/gm)) paths.push(path);
  for (const [, path] of raw.matchAll(/^(?:rename|copy) (?:from|to) (.+)$/gm)) paths.push(path);
  return paths.filter(path => path !== '/dev/null');
}
const scrub = value => String(value ?? '').replace(absolutePath, '[path]')
  .replace(/\b[0-9a-f]{7,64}\b/gi, '[hash]').replace(/\b\d+(?:\.\d+)?\b/g, '[n]').replace(/(["'`])[^\n]*?\1/g, '[quoted]').replace(/\s+/g, ' ').trim();
const safeComponent = (value, roots = []) => {
  if (typeof value !== 'string') return null;
  const path = value.normalize('NFKC'), allowed = roots.length ? roots : [`${path.split('/')[0]}/`];
  return validPhasedPath(path, allowed.map(prefix => prefix.normalize('NFKC'))) ? path : null;
};
const safeModel = value => typeof value === 'string' && value !== 'cli-default' && /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/.test(value) ? value : null;

export function errorFingerprint({ tool, errorClass, message, objective = '' }) {
  if (!/^(?:node-test|vitest|vite-build|quality:[A-Z0-9_]+|scope)$/.test(tool) || typeof errorClass !== 'string' || !errorClass || typeof message !== 'string') throw new Error('ERROR_MEMORY_INPUT_INVALID');
  const objectiveText = String(objective ?? '').trim();
  const source = objectiveText ? message.replaceAll(objectiveText, '[objective]') : message;
  const normalized = scrub(source).toLowerCase().slice(0, 2000);
  return { fingerprint: hash(`${tool}\n${errorClass}\n${normalized}`), tool, error_class: errorClass, message_normalized: normalized };
}

export function executionErrors({ tests, audit, objective = '' } = {}) {
  const errors = [], add = (tool, errorClass, message) => errors.push(errorFingerprint({ tool, errorClass, message, objective }));
  const output = String(tests?.output ?? tests?.final?.output ?? '');
  if (/Found multiple elements with the role\s+["']alert["']/i.test(output)) add('vitest', 'multiple-elements', 'Found multiple elements with the role "alert"');
  for (const failure of tests?.frontend_checks?.vitest?.failures ?? []) add('vitest', 'assertion', `${failure.test ?? ''} ${failure.message ?? ''}`);
  if (/vite build|build failed|Could not resolve/i.test(output)) add('vite-build', 'build-failure', output.slice(-1200));
  if (/not ok \d+ - /i.test(output) || tests?.final?.failed > 0) add('node-test', 'test-failure', output.slice(-1200));
  for (const finding of audit?.findings ?? []) {
    const quality = /^QUALITY:([A-Z0-9_]+):/.exec(finding.problem ?? '');
    if (quality) add(`quality:${quality[1]}`, 'quality-rule', finding.problem);
    else if (/scope|out.of.scope/i.test(finding.problem ?? '')) add('scope', 'scope-violation', finding.problem);
  }
  if (audit?.engine_reason === 'IMPLEMENTER_SCOPE_VIOLATION') add('scope', 'scope-violation', 'IMPLEMENTER_SCOPE_VIOLATION');
  return [...new Map(errors.map(error => [error.fingerprint, error])).values()];
}

export function sanitizeMemoryText(value, limit, { allowedPrefixes = [], checkInstructions = true, checkPaths = true } = {}) {
  const raw = String(value ?? '');
  const detectionText = normalizeForChecks(raw);
  if (checkInstructions && (mixedScriptWord(detectionText) || instructionLike.test(detectionText))) throw new Error('ERROR_MEMORY_INSTRUCTION_REJECTED');
  if (memoryBoundary.test(raw)) throw new Error('ERROR_MEMORY_BOUNDARY_REJECTED');
  if (checkPaths) for (const path of referencedMemoryPaths(raw)) {
    if (!validPhasedPath(path.normalize('NFKC'), allowedPrefixes.map(prefix => prefix.normalize('NFKC')))) throw new Error('ERROR_MEMORY_PATH_NOT_ALLOWED');
  }
  const clean = raw.replace(/\b(?:sk|pk|rk)-[A-Za-z0-9_-]{8,}\b/gi, '[secret]').replace(/\bBearer\s+\S+/gi, 'Bearer [secret]')
    .replace(/\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b/g, '[email]').replace(absolutePath, '[path]');
  if (secret.test(clean)) throw new Error('ERROR_MEMORY_SECRET_REJECTED');
  return clean.slice(0, limit);
}

export function sanitizeMemoryOutput(value, limit = 4000) {
  return String(value ?? '').replace(/\b(?:sk|pk|rk)-[A-Za-z0-9_-]{8,}\b/gi, '[secret]').replace(/\bBearer\s+\S+/gi, 'Bearer [secret]')
    .replace(/\b[\w.+-]+@[\w-]+(?:\.[\w-]+)+\b/g, '[email]').replace(absolutePath, '[path]').slice(-limit);
}

export function openErrorMemory(dataDir) {
  const file = resolve(dataDir, 'memoria-errores.db');
  mkdirSync(dirname(file), { recursive: true, mode: 0o700 });
  const db = new DatabaseSync(file);
  db.exec(`PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;
    CREATE TABLE IF NOT EXISTS errores (
      huella TEXT PRIMARY KEY, herramienta TEXT NOT NULL, clase TEXT NOT NULL,
      mensaje_normalizado TEXT NOT NULL CHECK(length(mensaje_normalizado) <= 2000),
      ejemplo_saneado TEXT NOT NULL CHECK(length(ejemplo_saneado) <= 1024), creado TEXT NOT NULL, veces_visto INTEGER NOT NULL DEFAULT 1
    );
    CREATE TABLE IF NOT EXISTS soluciones (
      id INTEGER PRIMARY KEY, huella TEXT NOT NULL REFERENCES errores(huella), resumen_saneado TEXT NOT NULL CHECK(length(resumen_saneado) <= 2048),
      commit_plantilla TEXT, modulos TEXT NOT NULL, run_id TEXT NOT NULL, confirmada INTEGER NOT NULL DEFAULT 0,
      fallida INTEGER NOT NULL DEFAULT 0, origen TEXT NOT NULL DEFAULT 'local', creada TEXT NOT NULL, actualizada TEXT NOT NULL
    );`);
  if (!db.prepare('PRAGMA table_info(soluciones)').all().some(column => column.name === 'revisada_local')) db.exec('ALTER TABLE soluciones ADD COLUMN revisada_local INTEGER NOT NULL DEFAULT 0');
  db.exec(`CREATE TABLE IF NOT EXISTS apariciones (
    id INTEGER PRIMARY KEY, huella TEXT NOT NULL REFERENCES errores(huella), run_id TEXT NOT NULL,
    ciclo INTEGER NOT NULL, agente TEXT, modelo TEXT, componente TEXT, creada TEXT NOT NULL,
    UNIQUE(huella, run_id, ciclo)
  ); PRAGMA user_version=2;`);
  return {
    db, file,
    remember(error, example = '', { runId, cycle, agent = null, model = null, component = null, allowedPrefixes = [] } = {}) {
      const safe = sanitizeMemoryText(example, 1024), now = new Date().toISOString();
      db.prepare(`INSERT INTO errores(huella,herramienta,clase,mensaje_normalizado,ejemplo_saneado,creado,veces_visto)
        VALUES(?,?,?,?,?,?,1) ON CONFLICT(huella) DO UPDATE SET veces_visto=veces_visto+1, ejemplo_saneado=excluded.ejemplo_saneado`)
        .run(error.fingerprint, error.tool, error.error_class, error.message_normalized, safe, now);
      if (runId && Number.isInteger(cycle)) db.prepare(`INSERT INTO apariciones(huella,run_id,ciclo,agente,modelo,componente,creada)
        VALUES(?,?,?,?,?,?,?) ON CONFLICT(huella,run_id,ciclo) DO NOTHING`)
        .run(error.fingerprint, runId, cycle, ['codex', 'claude', 'antigravity', 'varios'].includes(agent) ? agent : null,
          safeModel(model),
          safeComponent(component, allowedPrefixes), now);
    },
    find(error, limit = 2, { allowImported = false, allowedPrefixes = [] } = {}) {
      return db.prepare(`SELECT s.id,s.huella,s.resumen_saneado,s.confirmada,s.fallida,s.origen,e.herramienta,e.clase
        FROM soluciones s JOIN errores e ON e.huella=s.huella WHERE s.huella=? AND (s.origen='local' OR s.revisada_local=1 OR ?=1) AND NOT(s.fallida>=3 AND s.fallida>s.confirmada)
        ORDER BY s.confirmada DESC,s.fallida ASC,s.id DESC LIMIT ?`).all(error.fingerprint, allowImported ? 1 : 0, limit)
        .filter(row => memoryRowAllowed(row, allowedPrefixes));
    },
    similar(error, limit = 2, { allowImported = false, allowedPrefixes = [] } = {}) {
      return db.prepare(`SELECT s.id,s.huella,s.resumen_saneado,s.confirmada,s.fallida,s.origen,e.herramienta,e.clase
        FROM soluciones s JOIN errores e ON e.huella=s.huella WHERE e.herramienta=? AND e.clase=? AND s.huella<>?
        AND (s.origen='local' OR s.revisada_local=1 OR ?=1) AND NOT(s.fallida>=3 AND s.fallida>s.confirmada) ORDER BY s.confirmada DESC,s.fallida ASC,s.id DESC LIMIT ?`)
        .all(error.tool, error.error_class, error.fingerprint, allowImported ? 1 : 0, limit)
        .filter(row => memoryRowAllowed(row, allowedPrefixes));
    },
    save(error, summary, { templateCommit = null, modules = [], runId, allowedPrefixes = [] }) {
      const safe = sanitizeMemoryText(summary, 2048, { allowedPrefixes }), now = new Date().toISOString();
      if (!runId) throw new Error('ERROR_MEMORY_RUN_REQUIRED');
      return db.prepare(`INSERT INTO soluciones(huella,resumen_saneado,commit_plantilla,modulos,run_id,creada,actualizada)
        VALUES(?,?,?,?,?,?,?)`).run(error.fingerprint, safe, templateCommit, JSON.stringify(modules), runId, now, now).lastInsertRowid;
    },
    outcome(id, confirmed) {
      db.prepare(`UPDATE soluciones SET confirmada=confirmada+?,fallida=fallida+?,actualizada=? WHERE id=?`)
        .run(confirmed ? 1 : 0, confirmed ? 0 : 1, new Date().toISOString(), id);
    },
    confirmarImportada(id) {
      return db.prepare(`UPDATE soluciones SET revisada_local=1,actualizada=? WHERE id=? AND origen='importada'`)
        .run(new Date().toISOString(), id).changes === 1;
    },
    exportarMemoria() {
      const payload = { schema: 'castor.error-memory/v2', errores: db.prepare('SELECT * FROM errores ORDER BY huella').all(), soluciones: db.prepare('SELECT * FROM soluciones ORDER BY id').all(), apariciones: db.prepare('SELECT * FROM apariciones ORDER BY id').all() };
      return { ...payload, sha256: hash(canonicalJson(payload)) };
    },
    porAgente() {
      return db.prepare(`SELECT agente,componente,COUNT(*) AS apariciones FROM apariciones GROUP BY agente,componente ORDER BY agente,componente`).all();
    },
    importarMemoria(document, { allowedPrefixes = [] } = {}) {
      const { sha256, ...payload } = document ?? {};
      const legacy = payload.schema === 'castor.error-memory/v1';
      if ((!legacy && payload.schema !== 'castor.error-memory/v2') || !Array.isArray(payload.errores) || !Array.isArray(payload.soluciones) ||
          (legacy ? Object.hasOwn(payload, 'apariciones') : !Array.isArray(payload.apariciones)) || hash(canonicalJson(payload)) !== sha256) throw new Error('ERROR_MEMORY_IMPORT_HASH_INVALID');
      const insertError = db.prepare(`INSERT OR IGNORE INTO errores(huella,herramienta,clase,mensaje_normalizado,ejemplo_saneado,creado,veces_visto) VALUES(?,?,?,?,?,?,?)`);
      const insertSolution = db.prepare(`INSERT INTO soluciones(huella,resumen_saneado,commit_plantilla,modulos,run_id,origen,creada,actualizada,confirmada,fallida) VALUES(?,?,?,?,?,'importada',?,?,0,0)`);
      const insertAppearance = db.prepare(`INSERT OR IGNORE INTO apariciones(huella,run_id,ciclo,agente,modelo,componente,creada) VALUES(?,?,?,?,?,?,?)`);
      let imported = 0, rejected = 0;
      db.exec('BEGIN');
      try {
        for (const error of payload.errores) {
          if (hash(`${error.herramienta}\n${error.clase}\n${error.mensaje_normalizado}`) !== error.huella) throw new Error('ERROR_MEMORY_IMPORT_HASH_INVALID');
          insertError.run(error.huella, error.herramienta, error.clase, error.mensaje_normalizado, sanitizeMemoryText(error.ejemplo_saneado, 1024, { checkInstructions: false, checkPaths: false }), error.creado, error.veces_visto);
        }
        for (const solution of payload.soluciones) {
          if (!payload.errores.some(error => error.huella === solution.huella)) throw new Error('ERROR_MEMORY_IMPORT_HASH_INVALID');
          try {
            insertSolution.run(solution.huella, sanitizeMemoryText(solution.resumen_saneado, 2048, { allowedPrefixes }), solution.commit_plantilla, solution.modulos, solution.run_id, solution.creada, solution.actualizada);
            imported++;
          } catch (error) {
            if (!['ERROR_MEMORY_INSTRUCTION_REJECTED', 'ERROR_MEMORY_PATH_NOT_ALLOWED', 'ERROR_MEMORY_SECRET_REJECTED', 'ERROR_MEMORY_BOUNDARY_REJECTED'].includes(error.message)) throw error;
            rejected++;
          }
        }
        for (const appearance of payload.apariciones ?? []) {
          if (!payload.errores.some(error => error.huella === appearance.huella) || !/^[0-9a-f]{8}-[0-9a-f]{4}-[1-8][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/i.test(appearance.run_id ?? '') ||
              !Number.isInteger(appearance.ciclo) || appearance.ciclo < 0 || typeof appearance.creada !== 'string' || !/^\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z$/.test(appearance.creada) ||
              new Date(appearance.creada).toISOString() !== appearance.creada) throw new Error('ERROR_MEMORY_IMPORT_HASH_INVALID');
          const component = safeComponent(appearance.componente, allowedPrefixes);
          insertAppearance.run(appearance.huella, appearance.run_id, appearance.ciclo,
            ['codex', 'claude', 'antigravity', 'varios'].includes(appearance.agente) ? appearance.agente : null,
            safeModel(appearance.modelo),
            component, appearance.creada);
        }
        db.exec('COMMIT');
      } catch (error) { db.exec('ROLLBACK'); throw error; }
      return { imported, rejected };
    },
    close() { db.close(); },
  };
}

export const exportarMemoria = memory => memory.exportarMemoria();
export const importarMemoria = (memory, document, options) => memory.importarMemoria(document, options);

function memoryRowAllowed(row, allowedPrefixes) {
  try { sanitizeMemoryText(row.resumen_saneado, 2048, { allowedPrefixes }); return true; }
  catch { return false; }
}
