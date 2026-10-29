// ORCHESTOR B3 local API. Loopback only. Every engine action is a B2 call;
// there is no shell endpoint, no arbitrary path input, no provider inference.
import { createServer } from 'node:http';
import { existsSync, readFileSync, realpathSync, statSync } from 'node:fs';
import { extname, join, relative, resolve, sep } from 'node:path';
import { ApiError, Guard, readJson } from './security.mjs';
import { WorkspaceStore, SESSION_ID, ownerDigest } from './workspace-store.mjs';
import { DraftStore } from './draft-store.mjs';
import { PROVIDERS, ProviderRegistry, engineCode, engineOps, findProject, isolationStatus, projectSummary, projectView, readRegistry } from './engine-view.mjs';
import { classify, respond } from './chat.mjs';
import { compileBrief, importPlan, MAX_SPECIFICATION_BYTES } from '../src/director.mjs';
import { generateOfflineFixture } from '../src/generative-director.mjs';
import { SupervisedStore } from './supervised-store.mjs';
import { readBridgeInbox, readBridgeReceipt } from './bridge-inbox.mjs';
import { m0Coordinator, m0Workflow } from './m0-demo.mjs';
import { LiveRunner, implementerContainmentReadiness } from './live-runner.mjs';
import { objectiveRejection } from './objective-rule.mjs';

export const ENGINE_CHECKPOINT = '4ca7ce3edb7130b6742b5a74a6c350b0427646c1';
const TYPES = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.svg': 'image/svg+xml', '.woff2': 'font/woff2', '.woff': 'font/woff', '.png': 'image/png', '.ico': 'image/x-icon', '.json': 'application/json' };
const CSP = "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; connect-src 'self'; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'";
const ENGINE_STATUS = {
  ORCH_M05B1_INVALID_APPROVAL: 409, ORCH_M05B1_STALE_APPROVAL: 409, ORCH_M05B1_PLAN_APPROVAL_REQUIRED: 409, ORCH_M05B1_STALE_BASE: 409,
  ORCH_M05B1_RECOVERY_REQUIRED: 409, ORCH_M05B1_RECEIPT_CORRUPT: 409, ORCH_M05B1_DISPOSABLE_BOUNDARY: 409, ORCH_M05B1_WORKTREE_EXISTS: 409,
};

function text(value, field, max) {
  if (typeof value !== 'string') throw new ApiError(400, 'FIELD_INVALID', `Campo ${field} inválido.`);
  const trimmed = value.trim();
  if (!trimmed || trimmed.length > max || /[\x00-\x09\x0b-\x1f\x7f]/.test(trimmed)) throw new ApiError(400, 'FIELD_INVALID', `Campo ${field} inválido.`);
  return trimmed;
}
/**
 * Mission mode is configured only by the operator's environment at start-up, never by an API request:
 * ORCHESTOR_MISSION_ENABLED=1, ORCHESTOR_MISSION_IMPLEMENTERS=codex,antigravity, ORCHESTOR_MISSION_CODEX_HOME=<isolated dir>,
 * ORCHESTOR_MISSION_MANIFEST=<E2E manifest: the S0 authority for the Claude workflow>,
 * ORCHESTOR_GRAVITY_CODEX_MANIFEST=<separate project-bound S0 manifest for Gravity → Codex>,
 * optional ORCHESTOR_MISSION_MAX_REPAIRS / ORCHESTOR_MISSION_MAX_PROVIDER_INVOCATIONS (must agree with the manifest when both are set),
 * ORCHESTOR_AGY_KEYCHAIN_CLI=1 (explicit authorization for agy's keychain read), ORCHESTOR_AGY_MODEL, ORCHESTOR_AGY_EFFORT.
 */
export function missionOptionsFromEnv(env = process.env) {
  if (env.ORCHESTOR_MISSION_ENABLED !== '1') return { enabled: false };
  return { enabled: true, implementers: (env.ORCHESTOR_MISSION_IMPLEMENTERS ?? 'codex,antigravity').split(',').map(value => value.trim()).filter(Boolean),
    codexHome: env.ORCHESTOR_MISSION_CODEX_HOME || null, manifest: env.ORCHESTOR_MISSION_MANIFEST || null,
    gravityCodexManifest: env.ORCHESTOR_GRAVITY_CODEX_MANIFEST || null, phasedManifest: env.ORCHESTOR_PHASED_MANIFEST || null, plannerPolicy: env.ORCHESTOR_PLANNER_POLICY || null,
    ...(env.ORCHESTOR_MISSION_MAX_REPAIRS ? { maxRepairs: Number(env.ORCHESTOR_MISSION_MAX_REPAIRS) } : {}),
    ...(env.ORCHESTOR_MISSION_MAX_PROVIDER_INVOCATIONS ? { maxProviderInvocations: Number(env.ORCHESTOR_MISSION_MAX_PROVIDER_INVOCATIONS) } : {}),
    agy: { keychainCli: env.ORCHESTOR_AGY_KEYCHAIN_CLI === '1', model: env.ORCHESTOR_AGY_MODEL || null, effort: env.ORCHESTOR_AGY_EFFORT || null } };
}

export function singleOptionsFromEnv(env = process.env) {
  return { enabled: env.ORCHESTOR_SINGLE_ENABLED === '1', codexHome: env.ORCHESTOR_SINGLE_CODEX_HOME || env.ORCHESTOR_MISSION_CODEX_HOME || null };
}

export function cliOptionsFromEnv(env = process.env) {
  const model = env.ORCHESTOR_CLAUDE_MODEL ?? null, effort = env.ORCHESTOR_CLAUDE_EFFORT ?? null;
  return { claude: { model, effort,
    plannerModel: env.ORCHESTOR_CLAUDE_PLANNER_MODEL ?? model, plannerEffort: env.ORCHESTOR_CLAUDE_PLANNER_EFFORT ?? effort,
    auditorModel: env.ORCHESTOR_CLAUDE_AUDITOR_MODEL ?? model, auditorEffort: env.ORCHESTOR_CLAUDE_AUDITOR_EFFORT ?? effort },
  codex: { model: env.ORCHESTOR_CODEX_MODEL ?? null, effort: env.ORCHESTOR_CODEX_EFFORT ?? null, repairModel: env.ORCHESTOR_CODEX_REPAIR_MODEL ?? null, repairEffort: env.ORCHESTOR_CODEX_REPAIR_EFFORT ?? null } };
}

const only = (body, keys) => { for (const key of Object.keys(body)) if (!keys.includes(key)) throw new ApiError(400, 'FIELD_UNEXPECTED', `Campo no admitido: ${key}.`); };

export function createApi({ dataDir, allowedOrigins, pairingCode, operatorBypass = false, staticDir = null, providers, guard, liveRunnerOptions } = {}) {
  const data = resolve(dataDir);
  const store = new WorkspaceStore(data);
  const drafts = new DraftStore(data, store.db.constructor);
  const supervised = new SupervisedStore(data, store.db.constructor);
  const liveRunner = new LiveRunner(data, liveRunnerOptions ? { ...liveRunnerOptions, cli: cliOptionsFromEnv() } : { mission: missionOptionsFromEnv(), single: singleOptionsFromEnv(), cli: cliOptionsFromEnv() });
  const security = guard ?? new Guard({ allowedOrigins, pairingCode, operatorBypass });
  const registry = providers ?? new ProviderRegistry({ dataDir: realpathSync(data) });
  const dist = staticDir && existsSync(staticDir) ? realpathSync(staticDir) : null;

  const send = (res, status, body) => {
    res.writeHead(status, { 'Content-Type': 'application/json; charset=utf-8', 'Cache-Control': 'no-store', 'X-Content-Type-Options': 'nosniff', 'Referrer-Policy': 'no-referrer', 'Content-Security-Policy': "default-src 'none'; frame-ancestors 'none'" });
    res.end(JSON.stringify(body));
  };
  // Another client's session answers exactly like a missing one: no existence oracle.
  const sessionOr404 = (id, owner) => { const session = store.session(id, owner); if (!session) throw new ApiError(404, 'SESSION_NOT_FOUND', 'La sesión no existe.'); return session; };
  const projectOr404 = id => { const entry = findProject(data, id); if (!entry) throw new ApiError(404, 'PROJECT_NOT_FOUND', 'Proyecto no registrado.'); return entry; };
  const sessionProject = session => { if (!session.project_id) return null; const entry = findProject(data, session.project_id); return entry ? projectView(entry) : { id: session.project_id, label: session.project_id, status: 'UNAVAILABLE', reason: 'ORCH_M05B3_PROJECT_UNREGISTERED' }; };
  const registryList = () => { try { return { projects: readRegistry(data).map(projectSummary), registry_error: null }; } catch (error) { return { projects: [], registry_error: engineCode(error) }; } };

  /** Runs one B2 mutation, logs it in the caller's session, and maps engine refusals to 409. */
  const engineAction = (sessionId, owner, entry, kind, run) => {
    try {
      const result = run();
      if (sessionId) store.event(sessionId, owner, kind, { project_id: entry.id, outcome: 'OK', receipt_hash: result?.hash ?? result?.receipt?.hash ?? null, provider_invocations: 0 });
      return { result, project: projectView(entry) };
    } catch (error) {
      const code = engineCode(error);
      if (sessionId) store.event(sessionId, owner, kind, { project_id: entry.id, outcome: 'REFUSED', code, provider_invocations: 0 });
      throw new ApiError(ENGINE_STATUS[code] ?? 422, code, 'El motor rechazó la acción.');
    }
  };
  const optionalSession = (body, owner) => { if (body.session_id === undefined) return null; if (typeof body.session_id !== 'string' || !SESSION_ID.test(body.session_id)) throw new ApiError(400, 'FIELD_INVALID', 'session_id inválido.'); return sessionOr404(body.session_id, owner).id; };
  const document = value => {
    if (typeof value !== 'string' || Buffer.byteLength(value, 'utf8') > MAX_SPECIFICATION_BYTES || /[\x00\x01-\x08\x0b\x0c\x0e-\x1f\x7f]/.test(value)) throw new ApiError(400, 'DOCUMENT_INVALID', 'Documento inválido o demasiado grande.');
    return value;
  };
  const m0 = (session, owner, draftId, taskId) => {
    if (typeof draftId !== 'string' || typeof taskId !== 'string') throw new ApiError(400, 'FIELD_INVALID', 'Borrador o tarea inválidos.');
    const draft = drafts.get(draftId, session.id, owner);
    const project = sessionProject(session);
    try { return m0Coordinator({ sessionId: session.id, entry: projectOr404(session.project_id), project, draft, taskId }); }
    catch (error) { throw new ApiError(422, error.message, 'La demostración simulada fue rechazada.'); }
  };
  const workflow = (session, owner, draftId) => {
    if (typeof draftId !== 'string') throw new ApiError(400, 'FIELD_INVALID', 'Borrador inválido.');
    const draft = drafts.get(draftId, session.id, owner); const project = sessionProject(session);
    try { return m0Workflow({ sessionId: session.id, entry: projectOr404(session.project_id), project, draft }); }
    catch (error) { throw new ApiError(422, error.message, 'El flujo simulado fue rechazado.'); }
  };

  async function api(req, res, url) {
    const path = url.pathname; const method = req.method;
    if (method === 'GET' && path === '/api/health') return send(res, 200, { status: 'OK', engine_checkpoint: ENGINE_CHECKPOINT, provider_invocations: liveRunner.providerInvocations });
    if (method === 'GET' && path === '/api/bootstrap') { const { csrf, paired } = security.bootstrap(req, res); return send(res, 200, { csrf, paired, operator_auth: security.operatorAuth, operator_actions: ['approve-plan', 'next', 'verify'] }); }

    if (method === 'GET') {
      let m;
      const owner = ownerDigest(security.requireClient(req));
      // The project registry is shared by every client of this local single-operator server; sessions are not.
      if (path === '/api/overview') return send(res, 200, { isolation: isolationStatus(), providers: registry.view(), ...registryList(), sessions: { count: store.count(owner), latest_id: store.latest(owner) } });
      if ((m = /^\/api\/runs\/([0-9a-f-]+)\/events$/.exec(path))) {
        security.requireClient(req);
        const run = liveRunner.runs.get(m[1]); if (!run || run.owner !== owner) throw new ApiError(404, 'RUN_NOT_FOUND', 'La ejecución no existe.');
        res.writeHead(200, { 'Content-Type': 'text/event-stream; charset=utf-8', 'Cache-Control': 'no-cache, no-transform', Connection: 'keep-alive', 'X-Accel-Buffering': 'no' });
        res.write(': connected\n\n');
        const sendEvent = event => {
          if (!event) return res.end();
          res.write(`data: ${JSON.stringify(event)}\n\n`);
        };
        for (const event of run.events) sendEvent(event);
        if (['VERIFIED', 'FAILED', 'CANCELLED', 'BLOCKED'].includes(run.status)) return res.end();
        const listener = event => event ? sendEvent(event) : res.end(); run.listeners.add(listener);
        req.on('close', () => run.listeners.delete(listener));
        return;
      }
      if (path === '/api/bridge/receipts') return send(res, 200, readBridgeInbox(data));
      if (path === '/api/providers') return send(res, 200, { providers: registry.view() });
      if (path === '/api/live-projects') return send(res, 200, { projects: liveRunner.listProjects() });
      if (path === '/api/mission/readiness') {
        const cfg = liveRunner.mission; let preflight = null;
        const singleCodexHome = liveRunner.single.codexHome;
        const singleCodexHomeIsolated = typeof singleCodexHome === 'string' && singleCodexHome.startsWith('/') && resolve(singleCodexHome) !== resolve(process.env.HOME ?? '/', '.codex');
        let s0 = null; try { liveRunner.missionPreflight(); preflight = 'READY'; } catch (error) { preflight = error.message; }
        let gravityCodexPreflight = null; try { liveRunner.gravityCodexPreflight(); gravityCodexPreflight = 'READY'; } catch (error) { gravityCodexPreflight = error.message; }
        let phasedEnabled = false; try { if (cfg.phasedManifest && !cfg.plannerPolicy) { liveRunner.missionPreflight({ phasedPlan: liveRunner.phasedManifest().plan }); phasedEnabled = true; } } catch {}
        let phasedPlannerEnabled = false; try { if (cfg.plannerPolicy && !cfg.phasedManifest) { liveRunner.missionPreflight({ plannerPolicy: liveRunner.loadPlannerPolicy() }); phasedPlannerEnabled = true; } } catch {}
        try { const value = liveRunner.missionS0(); s0 = { assignments: value.assignments, project_id: value.project_id, base_commit: value.base_commit, manifest_sha256: value.manifest_sha256, objective: value.objective, limits: value.limits, test_command: value.test.command, test_script: value.test.script }; } catch {}
        return send(res, 200, { enabled: cfg.enabled === true, phased_enabled: phasedEnabled, phased_planner_enabled: phasedPlannerEnabled, implementers: cfg.implementers, implementer_containment: implementerContainmentReadiness(), implementer_network: { codex: 'HTTPS_443_DNS', claude: 'DEFAULT' }, engine_generic_isolation: isolationStatus(), codex_home_isolated: typeof cfg.codexHome === 'string', single_enabled: liveRunner.single.enabled === true, single_codex_home_isolated: singleCodexHomeIsolated, agy_keychain_cli: cfg.agy?.keychainCli === true, claude_model: liveRunner.cli.claude.model, claude_effort: liveRunner.cli.claude.effort, claude_planner_model: liveRunner.cli.claude.plannerModel, claude_planner_effort: liveRunner.cli.claude.plannerEffort, claude_auditor_model: liveRunner.cli.claude.auditorModel, claude_auditor_effort: liveRunner.cli.claude.auditorEffort, codex_model: liveRunner.cli.codex.model, codex_effort: liveRunner.cli.codex.effort, operator_auth: security.operatorAuth, max_repairs: cfg.maxRepairs, preflight, gravity_codex_preflight: gravityCodexPreflight, s0, provider_invocations: 0 });
      }
      if ((m = /^\/api\/sessions\/([^/]+)$/.exec(path))) { const detail = store.detail(m[1], owner); if (!detail) throw new ApiError(404, 'SESSION_NOT_FOUND', 'La sesión no existe.'); return send(res, 200, { ...detail, project: sessionProject(detail.session) }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/drafts$/.exec(path))) { sessionOr404(m[1], owner); return send(res, 200, { drafts: drafts.list(m[1], owner) }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/drafts\/([^/]+)$/.exec(path))) { sessionOr404(m[1], owner); const draft = drafts.get(m[2], m[1], owner); if (!draft) throw new ApiError(404, 'DRAFT_NOT_FOUND', 'Borrador no encontrado.'); return send(res, 200, { draft }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/supervised$/.exec(path))) { sessionOr404(m[1], owner); return send(res, 200, { workflow: supervised.get(m[1], owner) }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/supervised\/handoffs\/([a-z0-9-]+)$/.exec(path))) { sessionOr404(m[1], owner); try { return send(res, 200, { handoff: supervised.handoff(m[1], owner, m[2]) }); } catch (error) { throw new ApiError(404, error.message, 'La tarea supervisada no existe.'); } }
      if ((m = /^\/api\/sessions\/([^/]+)\/supervised\/preview$/.exec(path))) { const session = sessionOr404(m[1], owner); const workflow = supervised.get(session.id, owner); const project = workflow && projectOr404(workflow.project_id); if (!workflow || !project?.preview_port) return send(res, 200, { status: 'NOT_REGISTERED', url: null }); return send(res, 200, { status: 'OPERATOR_MUST_START_SERVER', url: `http://127.0.0.1:${project.preview_port}` }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/m0\/events$/.exec(path))) { const session = sessionOr404(m[1], owner); const coordinator = m0(session, owner, url.searchParams.get('draft_id'), url.searchParams.get('task_id')); return send(res, 200, { execution: coordinator.state ?? null, events: coordinator.state?.events ?? [], provider_invocations: 0 }); }
      if ((m = /^\/api\/sessions\/([^/]+)\/m0\/workflow$/.exec(path))) { const session = sessionOr404(m[1], owner); const value = workflow(session, owner, url.searchParams.get('draft_id')); try { return send(res, 200, { workflow: value.inspect(), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'El estado simulado fue rechazado.'); } }
      if ((m = /^\/api\/projects\/([^/]+)$/.exec(path))) return send(res, 200, { project: projectView(projectOr404(m[1])) });
      throw new ApiError(404, 'NOT_FOUND', 'Ruta no encontrada.');
    }
    if (path === '/api/bridge/receipts') throw new ApiError(405, 'METHOD_NOT_ALLOWED', 'Método no permitido.');
    if (method !== 'POST' && method !== 'PUT') throw new ApiError(405, 'METHOD_NOT_ALLOWED', 'Método no permitido.');

    const cid = security.requireMutation(req);
    const owner = ownerDigest(cid);
    const directorRequest = /^\/api\/sessions\/[^/]+\/(?:drafts(?:\/import)?|generative-drafts)$/.test(path);
    const body = await readJson(req, directorRequest ? { limit: MAX_SPECIFICATION_BYTES + 8 * 1024 } : undefined);
    let m;
    if (method === 'POST' && path === '/api/live-projects') {
      only(body, ['name']);
      try { const project = liveRunner.createProject(text(body.name, 'name', 64)); return send(res, 201, { project: { id: project.id, label: project.label, status: project.status, repo_root: project.repoPath, head: project.head } }); }
      catch (error) { throw new ApiError(422, error.message, 'No se pudo crear el proyecto desechable.'); }
    }
    if (method === 'POST' && path === '/api/pair') { only(body, ['code']); security.pair(cid, body.code); return send(res, 200, { paired: true }); }
    if (method === 'POST' && path === '/api/sessions/open') { only(body, []); const opened = store.openOrCreate(owner); return send(res, opened.outcome === 'CREATED' ? 201 : 200, { ...opened, grants: [], provider_invocations: 0 }); }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/task-promotions\/select$/.exec(path))) {
      only(body, ['request_id']); const session = sessionOr404(m[1], owner); const found = readBridgeReceipt(data, body.request_id);
      if (!found?.receipt || found.receipt.kind !== 'TASK_PROPOSAL') throw new ApiError(422, 'TASK_PROPOSAL_INVALID', 'La solicitud no es una propuesta promocionable.');
      store.event(session.id, owner, 'TASK_PROPOSAL_SELECTED', { request_id: found.receipt.request_id, receipt_hash: found.receipt_hash, issue: found.receipt.issue, project: found.receipt.project, provider_invocations: 0 });
      return send(res, 201, { receipt: found.receipt, receipt_hash: found.receipt_hash, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/task-promotions\/prepare$/.exec(path))) {
      only(body, ['request_id', 'project_id', 'specification']); const session = sessionOr404(m[1], owner); const selected = store.promotionSelection(session.id, owner); const found = readBridgeReceipt(data, body.request_id);
      if (!found?.receipt || found.receipt.kind !== 'TASK_PROPOSAL') throw new ApiError(422, 'TASK_PROPOSAL_INVALID', 'La solicitud no es una propuesta promocionable.');
      if (!selected || selected.request_id !== found.receipt.request_id || selected.receipt_hash !== found.receipt_hash) { store.event(session.id, owner, 'TASK_PROPOSAL_CHANGED', { request_id: found.receipt.request_id, provider_invocations: 0 }); throw new ApiError(409, 'RECEIPT_CHANGED', 'La solicitud cambió; selecciónala otra vez antes de preparar el borrador.'); }
      const entry = findProject(data, body.project_id);
      if (!entry) { store.event(session.id, owner, 'PROJECT_REGISTRATION_REQUIRED', { request_id: found.receipt.request_id, project_id: body.project_id, provider_invocations: 0 }); throw new ApiError(422, 'PROJECT_REGISTRATION_REQUIRED', 'Falta una copia de trabajo autorizada y registrada para el proyecto seleccionado.'); }
      if (entry.id !== found.receipt.project) throw new ApiError(422, 'PROJECT_INCOMPATIBLE', 'El proyecto registrado no coincide con el proyecto declarado por la solicitud.');
      const project = projectView(entry);
      if (project.status !== 'AVAILABLE' || !project.repo.head || !project.head_matches) throw new ApiError(422, 'PROJECT_BASELINE_MISSING', 'El proyecto registrado no tiene un commit base verificable.');
      const specification = document(body.specification); const result = compileBrief({ objective: found.receipt.objective, specification });
      const draft = drafts.save({ sessionId: session.id, owner, objective: found.receipt.objective, specification, sourceKind: 'bridge_task_promotion', result, receiptHash: found.receipt_hash, projectId: entry.id, baseSha: project.repo.head });
      store.event(session.id, owner, result.status === 'VALID' ? 'TASK_DRAFT_PREPARED' : 'TASK_DRAFT_NEEDS_INPUT', { draft_id: draft.id, request_id: found.receipt.request_id, receipt_hash: found.receipt_hash, project_id: entry.id, base_sha: project.repo.head, status: draft.status, provider_invocations: 0 });
      return send(res, 201, { draft, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/drafts$/.exec(path))) {
      only(body, ['objective', 'specification']); const session = sessionOr404(m[1], owner); const objective = text(body.objective, 'objective', 1200); const specification = document(body.specification);
      const draft = drafts.save({ sessionId: session.id, owner, objective, specification, sourceKind: 'operator_markdown', result: compileBrief({ objective, specification }) });
      store.event(session.id, owner, 'DIRECTOR_DRAFT_CREATED', { draft_id: draft.id, revision: draft.revision, status: draft.status, plan_sha: draft.plan_sha, provider_invocations: 0 });
      return send(res, 201, { draft, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/drafts\/import$/.exec(path))) {
      only(body, ['plan']); const session = sessionOr404(m[1], owner);
      if (!body.plan || typeof body.plan !== 'object' || Array.isArray(body.plan)) throw new ApiError(400, 'PLAN_INVALID', 'Plan v2 inválido.');
      const result = importPlan(body.plan); const draft = drafts.save({ sessionId: session.id, owner, objective: result.objective, specification: JSON.stringify(body.plan), sourceKind: 'operator_import', result });
      store.event(session.id, owner, 'DIRECTOR_PLAN_IMPORTED', { draft_id: draft.id, revision: draft.revision, status: draft.status, plan_sha: draft.plan_sha, provider_invocations: 0 });
      return send(res, 201, { draft, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/generative-drafts$/.exec(path))) {
      only(body, ['objective', 'specification', 'provider', 'model', 'budget', 'authorization', 'mode']); const session = sessionOr404(m[1], owner);
      if (body.mode !== 'offline_fixture') throw new ApiError(409, 'ORCH_M05B5_INFERENCE_DISABLED', 'La inferencia real no está autorizada en B5-A.');
      const project = sessionProject(session); const git = project?.status === 'AVAILABLE' ? { id: project.id, git_sha: project.repo.head } : null;
      let result;
      try { result = generateOfflineFixture({ objective: text(body.objective, 'objective', 1200), specification: document(body.specification), provider: body.provider, model: body.model, budget: body.budget, authorization: body.authorization, project: git }); }
      catch (error) { throw new ApiError(422, error.message.replace(/^ORCH_M05B5_/, 'ORCH_M05B5_'), 'La planificación de prueba fue rechazada por el contrato.'); }
      const draft = drafts.save({ sessionId: session.id, owner, objective: result.objective, specification: body.specification, sourceKind: 'offline_fixture', result });
      store.event(session.id, owner, 'DIRECTOR_OFFLINE_FIXTURE_CREATED', { draft_id: draft.id, revision: draft.revision, status: draft.status, plan_sha: draft.plan_sha, specification_sha: result.planning.specification_sha, provider: result.planning.provider, model: result.planning.model, provider_invocations: 0 });
      return send(res, 201, { draft, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/supervised$/.exec(path))) {
      only(body, ['draft_id']); const session = sessionOr404(m[1], owner); const draft = drafts.get(body.draft_id, session.id, owner); const project = sessionProject(session);
      if (!draft?.plan || draft.status !== 'VALID') throw new ApiError(422, 'NEEDS_INPUT', 'Se necesita un Plan v2 válido.');
      if (!project || project.status !== 'AVAILABLE' || !project.repo.head || !project.head_matches) throw new ApiError(422, 'PROJECT_BASELINE_MISSING', 'Selecciona un proyecto desechable registrado con HEAD verificable.');
      try { const workflow = supervised.prepare({ sessionId: session.id, owner, projectId: project.id, objective: draft.objective, plan: draft.plan, specificationSha: draft.source_sha, baseSha: project.repo.head }); store.event(session.id, owner, 'SUPERVISED_WORKFLOW_PREPARED', { workflow_id: workflow.id, project_id: project.id, plan_sha: workflow.plan_sha, provider_invocations: 0 }); return send(res, 201, { workflow, provider_invocations: 0 }); } catch (error) { throw new ApiError(422, error.message, 'El flujo supervisado fue rechazado.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/m0\/prepare$/.exec(path))) {
      only(body, ['draft_id', 'task_id']); const session = sessionOr404(m[1], owner); const coordinator = m0(session, owner, body.draft_id, body.task_id);
      try { return send(res, 201, { execution: coordinator.prepare({ plan: drafts.get(body.draft_id, session.id, owner).plan, taskId: body.task_id }), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'La demostración ya existe o fue rechazada.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/m0\/approve$/.exec(path))) {
      only(body, ['draft_id', 'task_id', 'plan_sha', 'base_sha']); const session = sessionOr404(m[1], owner); security.requireOperator(cid); const coordinator = m0(session, owner, body.draft_id, body.task_id); const task = coordinator.state?.plan.tasks.find(value => value.id === body.task_id);
      try { return send(res, 200, { execution: coordinator.approve({ token: 'I_AUTHORIZE_ORCHESTOR_EXECUTION', plan_sha: body.plan_sha, base_sha: body.base_sha, task_id: body.task_id, provider: task?.provider.name, model: task?.provider.model, budget: task?.provider.budget }), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'La aprobación exacta fue rechazada.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/m0\/(start|cancel)$/.exec(path))) {
      only(body, ['draft_id', 'task_id']); const session = sessionOr404(m[1], owner); security.requireOperator(cid); const coordinator = m0(session, owner, body.draft_id, body.task_id);
      try { const execution = m[2] === 'start' ? await coordinator.start() : coordinator.cancel(); return send(res, 200, { execution, provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'La acción simulada fue rechazada.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/m0\/workflow\/(prepare|approve|start)$/.exec(path))) {
      const session = sessionOr404(m[1], owner); security.requireOperator(cid);
      if (m[2] === 'prepare') { only(body, ['draft_id']); const value = workflow(session, owner, body.draft_id); try { return send(res, 201, { workflow: await value.prepare(), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'El flujo simulado fue rechazado.'); } }
      if (m[2] === 'approve') { only(body, ['draft_id', 'plan_sha', 'base_sha']); const value = workflow(session, owner, body.draft_id); try { return send(res, 200, { workflow: await value.approve({ status: 'APPROVED', plan_sha: body.plan_sha, base_sha: body.base_sha }), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'La aprobación exacta fue rechazada.'); } }
      only(body, ['draft_id']); const value = workflow(session, owner, body.draft_id); try { return send(res, 200, { workflow: await value.start(), provider_invocations: 0 }); } catch (error) { throw new ApiError(409, error.message, 'El flujo simulado fue rechazado.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/supervised\/reports\/([a-z0-9-]+)$/.exec(path))) {
      only(body, ['report']); const session = sessionOr404(m[1], owner); const project = sessionProject(session);
      if (!project || project.status !== 'AVAILABLE' || !project.repo.head) throw new ApiError(422, 'PROJECT_BASELINE_MISSING', 'El proyecto desechable no está disponible.');
      try { const workflow = supervised.report({ sessionId: session.id, owner, taskId: m[2], report: body.report, currentSha: project.repo.head }); store.event(session.id, owner, 'SUPERVISED_EXTERNAL_RUN_REPORTED', { task_id: m[2], provider_invocations: 0 }); return send(res, 201, { workflow, provider_invocations: 0 }); } catch (error) { throw new ApiError(422, error.message, 'El informe externo fue rechazado.'); }
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/supervised\/review\/([a-z0-9-]+)$/.exec(path))) {
      only(body, ['state', 'commit_sha']); const session = sessionOr404(m[1], owner);
      try { const workflow = supervised.review({ sessionId: session.id, owner, taskId: m[2], state: body.state, commitSha: body.commit_sha }); return send(res, 201, { workflow, provider_invocations: 0 }); } catch (error) { throw new ApiError(422, error.message, 'La revisión del operador fue rechazada.'); }
    }
    if (method === 'PUT' && (m = /^\/api\/sessions\/([^/]+)\/project$/.exec(path))) {
      only(body, ['project_id']); sessionOr404(m[1], owner);
      const projectId = body.project_id === null ? null : projectOr404(body.project_id).id;
      const session = store.selectProject(m[1], owner, projectId);
      return send(res, 200, { session, project: sessionProject(session) });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/messages$/.exec(path))) {
      only(body, ['text']); const session = sessionOr404(m[1], owner); const message = text(body.text, 'text', 2000);
      const project = sessionProject(session); const isolation = isolationStatus();
      const reply = store.transaction(() => {
        const user = store.addMessage(session.id, owner, 'user', message);
        const objective = classify(message) === 'objective' ? store.addObjective(session.id, owner, message) : null;
        const answer = store.addMessage(session.id, owner, 'orchestor', respond({ text: message, session, project, providers: registry.view(), isolation, objective,
          liveModes: { single: liveRunner.single.enabled === true, mission: liveRunner.mission.enabled === true, gravityCodex: typeof liveRunner.mission.gravityCodexManifest === 'string' && Boolean(liveRunner.mission.gravityCodexManifest) } }));
        return { messages: [user, answer], objective };
      });
      return send(res, 201, { ...reply, provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/sessions\/([^/]+)\/runs$/.exec(path))) {
      only(body, ['text', 'project_id', 'provider', 'mode']); const session = sessionOr404(m[1], owner);
      const projectId = body.project_id; const provider = body.provider ?? 'codex'; const mode = body.mode ?? 'single';
      if (!['single', 'mission', 'gravity-codex', 'phased'].includes(mode)) throw new ApiError(400, 'FIELD_INVALID', 'Campo mode inválido.');
      // Every real provider mode requires the operator policy before a project is read or work is started.
      security.requireOperator(cid);
      if (mode === 'phased') {
        const rejected = objectiveRejection(body.text);
        if (rejected) throw new ApiError(400, rejected.code, rejected.code === 'OBJECTIVE_TOO_LONG'
          ? `La orden tiene ${rejected.detail.length} caracteres; el máximo es ${rejected.detail.max}. Acórtala y vuelve a enviarla.`
          : `La orden debe tener entre ${rejected.detail.min} y ${rejected.detail.max} caracteres, sin espacios al borde ni caracteres de control.`, rejected.detail);
      }
      const prompt = text(body.text, 'text', 2000);
      if (typeof projectId !== 'string') throw new ApiError(400, 'PROJECT_REQUIRED', 'Selecciona un proyecto desechable.');
      store.addMessage(session.id, owner, 'user', prompt); store.addObjective(session.id, owner, prompt);
      try {
        const run = liveRunner.start({ projectId, provider, mode, text: prompt, owner, sessionId: session.id, onFinish: event => {
          const result = event.result ?? {};
          if (result.mode === 'mission' || result.mode === 'gravity-codex' || mode !== 'single') {
            const modules = result.modules?.modules?.map(module => module.id) ?? [];
            store.addMessage(session.id, owner, 'orchestor', `Misión ${event.status}${result.mission_reason ? ` (${result.mission_reason})` : ''}. Supervisor: ${result.supervisor ?? '—'}. Implementadores: ${(result.implementers ?? []).join(', ') || '—'}. Auditor independiente: ${result.auditor ?? '—'}. Candidato: ${result.candidate?.candidate_sha?.slice(0, 12) ?? '—'}. Archivos: ${(result.changed_files ?? []).join(', ') || 'ninguno'}. Pruebas finales: ${result.tests?.final ? `${result.tests.final.passed}/${result.tests.final.total}` : '—'}. Auditoría: ${result.audit?.verdict ?? '—'}. Módulos: ${modules.join(', ') || 'ninguno'}. Invocaciones: ${event.provider_invocations}.${result.error ? ` Error: ${result.error}` : ''}`);
            return;
          }
          store.addMessage(session.id, owner, 'orchestor', `Ejecución ${event.status}. Proveedores: ${result.implementer ?? '—'} → ${result.auditor ?? '—'}. Cambios aprobados por alcance: ${(result.changed_files ?? []).join(', ') || 'ninguno'}. Pruebas finales: ${result.tests?.final?.exit_code === 0 ? 'PASS' : 'FAIL'}. Auditoría independiente: ${result.audit_passed ? 'PASS' : 'FAIL'}.${result.scope_violations?.length ? ` Violaciones de alcance: ${JSON.stringify(result.scope_violations)}.` : ''}`);
        } });
        return send(res, 202, { run_id: run.id, status: run.status, project_id: run.projectId, provider_invocations: liveRunner.providerInvocations });
      } catch (error) { throw new ApiError(422, error.message, 'Selecciona un proyecto desechable disponible.'); }
    }
    if (method === 'POST' && (m = /^\/api\/runs\/([0-9a-f-]+)\/cancel$/.exec(path))) {
      only(body, []); const run = liveRunner.runs.get(m[1]); if (!run || run.owner !== owner) throw new ApiError(404, 'RUN_NOT_FOUND', 'La ejecución no existe.');
      security.requireOperator(cid);
      if (!liveRunner.cancel(run.id)) throw new ApiError(409, 'RUN_NOT_ACTIVE', 'La ejecución ya terminó.');
      return send(res, 200, { run_id: run.id, status: run.status, provider_invocations: liveRunner.providerInvocations });
    }
    if (method === 'POST' && (m = /^\/api\/providers\/([^/]+)\/discover$/.exec(path))) {
      only(body, ['session_id']); if (!PROVIDERS[m[1]]) throw new ApiError(404, 'PROVIDER_UNKNOWN', 'Proveedor desconocido.');
      const sessionId = optionalSession(body, owner); const cli = await registry.discover(m[1]);
      if (sessionId) store.event(sessionId, owner, 'PROVIDER_DISCOVERY', { provider: m[1], status: cli.status, version: cli.version ?? null, reason: cli.reason ?? null, inference: 'NOT_RUN' });
      return send(res, 200, { providers: registry.view(), provider_invocations: 0 });
    }
    if (method === 'POST' && (m = /^\/api\/projects\/([^/]+)\/(approve-plan|next|verify)$/.exec(path))) {
      const entry = projectOr404(m[1]); security.requireOperator(cid);
      if (m[2] === 'approve-plan') {
        only(body, ['plan_sha', 'base_sha', 'token', 'session_id']);
        const input = { plan_sha: text(body.plan_sha, 'plan_sha', 64), base_sha: text(body.base_sha, 'base_sha', 40), token: text(body.token, 'token', 64) };
        const out = engineAction(optionalSession(body, owner), owner, entry, 'ENGINE_PLAN_APPROVAL', () => engineOps.approvePlan(entry, input));
        return send(res, 200, { receipt: out.result, project: out.project, provider_invocations: 0 });
      }
      only(body, ['session_id']);
      const out = engineAction(optionalSession(body, owner), owner, entry, m[2] === 'next' ? 'ENGINE_NEXT_TASK' : 'ENGINE_VERIFY', () => engineOps[m[2]](entry));
      return send(res, 200, { result: out.result, project: out.project, provider_invocations: 0 });
    }
    throw new ApiError(404, 'NOT_FOUND', 'Ruta no encontrada.');
  }

  function serveStatic(req, res, url) {
    if (!dist || (req.method !== 'GET' && req.method !== 'HEAD')) { res.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' }); return res.end('Not found'); }
    let decoded; try { decoded = decodeURIComponent(url.pathname); } catch { res.writeHead(400); return res.end(); }
    let file = resolve(dist, `.${decoded}`);
    const rel = relative(dist, file);
    if (decoded.includes('\0') || rel.startsWith('..') || rel.includes(`..${sep}`)) { res.writeHead(400); return res.end(); }
    if (!existsSync(file) || !statSync(file).isFile()) file = join(dist, 'index.html');
    if (realpathSync(file) !== file) { res.writeHead(404); return res.end(); }
    const immutable = file.includes(`${sep}assets${sep}`);
    res.writeHead(200, { 'Content-Type': TYPES[extname(file)] ?? 'application/octet-stream', 'Cache-Control': immutable ? 'public, max-age=31536000, immutable' : 'no-cache', 'X-Content-Type-Options': 'nosniff', 'Referrer-Policy': 'no-referrer', 'Content-Security-Policy': CSP, 'X-Frame-Options': 'DENY' });
    res.end(req.method === 'HEAD' ? undefined : readFileSync(file));
  }

  const server = createServer(async (req, res) => {
    try {
      security.checkRequest(req);
      const url = new URL(req.url ?? '/', 'http://127.0.0.1');
      if (url.pathname.startsWith('/api/')) await api(req, res, url); else serveStatic(req, res, url);
    } catch (error) {
      if (res.headersSent) return res.destroy();
      if (error instanceof ApiError) return send(res, error.status, { error: { code: error.code, message: error.publicMessage, ...(error.detail ? { detail: error.detail } : {}) } });
      send(res, 500, { error: { code: 'ORCH_M05B3_UNEXPECTED', message: 'Error interno del servidor local.' } });
    }
  });
  server.requestTimeout = 15_000; server.headersTimeout = 10_000; server.keepAliveTimeout = 5_000;
  server.on('close', () => { supervised.close(); drafts.close(); store.close(); });
  // Live runs end first (killing provider groups, persisting their terminal chat
  // message, and closing their SSE streams); only then can the server close.
  const shutdown = async () => { await liveRunner.shutdown(); await new Promise(resolve => server.close(() => resolve())); };
  return { server, store, guard: security, providers: registry, liveRunner, shutdown };
}
