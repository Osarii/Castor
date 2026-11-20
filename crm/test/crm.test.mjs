import test from "node:test";
import assert from "node:assert/strict";
import { mkdtempSync, rmSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { createCrm } from "../server.mjs";
const token = "test-only-admin-token-at-least-32-chars";
const origin = "http://127.0.0.1:4330";
async function start(dataFile) {
  const temporary = dataFile
    ? null
    : mkdtempSync(join(tmpdir(), "castor-crm-test-"));
  const crm = createCrm({
    adminToken: token,
    dataFile: dataFile ?? join(temporary, "reports.json"),
    origin,
  });
  await new Promise((resolve) => crm.server.listen(0, "127.0.0.1", resolve));
  const base = `http://127.0.0.1:${crm.server.address().port}`;
  return {
    ...crm,
    close: async () => {
      await crm.close();
      if (temporary) rmSync(temporary, { recursive: true, force: true });
    },
    call: (path, { method = "GET", data, auth = false, from = origin } = {}) =>
      fetch(base + path, {
        method,
        headers: {
          Origin: from,
          "Content-Type": "application/json",
          ...(auth ? { Authorization: `Bearer ${token}` } : {}),
        },
        ...(data !== undefined ? { body: JSON.stringify(data) } : {}),
      }),
  };
}
const report = {
  kind: "bug",
  title: "No abre proyecto",
  description: "Al abrir mi proyecto se cierra Castor.",
  steps: "Abrir y seleccionar un proyecto",
  expected: "Ver el proyecto",
  version: "0.5",
  platform: "Linux",
  name: "Ana",
  email: "ana@example.test",
  consent: true,
};

test("report → private inbox → triage → restart preserves records and notes", async () => {
  const dir = mkdtempSync(join(tmpdir(), "castor-crm-"));
  const dataFile = join(dir, "reports.json");
  let crm;
  try {
    crm = await start(dataFile);
    const submitted = await crm.call("/api/reports", {
      method: "POST",
      data: report,
    });
    assert.equal(submitted.status, 201);
    const { id } = await submitted.json();
    assert.match(id, /^[0-9a-f-]{36}$/);
    assert.equal((await crm.call("/api/admin/reports")).status, 401);
    assert.equal(
      (
        await crm.call(`/api/admin/reports/${id}`, {
          method: "PATCH",
          data: { status: "resuelto", priority: "alta", notes: "Privado" },
        })
      ).status,
      401,
    );
    const list = await (
      await crm.call("/api/admin/reports", { auth: true })
    ).json();
    assert.equal(list.total, 1);
    assert.equal(list.items[0].email, report.email);
    const patch = await crm.call(`/api/admin/reports/${id}`, {
      auth: true,
      method: "PATCH",
      data: {
        status: "en_revision",
        priority: "alta",
        notes: "Pendiente de reproducción",
      },
    });
    assert.equal(patch.status, 200);
    await crm.close();
    crm = await start(dataFile);
    const saved = await (
      await crm.call("/api/admin/reports", { auth: true })
    ).json();
    assert.equal(saved.items[0].status, "en_revision");
    assert.equal(saved.items[0].notes, "Pendiente de reproducción");
    assert.equal((await crm.call(`/api/reports/${id}`)).status, 404);
  } finally {
    if (crm) await crm.close();
    rmSync(dir, { recursive: true, force: true });
  }
});

test("validates input, consent, origin, admin updates, size, and literal special characters", async () => {
  const crm = await start();
  try {
    for (const data of [
      { ...report, title: "" },
      { ...report, kind: "other" },
      { ...report, consent: false },
      { ...report, email: "wrong" },
      [],
    ])
      assert.equal(
        (await crm.call("/api/reports", { method: "POST", data })).status,
        400,
      );
    assert.equal(
      (
        await crm.call("/api/reports", {
          method: "POST",
          data: report,
          from: "https://evil.test",
        })
      ).status,
      403,
    );
    assert.equal(
      (
        await crm.call("/api/reports", {
          method: "POST",
          data: { ...report, description: "x".repeat(25000) },
        })
      ).status,
      413,
    );
    const accepted = await crm.call("/api/reports", {
      method: "POST",
      data: {
        ...report,
        title: 'Caracteres especiales: < > & "',
        description: "<img src=x onerror=alert(1)>",
      },
    });
    assert.equal(accepted.status, 201);
    const { id } = await accepted.json();
    assert.equal(
      (
        await crm.call(`/api/admin/reports/${id}`, {
          auth: true,
          method: "PATCH",
          data: { status: "bogus", priority: "alta" },
        })
      ).status,
      400,
    );
    assert.equal(
      (
        await crm.call(
          "/api/admin/reports/00000000-0000-0000-0000-000000000000",
          {
            auth: true,
            method: "PATCH",
            data: { status: "cerrado", priority: "baja" },
          },
        )
      ).status,
      404,
    );
    assert.equal(
      (await (await crm.call("/api/admin/reports", { auth: true })).json())
        .total,
      1,
    );
  } finally {
    await crm.close();
  }
});

test("accepts anonymous ideas and experiences, limits submissions, and serves pages with CSP", async () => {
  const crm = await start();
  try {
    for (let i = 0; i < 10; i++)
      assert.equal(
        (
          await crm.call("/api/reports", {
            method: "POST",
            data: {
              kind: i % 2 ? "experiencia" : "recomendacion",
              title: "Idea",
              description: "Mejorar la búsqueda",
            },
          })
        ).status,
        201,
      );
    const denied = await crm.call("/api/reports", {
      method: "POST",
      data: report,
    });
    assert.equal(denied.status, 429);
    assert.equal(denied.headers.get("retry-after"), "600");
    const page = await crm.call("/");
    assert.equal(page.status, 200);
    assert.match(
      page.headers.get("content-security-policy"),
      /script-src 'self'/,
    );
    assert.match(await page.text(), /report-form/);
    assert.equal((await crm.call("/admin")).status, 200);
    assert.equal(
      (
        await (
          await crm.call("/api/admin/reports?page=2", { auth: true })
        ).json()
      ).items.length,
      0,
    );
  } finally {
    await crm.close();
  }
});

test("refuses startup without a suitable management key", () => {
  assert.throws(() => createCrm({ adminToken: "short" }), /CRM_ADMIN_TOKEN/);
});

test("rejects corrupt or unknown files without overwriting their contents", () => {
  const dir = mkdtempSync(join(tmpdir(), "castor-crm-invalid-"));
  const dataFile = join(dir, "reports.json");
  try {
    for (const value of [
      "not JSON",
      '{"version":99,"reports":[]}',
      '{"version":1,"reports":[{}]}',
    ]) {
      writeFileSync(dataFile, value);
      assert.throws(() => createCrm({ adminToken: token, dataFile }));
      assert.equal(readFileSync(dataFile, "utf8"), value);
    }
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});

test("concurrent submissions preserve every accepted report in the JSON file", async () => {
  const dir = mkdtempSync(join(tmpdir(), "castor-crm-concurrent-"));
  const dataFile = join(dir, "reports.json");
  const crm = await start(dataFile);
  try {
    const results = await Promise.all(
      Array.from({ length: 8 }, (_, i) =>
        crm.call("/api/reports", {
          method: "POST",
          data: { ...report, title: `Reporte ${i}` },
        }),
      ),
    );
    assert.ok(results.every((result) => result.status === 201));
    const data = JSON.parse(readFileSync(dataFile, "utf8"));
    assert.equal(data.version, 1);
    assert.equal(data.reports.length, 8);
    assert.equal(new Set(data.reports.map((item) => item.id)).size, 8);
    assert.equal((await crm.call("/health")).status, 200);
    writeFileSync(dataFile, "corrupt");
    assert.equal((await crm.call("/health")).status, 500);
    assert.equal(
      (await crm.call("/api/reports", { method: "POST", data: report })).status,
      500,
    );
    assert.equal(readFileSync(dataFile, "utf8"), "corrupt");
  } finally {
    await crm.close();
    rmSync(dir, { recursive: true, force: true });
  }
});
