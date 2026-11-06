// Castor MCP for mission implementers (opt-in, off by default).
// ORCHESTOR_CASTOR_MCP=1 enables it; ORCHESTOR_CASTOR_MCP_BIN (castor-mcp binary), ORCHESTOR_CASTOR_BUSCADOR (search API URL)
// and ORCHESTOR_CASTOR_RUN_DIR (per-launch directory for the call log and the review queue) are then required.
// Codex receives the server through `-c mcp_servers.castor.*` overrides; agy has no per-session MCP flag, so the
// launcher registers it globally and this module only opens agy's sandbox to the binary and the run directory.
import { existsSync } from 'node:fs';
import { isAbsolute, join } from 'node:path';

export const CASTOR_PROMPT_HINT = '\n\nCastor MCP is available: if you hit an error you cannot resolve right away, call the castor tool buscar_error with the exact error message before guessing; if you solve an error Castor did not have, call registrar_error.';

export function castorMcpFromEnv(env = process.env) {
  if (env.ORCHESTOR_CASTOR_MCP !== '1') return null;
  const bin = env.ORCHESTOR_CASTOR_MCP_BIN; const buscador = env.ORCHESTOR_CASTOR_BUSCADOR; const dir = env.ORCHESTOR_CASTOR_RUN_DIR;
  if (!bin || !isAbsolute(bin) || !existsSync(bin)) throw new Error('CASTOR_MCP_BIN_INVALID');
  if (!/^https?:\/\/[^\s]+$/.test(buscador ?? '')) throw new Error('CASTOR_BUSCADOR_INVALID');
  if (!dir || !isAbsolute(dir) || !existsSync(dir)) throw new Error('CASTOR_RUN_DIR_INVALID');
  return { bin, buscador, dir };
}

/** castor-mcp argv for one agent: every agent writes the same log and queue, tagged with its name. */
export function castorServerArgs(cfg, agent) {
  return ['-buscador', cfg.buscador, '-pendientes', join(cfg.dir, 'pendientes.jsonl'), '-log', join(cfg.dir, 'llamadas.jsonl'), '-agente', agent];
}

/** Codex config overrides; JSON strings and arrays are valid TOML values. */
export function codexCastorArgs(cfg) {
  if (!cfg) return [];
  return ['-c', `mcp_servers.castor.command=${JSON.stringify(cfg.bin)}`, '-c', `mcp_servers.castor.args=${JSON.stringify(castorServerArgs(cfg, 'codex'))}`];
}
