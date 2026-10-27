// Loopback request guard: Host allowlist (DNS-rebinding), Origin allowlist,
// per-browser client cookie, HMAC-bound CSRF header on every mutation, an
// operator pairing code for sensitive engine actions, and bounded JSON bodies.
import { createHmac, randomBytes, timingSafeEqual } from 'node:crypto';

export const MAX_BODY_BYTES = 16 * 1024;
export const CSRF_HEADER = 'x-orchestor-csrf';
const COOKIE = 'orch_cid';
const CID = /^[A-Za-z0-9_-]{43}$/;

export class ApiError extends Error {
  constructor(status, code, message, detail = null) { super(code); this.status = status; this.code = code; this.publicMessage = message; this.detail = detail; }
}

const safeEqual = (a, b) => { const x = Buffer.from(String(a)); const y = Buffer.from(String(b)); return x.length === y.length && timingSafeEqual(x, y); };

export function cookies(req) {
  const out = {};
  for (const part of (req.headers.cookie ?? '').split(';')) { const i = part.indexOf('='); if (i > 0) out[part.slice(0, i).trim()] = part.slice(i + 1).trim(); }
  return out;
}

/**
 * Local test opt-in: ORCHESTOR_LOCAL_NO_OPERATOR_CODE=1 on the command line of one API process skips the operator
 * pairing code for that process only. It is refused unless the server binds to loopback (127.0.0.1 or ::1); any
 * value other than "1" is refused. Host, Origin, client-cookie, CSRF and provider authentication are unaffected.
 */
export const LOCAL_OPERATOR_BYPASS_ENV = 'ORCHESTOR_LOCAL_NO_OPERATOR_CODE';
const LOOPBACK_ADDRESSES = new Set(['127.0.0.1', '::1']);
export const isLoopbackAddress = address => LOOPBACK_ADDRESSES.has(address);
export function localOperatorBypass(env = process.env, bindAddress) {
  const value = env[LOCAL_OPERATOR_BYPASS_ENV];
  if (value === undefined || value === '') return false;
  if (value !== '1') throw new Error('ORCHESTOR_LOCAL_NO_OPERATOR_CODE_INVALID');
  if (!isLoopbackAddress(bindAddress)) throw new Error('ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK');
  return true;
}
const LOOPBACK_HOSTNAMES = new Set(['127.0.0.1', '[::1]', 'localhost']);

export class Guard {
  constructor({ allowedOrigins, pairingCode, secret = randomBytes(32), operatorBypass = false }) {
    this.allowedOrigins = new Set(allowedOrigins);
    this.allowedHosts = new Set(allowedOrigins.map(origin => new URL(origin).host));
    // Without the operator code, only loopback browsers may reach the API at all.
    if (operatorBypass === true && allowedOrigins.some(origin => !LOOPBACK_HOSTNAMES.has(new URL(origin).hostname))) throw new Error('ORCHESTOR_LOCAL_NO_OPERATOR_CODE_REQUIRES_LOOPBACK');
    this.operatorBypass = operatorBypass === true;
    this.secret = secret; this.pairingCode = pairingCode;
    this.paired = new Set(); this.attempts = new Map(); this.failures = [];
  }
  csrfFor(cid) { return createHmac('sha256', this.secret).update(`orchestor.csrf/v1\n${cid}`).digest('base64url'); }

  /** Every request: Host must be ours; a present Origin must be ours; no cross-site fetches. */
  checkRequest(req) {
    if (!this.allowedHosts.has(req.headers.host ?? '')) throw new ApiError(421, 'HOST_REJECTED', 'Host no permitido.');
    const origin = req.headers.origin;
    if (origin !== undefined && !this.allowedOrigins.has(origin)) throw new ApiError(403, 'ORIGIN_REJECTED', 'Origen no permitido.');
    const site = req.headers['sec-fetch-site'];
    if (site !== undefined && !['same-origin', 'none'].includes(site)) throw new ApiError(403, 'CROSS_SITE_REJECTED', 'Solicitud entre sitios rechazada.');
  }
  client(req) { const cid = cookies(req)[COOKIE]; return cid && CID.test(cid) ? cid : null; }
  /** Issues (or keeps) the browser client cookie and returns its CSRF token. */
  bootstrap(req, res) {
    let cid = this.client(req);
    if (!cid) { cid = randomBytes(32).toString('base64url'); res.setHeader('Set-Cookie', `${COOKIE}=${cid}; Path=/api; HttpOnly; SameSite=Strict`); }
    return { cid, csrf: this.csrfFor(cid), paired: this.operatorBypass || this.paired.has(cid) };
  }
  requireClient(req) { const cid = this.client(req); if (!cid) throw new ApiError(401, 'CLIENT_REQUIRED', 'Recarga la página para iniciar el cliente local.'); return cid; }
  requireMutation(req) {
    if (!this.allowedOrigins.has(req.headers.origin ?? '')) throw new ApiError(403, 'ORIGIN_REQUIRED', 'Las mutaciones exigen un origen permitido.');
    const cid = this.requireClient(req);
    const token = req.headers[CSRF_HEADER];
    if (typeof token !== 'string' || !safeEqual(token, this.csrfFor(cid))) throw new ApiError(403, 'CSRF_REJECTED', 'Token CSRF inválido. Recarga la página.');
    if (!/^application\/json(;|$)/i.test(req.headers['content-type'] ?? '')) throw new ApiError(415, 'JSON_REQUIRED', 'Se requiere application/json.');
    return cid;
  }
  get operatorAuth() { return this.operatorBypass ? 'DISABLED_LOCAL' : 'PAIRING_CODE'; }
  requireOperator(cid) { if (this.operatorBypass) return; if (!this.paired.has(cid)) throw new ApiError(403, 'PAIRING_REQUIRED', 'Esta acción exige el código de operador que muestra la terminal del servidor.'); }
  pair(cid, code) {
    // Per-client limit, plus a global cap because new client cookies are cheap to mint.
    const now = Date.now(); const window = (this.attempts.get(cid) ?? []).filter(t => now - t < 60_000);
    this.failures = this.failures.filter(t => now - t < 60_000);
    if (window.length >= 5 || this.failures.length >= 20) throw new ApiError(429, 'PAIRING_RATE_LIMIT', 'Demasiados intentos. Espera un minuto.');
    window.push(now); this.attempts.set(cid, window);
    if (typeof code !== 'string' || !safeEqual(code.trim().toUpperCase(), this.pairingCode)) { this.failures.push(now); throw new ApiError(403, 'PAIRING_INVALID', 'Código de operador incorrecto.'); }
    this.paired.add(cid); this.attempts.delete(cid);
  }
}

export function readJson(req, { limit = MAX_BODY_BYTES, timeoutMs = 5_000 } = {}) {
  return new Promise((resolve, reject) => {
    const declared = Number(req.headers['content-length']);
    if (Number.isFinite(declared) && declared > limit) { reject(new ApiError(413, 'BODY_TOO_LARGE', 'Cuerpo demasiado grande.')); req.resume(); return; }
    let size = 0; const chunks = []; let done = false;
    const finish = (error, value) => { if (done) return; done = true; clearTimeout(timer); error ? reject(error) : resolve(value); };
    const timer = setTimeout(() => { finish(new ApiError(408, 'BODY_TIMEOUT', 'Tiempo de lectura agotado.')); req.destroy(); }, timeoutMs);
    // Past the limit the rest is drained and discarded; server.requestTimeout bounds slow senders.
    req.on('data', chunk => { size += chunk.length; if (size > limit) { chunks.length = 0; finish(new ApiError(413, 'BODY_TOO_LARGE', 'Cuerpo demasiado grande.')); } else chunks.push(chunk); });
    req.on('end', () => {
      if (done) return;
      let value; try { value = JSON.parse(Buffer.concat(chunks).toString('utf8') || '{}'); } catch { return finish(new ApiError(400, 'JSON_INVALID', 'JSON inválido.')); }
      if (!value || typeof value !== 'object' || Array.isArray(value)) return finish(new ApiError(400, 'JSON_INVALID', 'Se esperaba un objeto JSON.'));
      finish(null, value);
    });
    req.on('error', () => finish(new ApiError(400, 'BODY_ERROR', 'Error al leer el cuerpo.')));
  });
}

/**
 * Operator code of one API process. The operator may choose it at start-up (ORCHESTOR_OPERATOR_CODE, format
 * XXXX-XXXX, at least 4 distinct characters) so it never has to be read back from a terminal or log, and the
 * server then never prints it; otherwise a random code is generated and shown in the server terminal.
 */
export function operatorCode(env = process.env) {
  const chosen = env.ORCHESTOR_OPERATOR_CODE;
  if (chosen === undefined || chosen === '') return { code: newPairingCode(), chosen: false };
  const code = String(chosen).trim().toUpperCase();
  if (!/^[A-Z0-9]{4}-[A-Z0-9]{4}$/.test(code) || new Set(code.replace('-', '')).size < 4) throw new Error('ORCHESTOR_OPERATOR_CODE_INVALID');
  return { code, chosen: true };
}

export function newPairingCode() {
  const alphabet = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
  const bytes = randomBytes(8); let code = '';
  for (let i = 0; i < 8; i++) code += alphabet[bytes[i] % alphabet.length];
  return `${code.slice(0, 4)}-${code.slice(4)}`;
}
