import { test, expect } from "bun:test";
import { BrowserInputQueue, type BrowserInput } from "./inputQueue";
test("rapid typing and scrolling use one request per batch and preserve editing order", async () => {
  const sent: BrowserInput[] = [];
  let complete!: () => void;
  const done = new Promise<void>((resolve) => (complete = resolve));
  const queue = new BrowserInputQueue(
    async (input) => {
      sent.push(input);
    },
    (e) => {
      throw e;
    },
    (active) => {
      if (!active) complete();
    },
    100,
  );
  for (const text of "hola mundo") queue.push("text", { text });
  queue.push("key", { key: "Backspace" });
  for (let i = 0; i < 10; i++)
    queue.push("scroll", { delta: 10, x: 50, y: 80 });
  queue.flush();
  await done;
  expect(sent.map((i) => i.kind)).toEqual(["text", "key", "scroll"]);
  expect(sent[0].data.text).toBe("hola mundo");
  expect(sent[2].data.delta).toBe(100);
  queue.dispose();
});
test("disposing drops pending input and does not update an unmounted preview", async () => {
  const sent: BrowserInput[] = [];
  const queue = new BrowserInputQueue(
    async (i) => {
      sent.push(i);
    },
    () => {},
  );
  queue.push("text", { text: "pending" });
  queue.dispose();
  queue.flush();
  await Promise.resolve();
  expect(sent).toHaveLength(0);
});

test("Unicode paste is split by backend byte limit without losing characters", async () => {
  const sent: BrowserInput[] = [];
  let finish!: () => void;
  const done = new Promise<void>((r) => (finish = r));
  const q = new BrowserInputQueue(
    async (i) => {
      sent.push(i);
    },
    (e) => {
      throw e;
    },
    (active) => {
      if (!active) finish();
    },
  );
  const text = "á🙂".repeat(1500);
  q.push("text", { text });
  q.flush();
  await done;
  expect(sent.map((i) => i.data.text).join("")).toBe(text);
  expect(
    sent.every(
      (i) => new TextEncoder().encode(String(i.data.text)).length <= 4000,
    ),
  ).toBe(true);
  q.dispose();
});
