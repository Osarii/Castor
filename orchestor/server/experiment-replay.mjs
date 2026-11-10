// Measured repair experiments (opt-in, off by default). To compare repairs with and without Castor on the same
// starting point, the engine replays the files of a commit that already passed (instead of invoking the
// Supervisor and the implementers), applies one repeatable mutation that makes the tests fail, and then runs the
// real loop: immutable candidate -> tests -> Auditor -> (Fiber -> Castor) -> real agent repair -> tests -> Auditor.
//   ORCHESTOR_EXPERIMENT_REPLAY=<40-hex commit in the project repo>   ORCHESTOR_EXPERIMENT_MUTATION=<absolute .json>
// An experiment run is always marked as such in its result and evidence; it is never a production verification.
import { existsSync, readFileSync } from 'node:fs';
import { isAbsolute } from 'node:path';
import { createHash } from 'node:crypto';

const sha256 = value => createHash('sha256').update(value).digest('hex');
export const MUTATION_KINDS = Object.freeze(['prepend', 'replace']);
export const MUTATION_EXPECTATIONS = Object.freeze(['castor_guide', 'castor_silent', 'no_consult']);

export function parseMutation(value) {
  const keys = ['name', 'description', 'file', 'kind', 'text', 'from', 'to', 'expect', 'error'];
  if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('EXPERIMENT_MUTATION_INVALID');
  for (const key of Object.keys(value)) if (!keys.includes(key)) throw new Error(`EXPERIMENT_MUTATION_INVALID:${key}`);
  if (!/^[a-z0-9-]{1,40}$/.test(value.name ?? '')) throw new Error('EXPERIMENT_MUTATION_INVALID:name');
  if (typeof value.file !== 'string' || !/^(src|tests)\/[\w./-]+$/.test(value.file) || value.file.includes('..')) throw new Error('EXPERIMENT_MUTATION_INVALID:file');
  if (!MUTATION_KINDS.includes(value.kind)) throw new Error('EXPERIMENT_MUTATION_INVALID:kind');
  if (value.kind === 'prepend' && (typeof value.text !== 'string' || !value.text)) throw new Error('EXPERIMENT_MUTATION_INVALID:text');
  if (value.kind === 'replace' && (typeof value.from !== 'string' || !value.from || typeof value.to !== 'string')) throw new Error('EXPERIMENT_MUTATION_INVALID:from');
  if (!MUTATION_EXPECTATIONS.includes(value.expect)) throw new Error('EXPERIMENT_MUTATION_INVALID:expect');
  return Object.freeze({ ...value });
}

/** Applies a mutation to the file's text; refuses one that does not apply exactly once. */
export function applyMutation(mutation, text) {
  if (mutation.kind === 'prepend') return mutation.text + text;
  const at = text.indexOf(mutation.from);
  if (at < 0 || text.indexOf(mutation.from, at + 1) >= 0) throw new Error('EXPERIMENT_MUTATION_NOT_APPLICABLE');
  return text.slice(0, at) + mutation.to + text.slice(at + mutation.from.length);
}

export function experimentFromEnv(env = process.env) {
  const replay = env.ORCHESTOR_EXPERIMENT_REPLAY; const path = env.ORCHESTOR_EXPERIMENT_MUTATION;
  if (!replay && !path) return null;
  if (!/^[0-9a-f]{40}$/.test(replay ?? '')) throw new Error('ORCHESTOR_EXPERIMENT_REPLAY_INVALID');
  if (!path || !isAbsolute(path) || !existsSync(path)) throw new Error('ORCHESTOR_EXPERIMENT_MUTATION_INVALID');
  const raw = readFileSync(path, 'utf8');
  return Object.freeze({ replayCommit: replay, mutationPath: path, mutationSha256: sha256(raw), mutation: parseMutation(JSON.parse(raw)) });
}

export const experimentSha256 = sha256;
