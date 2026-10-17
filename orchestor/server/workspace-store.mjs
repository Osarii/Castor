// B3 workspace container: sessions, chat history, objectives and session events.
// Deliberately separate from the B2 engine database. It never stores or alters
// Plan v2 / State v2 and it records no grants: opening a session authorizes nothing.
//
// Every session belongs to exactly one browser client. Ownership is stored as a
// one-way digest of the client cookie (never the cookie itself) and every read
// and write is filtered by it, so a session owned by another client is
// indistinguishable from a missing one.
import { DatabaseSync } from 'node:sqlite';
import { createHash, randomUUID } from 'node:crypto';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';

export const WORKSPACE_SCHEMA = 'orchestor.workspace/v2';
const LEGACY_SCHEMA = 'orchestor.workspace/v1';
export const SESSION_ID = /^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const OWNER = /^[0-9a-f]{64}$/;
const now = () => new Date().toISOString();

/** One-way, domain-separated digest of the client cookie. The cookie carries 256 random bits. */
export function ownerDigest(cid) {
  if (typeof cid !== 'string' || !cid) throw new Error('ORCH_M05B3_OWNER_REQUIRED');
  return createHash('sha256').update(`orchestor.workspace.owner/v1\n${cid}`).digest('hex');
}
const owner = digest => { if (typeof digest !== 'string' || !OWNER.test(digest)) throw new Error('ORCH_M05B3_OWNER_REQUIRED'); return digest; };

const TABLES = `
  CREATE TABLE sessions (id TEXT PRIMARY KEY, created_at TEXT NOT NULL, last_opened_at TEXT NOT NULL, project_id TEXT, status TEXT NOT NULL CHECK(status IN ('OPEN','CLOSED')), owner_digest TEXT);
  CREATE TABLE messages (seq INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL REFERENCES sessions(id), role TEXT NOT NULL CHECK(role IN ('user','orchestor')), text TEXT NOT NULL, created_at TEXT NOT NULL);
  CREATE TABLE objectives (seq INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL REFERENCES sessions(id), text TEXT NOT NULL, status TEXT NOT NULL, created_at TEXT NOT NULL);
  CREATE TABLE events (seq INTEGER PRIMARY KEY AUTOINCREMENT, session_id TEXT NOT NULL REFERENCES sessions(id), kind TEXT NOT NULL, payload_json TEXT NOT NULL, created_at TEXT NOT NULL);`;
// One open session per client. Rows with a NULL owner (migrated from v1) match no client.
const OWNER_INDEX = "CREATE UNIQUE INDEX sessions_one_open_per_owner ON sessions(owner_digest) WHERE status='OPEN' AND owner_digest IS NOT NULL";

export class WorkspaceStore {
  constructor(dataDir) {
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    this.db = new DatabaseSync(join(dataDir, 'workspace.db'));
    this.db.exec('PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);');
    this.legacySessions = this.transaction(() => this.prepareSchema());
  }

  /**
   * Fresh database → v2. v1 database → v2 in place: no row is deleted, and v1
   * sessions (which had no owner) are kept on disk but quarantined, because they
   * cannot be attributed to any client. Anything else fails with an explicit code.
   */
  prepareSchema() {
    const schema = this.db.prepare("SELECT value FROM meta WHERE key='schema'").get()?.value;
    const tables = new Set(this.db.prepare("SELECT name FROM sqlite_master WHERE type='table'").all().map(row => row.name));
    if (schema === undefined) {
      if (['sessions', 'messages', 'objectives', 'events'].some(name => tables.has(name))) throw new Error('ORCH_M05B3_WORKSPACE_MIGRATION_UNKNOWN_LAYOUT');
      this.db.exec(`${TABLES}\n${OWNER_INDEX};`);
      this.db.prepare("INSERT INTO meta VALUES ('schema', ?)").run(WORKSPACE_SCHEMA);
      return 0;
    }
    if (schema === LEGACY_SCHEMA) {
      const columns = this.db.prepare('PRAGMA table_info(sessions)').all().map(row => row.name);
      if (!columns.length || columns.includes('owner_digest')) throw new Error('ORCH_M05B3_WORKSPACE_MIGRATION_UNKNOWN_LAYOUT');
      this.db.exec(`ALTER TABLE sessions ADD COLUMN owner_digest TEXT;\n${OWNER_INDEX};`);
      const legacy = this.db.prepare('SELECT COUNT(*) AS n FROM sessions').get().n;
      this.db.prepare("UPDATE meta SET value=? WHERE key='schema'").run(WORKSPACE_SCHEMA);
      this.db.prepare("INSERT OR REPLACE INTO meta VALUES ('migrated_from', ?)").run(`${LEGACY_SCHEMA} at ${now()}; ${legacy} unowned session(s) quarantined`);
      return legacy;
    }
    if (schema !== WORKSPACE_SCHEMA) throw new Error('ORCH_M05B3_WORKSPACE_SCHEMA');
    if (!this.db.prepare('PRAGMA table_info(sessions)').all().some(row => row.name === 'owner_digest')) throw new Error('ORCH_M05B3_WORKSPACE_MIGRATION_UNKNOWN_LAYOUT');
    return this.db.prepare('SELECT COUNT(*) AS n FROM sessions WHERE owner_digest IS NULL').get().n;
  }

  close() { this.db.close(); }
  transaction(work) { this.db.exec('BEGIN IMMEDIATE'); try { const value = work(); this.db.exec('COMMIT'); return value; } catch (error) { this.db.exec('ROLLBACK'); throw error; } }
  /** Id of the session if `ownerId` owns it, else null. The single ownership gate. */
  owned(id, ownerId) {
    if (typeof id !== 'string' || !SESSION_ID.test(id)) return null;
    return this.db.prepare('SELECT id FROM sessions WHERE id=? AND owner_digest=?').get(id, owner(ownerId))?.id ?? null;
  }
  ownedOrThrow(id, ownerId) { const found = this.owned(id, ownerId); if (!found) throw new Error('ORCH_M05B3_SESSION_MISSING'); return found; }
  event(id, ownerId, kind, payload = {}) {
    const sessionId = this.ownedOrThrow(id, ownerId); const at = now();
    this.db.prepare('INSERT INTO events (session_id, kind, payload_json, created_at) VALUES (?, ?, ?, ?)').run(sessionId, kind, JSON.stringify(payload), at);
    return { kind, payload, at };
  }

  /** Recover this client's open session, or create one for it. Never grants anything. */
  openOrCreate(ownerId) {
    return this.transaction(() => {
      const existing = this.latest(ownerId);
      const at = now();
      if (existing) {
        this.db.prepare('UPDATE sessions SET last_opened_at=? WHERE id=? AND owner_digest=?').run(at, existing, ownerId);
        this.event(existing, ownerId, 'SESSION_RECOVERED', { grants: [] });
        return { outcome: 'RECOVERED', session: this.session(existing, ownerId) };
      }
      const id = randomUUID();
      this.db.prepare("INSERT INTO sessions (id, created_at, last_opened_at, project_id, status, owner_digest) VALUES (?, ?, ?, NULL, 'OPEN', ?)").run(id, at, at, ownerId);
      this.event(id, ownerId, 'SESSION_CREATED', { grants: [] });
      return { outcome: 'CREATED', session: this.session(id, ownerId) };
    });
  }
  latest(ownerId) { return this.db.prepare("SELECT id FROM sessions WHERE status='OPEN' AND owner_digest=? ORDER BY last_opened_at DESC, rowid DESC LIMIT 1").get(owner(ownerId))?.id ?? null; }
  count(ownerId) { return this.db.prepare('SELECT COUNT(*) AS n FROM sessions WHERE owner_digest=?').get(owner(ownerId)).n; }
  session(id, ownerId) {
    const sessionId = this.owned(id, ownerId); if (!sessionId) return null;
    const row = this.db.prepare('SELECT id, created_at, last_opened_at, project_id, status FROM sessions WHERE id=?').get(sessionId);
    return { id: row.id, created_at: row.created_at, last_opened_at: row.last_opened_at, project_id: row.project_id, status: row.status, grants: [] };
  }
  detail(id, ownerId) {
    const session = this.session(id, ownerId); if (!session) return null;
    return {
      session,
      messages: this.db.prepare('SELECT seq, role, text, created_at FROM messages WHERE session_id=? ORDER BY seq').all(session.id).map(row => ({ ...row })),
      objectives: this.db.prepare('SELECT seq, text, status, created_at FROM objectives WHERE session_id=? ORDER BY seq').all(session.id).map(row => ({ ...row })),
      events: this.db.prepare('SELECT seq, kind, payload_json, created_at FROM events WHERE session_id=? ORDER BY seq DESC LIMIT 200').all(session.id).map(row => ({ seq: row.seq, kind: row.kind, payload: JSON.parse(row.payload_json), created_at: row.created_at })),
    };
  }
  selectProject(id, ownerId, projectId) {
    return this.transaction(() => {
      if (this.db.prepare('UPDATE sessions SET project_id=? WHERE id=? AND owner_digest=?').run(projectId, id, owner(ownerId)).changes !== 1) throw new Error('ORCH_M05B3_SESSION_MISSING');
      this.event(id, ownerId, 'PROJECT_SELECTED', { project_id: projectId });
      return this.session(id, ownerId);
    });
  }
  promotionSelection(id, ownerId) {
    const sessionId = this.ownedOrThrow(id, ownerId);
    const row = this.db.prepare("SELECT payload_json FROM events WHERE session_id=? AND kind='TASK_PROPOSAL_SELECTED' ORDER BY seq DESC LIMIT 1").get(sessionId);
    return row ? JSON.parse(row.payload_json) : null;
  }
  addMessage(id, ownerId, role, text) {
    const sessionId = this.ownedOrThrow(id, ownerId);
    const at = now(); const { lastInsertRowid } = this.db.prepare('INSERT INTO messages (session_id, role, text, created_at) VALUES (?, ?, ?, ?)').run(sessionId, role, text, at);
    return { seq: Number(lastInsertRowid), role, text, created_at: at };
  }
  addObjective(id, ownerId, text) {
    const sessionId = this.ownedOrThrow(id, ownerId);
    const at = now(); const { lastInsertRowid } = this.db.prepare("INSERT INTO objectives (session_id, text, status, created_at) VALUES (?, ?, 'RECORDED_AWAITING_DIRECTOR', ?)").run(sessionId, text, at);
    this.event(sessionId, ownerId, 'OBJECTIVE_RECORDED', { objective_seq: Number(lastInsertRowid) });
    return { seq: Number(lastInsertRowid), text, status: 'RECORDED_AWAITING_DIRECTOR', created_at: at };
  }
}
