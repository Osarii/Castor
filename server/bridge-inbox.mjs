// Read-only boundary for bridge receipts. Receipt bodies are untrusted data,
// never instructions, and only the validated summary leaves this module.
import { closeSync, constants, fstatSync, lstatSync, openSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { receiptHash } from '../src/contracts.mjs';

export const BRIDGE_RECEIPT_SCHEMA = 'orchestor.bridge-receipt/v1';
const MAX_FILE_BYTES = 64 * 1024;
const MAX_RESULTS = 100;
const REQUEST_ID = /^[A-Za-z0-9][A-Za-z0-9._-]{0,127}$/;
const PING_KEYS = ['agent_invocations', 'issue', 'kind', 'processed_at', 'repository', 'request_id', 'schema', 'status'];
const TASK_PROPOSAL_KEYS = ['agent_invocations', 'issue', 'kind', 'objective', 'processed_at', 'project', 'repository', 'request_id', 'requested_owner', 'schema', 'status'];
const isExactKeys = (value, keys) => Object.keys(value).sort().join(',') === keys.join(',');
const validDate = value => {
  const date = new Date(value);
  return typeof value === 'string' && Number.isFinite(date.getTime()) && date.toISOString() === value;
};

function validReceipt(value) {
  if (!value || typeof value !== 'object' || Array.isArray(value)) return null;
  const { schema, request_id, kind, status, issue, repository, processed_at, agent_invocations } = value;
  if (schema !== BRIDGE_RECEIPT_SCHEMA || !REQUEST_ID.test(request_id) || !Number.isSafeInteger(issue) || issue < 1 || repository !== 'Osarii/orchestor-control' || agent_invocations !== 0 || !validDate(processed_at)) return null;
  if (kind === 'PING' && isExactKeys(value, PING_KEYS) && status === 'RECEIVED_NO_EXECUTION') return { request_id, kind, status, issue, repository, processed_at, agent_invocations };
  if (kind !== 'TASK_PROPOSAL' || !isExactKeys(value, TASK_PROPOSAL_KEYS) || status !== 'RECEIVED_PENDING_OPERATOR_REVIEW') return null;
  const { project, objective, requested_owner } = value;
  if (project !== 'jcvh' || requested_owner !== 'codex' || typeof objective !== 'string' || !objective.trim() || objective.length > 1200 || /[\x00-\x1f\x7f]/.test(objective)) return null;
  return { request_id, kind, project, objective, requested_owner, status, issue, repository, processed_at, agent_invocations };
}

function receiptWithHash(receipt) { return { receipt, receipt_hash: receiptHash({ schema: BRIDGE_RECEIPT_SCHEMA, ...receipt }) }; }

/** Re-reads one validated receipt; callers never receive its file path or body. */
export function readBridgeReceipt(dataDir, requestId) {
  if (!REQUEST_ID.test(requestId)) return null;
  const inbox = readBridgeInbox(dataDir);
  const receipt = inbox.receipts.find(value => value.request_id === requestId);
  return receipt ? receiptWithHash(receipt) : null;
}

/** Reads only direct, regular JSON files under the fixed local data directory. */
export function readBridgeInbox(dataDir) {
  const directory = join(dataDir, 'bridge', 'receipts');
  let entries;
  try {
    if (lstatSync(directory).isSymbolicLink()) return { connection: 'UNAVAILABLE', receipts: [] };
    entries = readdirSync(directory, { withFileTypes: true });
  } catch (error) {
    return error?.code === 'ENOENT' ? { connection: 'NO_RECEIPTS', receipts: [] } : { connection: 'UNAVAILABLE', receipts: [] };
  }
  const receipts = [];
  for (const entry of entries.sort((a, b) => a.name.localeCompare(b.name))) {
    if (receipts.length === MAX_RESULTS || !entry.isFile() || entry.isSymbolicLink() || !entry.name.endsWith('.json')) continue;
    const file = join(directory, entry.name);
    try {
      const stat = lstatSync(file);
      if (!stat.isFile() || stat.isSymbolicLink() || stat.size > MAX_FILE_BYTES) continue;
      const fd = openSync(file, constants.O_RDONLY | constants.O_NOFOLLOW);
      let body;
      try {
        const opened = fstatSync(fd);
        if (!opened.isFile() || opened.size > MAX_FILE_BYTES) continue;
        body = readFileSync(fd, 'utf8');
      } finally { closeSync(fd); }
      const receipt = validReceipt(JSON.parse(body));
      if (receipt) receipts.push(receipt);
    } catch {
      // Invalid and unreadable bridge inputs are intentionally ignored.
    }
  }
  receipts.sort((a, b) => b.processed_at.localeCompare(a.processed_at) || a.request_id.localeCompare(b.request_id));
  return { connection: receipts.length ? 'OBSERVED' : 'NO_RECEIPTS', receipts };
}
