import { test, expect } from "bun:test";
import { createDesignTransport, designError, type Invoker } from "./transport";

test("traduce conexión rechazada e indica cómo abrir la vista", async () => {
  const send = createDesignTransport(async () => { throw new Error("net::ERR_CONNECTION_REFUSED"); });
  await expect(send("proyecto", "navigate")).rejects.toThrow("No hay un servidor disponible");
  const message = designError("net::ERR_CONNECTION_REFUSED");
  expect(message).toContain("vuelve a abrir el proyecto");
  expect(message).toContain("terminal en la carpeta del proyecto");
  expect(message).not.toContain("ERR_CONNECTION_REFUSED");
  expect(designError("Otro error")).toBe("Otro error");
});
test("background polling cannot race input; cancellation and other projects remain responsive", async () => {
  const started: string[] = [];
  let release!: () => void;
  const gate = new Promise<void>((r) => (release = r));
  const invoke: Invoker = async <T>(
    _cmd: string,
    args?: Record<string, unknown>,
  ) => {
    const action = String(args?.action);
    started.push(`${(args?.data as any).project_id}:${action}`);
    if (action === "poll") await gate;
    return {} as T;
  };
  const send = createDesignTransport(invoke);
  const polling = send("one", "poll");
  await Promise.resolve();
  const input = send("one", "input");
  await send("one", "cancel");
  await send("two", "input");
  expect(started).not.toContain("one:input");
  expect(started).toContain("one:cancel");
  expect(started).toContain("two:input");
  release();
  await polling;
  await input;
  expect(started.at(-1)).toBe("one:input");
});
test("a failed browser operation does not poison the project queue", async () => {
  const invoke: Invoker = async <T>(
    _cmd: string,
    args?: Record<string, unknown>,
  ) => {
    if (args?.action === "navigate") throw new Error("Unavailable");
    return "ok" as T;
  };
  const send = createDesignTransport(invoke);
  await expect(send("p", "navigate")).rejects.toThrow("Unavailable");
  expect(await send("p", "refresh")).toBe("ok");
});

test("protection changes wait for navigation in the same project", async () => {
  const started: string[] = [];
  let release!: () => void;
  const gate = new Promise<void>(resolve => release = resolve);
  const send = createDesignTransport(async <T>(_cmd: string, args?: Record<string, unknown>) => {
    started.push(String(args?.action));
    if (args?.action === "navigate") await gate;
    return {} as T;
  });
  const navigation = send("project", "navigate");
  await Promise.resolve();
  const toggle = send("project", "protection_enabled", { enabled: false });
  const status = send("project", "protection_status");
  expect(started).toEqual(["navigate"]);
  release();
  await Promise.all([navigation, toggle, status]);
  expect(started).toEqual(["navigate", "protection_enabled", "protection_status"]);
});
