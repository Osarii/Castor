import { randomUUID } from 'node:crypto';
import { mkdirSync } from 'node:fs';
import { join } from 'node:path';

export const DRAFT_SCHEMA = 'orchestor.director-drafts/v1';
const now = () => new Date().toISOString();

export class DraftStore {
  constructor(dataDir, DatabaseSync) {
    mkdirSync(dataDir, { recursive: true, mode: 0o700 });
    this.db = new DatabaseSync(join(dataDir, 'director.db'));
    this.db.exec("PRAGMA journal_mode = WAL; PRAGMA foreign_keys = ON; CREATE TABLE IF NOT EXISTS meta (key TEXT PRIMARY KEY, value TEXT NOT NULL); CREATE TABLE IF NOT EXISTS drafts (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, owner_digest TEXT NOT NULL, revision INTEGER NOT NULL, source_kind TEXT NOT NULL, objective TEXT NOT NULL, specification TEXT NOT NULL, result_json TEXT NOT NULL, source_sha TEXT NOT NULL, plan_sha TEXT, created_at TEXT NOT NULL, requested_by TEXT NOT NULL, confirmed_by TEXT, receipt_hash TEXT, project_id TEXT, base_sha TEXT); CREATE INDEX IF NOT EXISTS drafts_session_owner ON drafts(session_id, owner_digest, created_at DESC);");
    const columns = new Set(this.db.prepare('PRAGMA table_info(drafts)').all().map(row => row.name));
    for (const column of ['receipt_hash', 'project_id', 'base_sha']) if (!columns.has(column)) this.db.exec(`ALTER TABLE drafts ADD COLUMN ${column} TEXT`);
    this.db.exec("CREATE UNIQUE INDEX IF NOT EXISTS task_promotion_once ON drafts(session_id, owner_digest, receipt_hash, project_id, source_sha) WHERE source_kind='bridge_task_promotion'");
    this.db.prepare("INSERT OR IGNORE INTO meta VALUES ('schema', ?)").run(DRAFT_SCHEMA);
  }
  close() { this.db.close(); }
  transaction(work) { this.db.exec('BEGIN IMMEDIATE'); try { const value = work(); this.db.exec('COMMIT'); return value; } catch (error) { this.db.exec('ROLLBACK'); throw error; } }
  row(row) { return row && { id: row.id, revision: row.revision, source_kind: row.source_kind, objective: row.objective, specification: row.specification, ...JSON.parse(row.result_json), source_sha: row.source_sha, plan_sha: row.plan_sha, created_at: row.created_at, requested_by: row.requested_by, confirmed_by: row.confirmed_by, receipt_hash: row.receipt_hash ?? null, project_id: row.project_id ?? null, base_sha: row.base_sha ?? null }; }
  get(id, sessionId, owner) { return this.row(this.db.prepare('SELECT * FROM drafts WHERE id=? AND session_id=? AND owner_digest=?').get(id, sessionId, owner)) ?? null; }
  list(sessionId, owner) { return this.db.prepare('SELECT * FROM drafts WHERE session_id=? AND owner_digest=? ORDER BY created_at DESC LIMIT 40').all(sessionId, owner).map(row => this.row(row)); }
  save({ sessionId, owner, objective, specification, sourceKind, result, receiptHash = null, projectId = null, baseSha = null }) {
    return this.transaction(() => {
      if (sourceKind === 'bridge_task_promotion') {
        const existing = this.db.prepare("SELECT * FROM drafts WHERE session_id=? AND owner_digest=? AND source_kind='bridge_task_promotion' AND receipt_hash=? AND project_id=? AND source_sha=?").get(sessionId, owner, receiptHash, projectId, result.source_sha);
        if (existing) return this.row(existing);
      }
      const id = randomUUID(); const revision = (this.db.prepare('SELECT COALESCE(MAX(revision), 0) AS n FROM drafts WHERE session_id=? AND owner_digest=?').get(sessionId, owner).n) + 1; const at = now();
      this.db.prepare('INSERT INTO drafts VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, NULL, ?, ?, ?)').run(id, sessionId, owner, revision, sourceKind, objective, specification, JSON.stringify(result), result.source_sha, result.plan_sha, at, 'browser', receiptHash, projectId, baseSha);
      return this.get(id, sessionId, owner);
    });
  }
}
