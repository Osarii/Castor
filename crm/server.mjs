import { createServer } from "node:http";
import { DatabaseSync } from "node:sqlite";
import { randomUUID, timingSafeEqual } from "node:crypto";
import { mkdirSync, readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = dirname(fileURLToPath(import.meta.url));
const types = ["bug", "recomendacion", "experiencia"];
const statuses = ["nuevo", "en_revision", "planificado", "resuelto", "cerrado"];
const priorities = ["baja", "media", "alta"];
class HttpError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}
function text(value, label, max, required = false) {
  if (value === undefined && !required) return "";
  if (typeof value !== "string")
    throw new HttpError(400, `${label}: valor inválido.`);
  const clean = value.trim();
  if (
    (required && !clean) ||
    clean.length > max ||
    /[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]/.test(clean)
  )
    throw new HttpError(
      400,
      `${label}: revisa el contenido (máximo ${max} caracteres).`,
    );
  return clean;
}
function choice(value, options) {
  if (!options.includes(value)) throw new HttpError(400, "Selección inválida.");
  return value;
}
async function body(req) {
  if (!/^application\/json(?:;|$)/i.test(req.headers["content-type"] ?? ""))
    throw new HttpError(415, "Envía datos en formato JSON.");
  const chunks = [];
  let size = 0;
  for await (const chunk of req) {
    size += chunk.length;
    if (size > 24000)
      throw new HttpError(413, "El reporte es demasiado grande.");
    chunks.push(chunk);
  }
  try {
    const value = JSON.parse(Buffer.concat(chunks).toString());
    if (!value || typeof value !== "object" || Array.isArray(value))
      throw Error();
    return value;
  } catch {
    throw new HttpError(400, "El contenido no es JSON válido.");
  }
}

export function createCrm({
  dbPath = join(root, ".data", "crm.sqlite"),
  adminToken,
  origin,
  clock = Date.now,
} = {}) {
  if (typeof adminToken !== "string" || adminToken.length < 32)
    throw new Error(
      "Define CRM_ADMIN_TOKEN con al menos 32 caracteres aleatorios.",
    );
  const expectedOrigin = new URL(origin ?? "http://127.0.0.1:4330").origin;
  if (dbPath !== ":memory:")
    mkdirSync(dirname(resolve(dbPath)), { recursive: true, mode: 0o700 });
  const db = new DatabaseSync(dbPath);
  db.exec(`PRAGMA journal_mode=WAL; PRAGMA busy_timeout=5000;
    CREATE TABLE IF NOT EXISTS reports (
      id TEXT PRIMARY KEY, kind TEXT NOT NULL, title TEXT NOT NULL, description TEXT NOT NULL,
      steps TEXT NOT NULL, expected TEXT NOT NULL, version TEXT NOT NULL, platform TEXT NOT NULL,
      name TEXT NOT NULL, email TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'nuevo',
      priority TEXT NOT NULL DEFAULT 'media', notes TEXT NOT NULL DEFAULT '',
      created_at TEXT NOT NULL, updated_at TEXT NOT NULL
    ); CREATE INDEX IF NOT EXISTS reports_created ON reports(created_at);`);
  const limits = new Map();
  const tokenBytes = Buffer.from(adminToken);
  function admin(req) {
    const candidate = Buffer.from(
      (req.headers.authorization ?? "").replace(/^Bearer /, ""),
    );
    if (
      candidate.length !== tokenBytes.length ||
      !timingSafeEqual(candidate, tokenBytes)
    )
      throw new HttpError(401, "La clave de gestión no es válida.");
  }
  const send = (res, code, data) => {
    res.writeHead(code, { "Content-Type": "application/json; charset=utf-8" });
    res.end(JSON.stringify(data));
  };
  const server = createServer(async (req, res) => {
    res.setHeader("Cache-Control", "no-store");
    res.setHeader("X-Content-Type-Options", "nosniff");
    res.setHeader("Referrer-Policy", "no-referrer");
    res.setHeader(
      "Content-Security-Policy",
      "default-src 'self'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'self'",
    );
    try {
      const url = new URL(req.url, expectedOrigin);
      if (req.headers.origin && req.headers.origin !== expectedOrigin)
        throw new HttpError(403, "Origen no permitido.");
      if (
        ["POST", "PATCH"].includes(req.method) &&
        req.headers.origin !== expectedOrigin
      )
        throw new HttpError(403, "Origen no permitido.");
      if (req.method === "GET" && url.pathname === "/health") {
        db.prepare("SELECT 1").get();
        return send(res, 200, { status: "ok" });
      }
      if (req.method === "POST" && url.pathname === "/api/reports") {
        // Trust the socket, never a user-supplied X-Forwarded-For header.
        const now = clock();
        for (const [key, entry] of limits)
          if (entry.until <= now) limits.delete(key);
        const key = req.socket.remoteAddress;
        const entry = limits.get(key) ?? { count: 0, until: now + 600000 };
        if (entry.count >= 10 || (!limits.has(key) && limits.size >= 10000)) {
          res.setHeader("Retry-After", "600");
          throw new HttpError(
            429,
            "Has enviado varios reportes. Inténtalo de nuevo en diez minutos.",
          );
        }
        entry.count++;
        limits.set(key, entry);
        const input = await body(req);
        const kind = choice(input.kind, types);
        const title = text(input.title, "Título", 160, true);
        const description = text(input.description, "Descripción", 5000, true);
        const steps = text(input.steps, "Pasos", 3000);
        const expected = text(input.expected, "Resultado esperado", 2000);
        const version = text(input.version, "Versión", 80);
        const platform = text(input.platform, "Sistema", 120);
        const name = text(input.name, "Nombre", 120);
        const email = text(input.email, "Correo", 254);
        if (email && !/^[^\s@]+@[^\s@]+\.[^\s@]+$/.test(email))
          throw new HttpError(400, "El correo no es válido.");
        if (email && input.consent !== true)
          throw new HttpError(
            400,
            "Autoriza el uso del correo para dar seguimiento o deja el correo vacío.",
          );
        const id = randomUUID();
        const date = new Date(now).toISOString();
        db.prepare(
          `INSERT INTO reports (id,kind,title,description,steps,expected,version,platform,name,email,created_at,updated_at) VALUES (?,?,?,?,?,?,?,?,?,?,?,?)`,
        ).run(
          id,
          kind,
          title,
          description,
          steps,
          expected,
          version,
          platform,
          name,
          email,
          date,
          date,
        );
        return send(res, 201, { id, status: "nuevo" });
      }
      if (url.pathname === "/api/admin/reports" && req.method === "GET") {
        admin(req);
        // Bound the response; pagination preserves access to older reports.
        const page = Math.max(
          1,
          Math.min(1000000, Number(url.searchParams.get("page")) || 1),
        );
        if (!Number.isInteger(page))
          throw new HttpError(400, "Página inválida.");
        const items = db
          .prepare(
            "SELECT * FROM reports ORDER BY created_at DESC, id DESC LIMIT 50 OFFSET ?",
          )
          .all((page - 1) * 50);
        return send(res, 200, {
          items,
          page,
          total: db.prepare("SELECT count(*) AS n FROM reports").get().n,
        });
      }
      const match = /^\/api\/admin\/reports\/([a-f0-9-]{36})$/.exec(
        url.pathname,
      );
      if (match && req.method === "PATCH") {
        admin(req);
        const input = await body(req);
        const status = choice(input.status, statuses);
        const priority = choice(input.priority, priorities);
        const notes = text(input.notes, "Notas", 5000);
        const updated = db
          .prepare(
            "UPDATE reports SET status=?, priority=?, notes=?, updated_at=? WHERE id=?",
          )
          .run(
            status,
            priority,
            notes,
            new Date(clock()).toISOString(),
            match[1],
          );
        if (!updated.changes) throw new HttpError(404, "El reporte no existe.");
        return send(res, 200, {
          item: db.prepare("SELECT * FROM reports WHERE id=?").get(match[1]),
        });
      }
      const assets = {
        "/": ["index.html", "text/html"],
        "/admin": ["admin.html", "text/html"],
        "/app.js": ["app.js", "text/javascript"],
        "/styles.css": ["styles.css", "text/css"],
      };
      if (req.method === "GET" && assets[url.pathname]) {
        const [file, type] = assets[url.pathname];
        res.writeHead(200, { "Content-Type": `${type}; charset=utf-8` });
        return res.end(readFileSync(join(root, "public", file)));
      }
      throw new HttpError(404, "No encontrado.");
    } catch (error) {
      if (!res.headersSent)
        send(res, error.status ?? 500, {
          error: error.status
            ? error.message
            : "No pudimos completar la operación. Inténtalo de nuevo.",
        });
      else res.end();
    }
  });
  server.requestTimeout = 15000;
  server.headersTimeout = 10000;
  return {
    server,
    close: () =>
      new Promise((resolve, reject) => {
        server.close((error) => {
          db.close();
          error ? reject(error) : resolve();
        });
        server.closeIdleConnections();
      }),
  };
}

if (
  process.argv[1] &&
  resolve(process.argv[1]) === fileURLToPath(import.meta.url)
) {
  const port = Number(process.env.CRM_PORT ?? 4330);
  if (!Number.isInteger(port) || port < 1024 || port > 65535)
    throw new Error("CRM_PORT inválido.");
  const crm = createCrm({
    dbPath: process.env.CRM_DB,
    adminToken: process.env.CRM_ADMIN_TOKEN,
    origin: process.env.CRM_ORIGIN ?? `http://127.0.0.1:${port}`,
  });
  crm.server.listen(port, process.env.CRM_HOST ?? "127.0.0.1", () =>
    console.log(`Castor CRM listo en el puerto ${port}`),
  );
  for (const signal of ["SIGINT", "SIGTERM"])
    process.once(signal, () => crm.close().then(() => process.exit(0)));
}
