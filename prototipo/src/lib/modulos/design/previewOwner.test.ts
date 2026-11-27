import { expect, test } from "bun:test";
import { createPreviewOwner } from "./previewOwner";
import { createDesignTransport } from "./transport";

test("un desmontaje espera su apertura y solo cierra su propietario, aunque otra vista ya abrió", async () => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => release = resolve);
  let owner = "";
  const closed: string[] = [];
  let opens = 0;
  const send = async <T>(_project: string, action: string, data?: Record<string, unknown>): Promise<T> => {
    if (action === "open") {
      const first = ++opens === 1;
      owner = String(data?.preview_id);
      if (first) await gate;
      return {} as T;
    }
    if (action === "close") {
      closed.push(String(data?.preview_id));
      if (owner === data?.preview_id) owner = "";
    }
    return [] as T;
  };
  const old = createPreviewOwner(send);
  const opening = old.open("proyecto", "/repo", "cdp");
  const oldId = owner;
  old.dispose();
  const fresh = createPreviewOwner(send);
  await fresh.open("proyecto", "/repo", "cdp");
  const newId = owner;
  release();
  expect(await opening).toBeNull();
  await Promise.resolve();
  expect(closed).toEqual([oldId]);
  expect(owner).toBe(newId);
  fresh.dispose();
  await Promise.resolve();
  expect(owner).toBe("");
  expect(await old.open("proyecto", "/repo", "cdp")).toBeNull();
});

test("el cambio de proyecto cierra el anterior y permite reabrir tras caducar", async () => {
  const events: string[] = [];
  const preview = createPreviewOwner(async <T>(project: string, action: string) => {
    events.push(`${project}:${action}`);
    return (action === "open" ? { server_running: true, agent: { status: "running" } } : []) as T;
  });
  await preview.open("a", "/repo", "cdp");
  await preview.open("b", "/otro", "cdp");
  expect(events).toContain("a:close");
  preview.release();
  const reopened = await preview.open("b", "/otro", "cdp");
  expect(reopened?.restored.server_running).toBe(true);
  expect(reopened?.restored.agent?.status).toBe("running");
  preview.dispose();
});

test("un error de apertura o de metadatos también libera la vista que alcanzó a abrirse", async () => {
  for (const failing of ["open", "files"]) {
    const events: string[] = [];
    const preview = createPreviewOwner(async <T>(_project: string, action: string) => {
      events.push(action);
      if (action === failing) throw new Error("fallo simulado");
      return {} as T;
    });
    await expect(preview.open("a", "/repo", "cdp")).rejects.toThrow("fallo simulado");
    await Promise.resolve();
    expect(events).toContain("close");
    preview.dispose();
  }
});

test("el transporte ordena aperturas en vuelo y un close tardío respeta la vista nueva", async () => {
  let release!: () => void;
  const gate = new Promise<void>(resolve => release = resolve);
  let owner = "", opens = 0;
  const send = createDesignTransport(async <T>(_command: string, args?: Record<string, unknown>) => {
    const data = args?.data as Record<string, unknown>;
    if (args?.action === "open") {
      if (++opens === 1) await gate;
      owner = String(data.preview_id);
    } else if (args?.action === "close" && owner === data.preview_id) owner = "";
    return {} as T;
  });
  const old = createPreviewOwner(send), fresh = createPreviewOwner(send);
  const pending = old.open("a", "/repo", "cdp");
  old.dispose();
  const next = fresh.open("a", "/repo", "cdp");
  await Promise.resolve();
  expect(opens).toBe(1);
  release();
  expect(await pending).toBeNull();
  expect(await next).not.toBeNull();
  expect(owner).not.toBe("");
  fresh.dispose();
  await Promise.resolve();
  await send("a", "poll");
  expect(owner).toBe("");
});
