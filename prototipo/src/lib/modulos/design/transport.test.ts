import { test, expect } from "bun:test";
import { createDesignTransport, type Invoker } from "./transport";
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
