import { test, expect } from "bun:test";
import { api, ApiError, parseReceipt } from "./api.js";
test("private receipt parsing rejects malformed and oversized files", () => {
  const receipt = {
    id: "12345678-1234-1234-1234-123456789abc",
    tracking_token: "a".repeat(64),
  };
  expect(parseReceipt(JSON.stringify(receipt))).toEqual({
    id: receipt.id,
    token: receipt.tracking_token,
  });
  for (const input of [
    "broken",
    "null",
    "{}",
    JSON.stringify({ ...receipt, tracking_token: "x" }),
    "a".repeat(4097),
  ])
    expect(() => parseReceipt(input)).toThrow();
});
test("API preserves session errors and explains network and non-JSON failures", async () => {
  const original = globalThis.fetch;
  try {
    globalThis.fetch = async () =>
      new Response(JSON.stringify({ error: "Sesión vencida" }), {
        status: 401,
      });
    try {
      await api("me");
      throw Error("Expected failure");
    } catch (e) {
      expect(e).toBeInstanceOf(ApiError);
      expect(e.status).toBe(401);
    }
    globalThis.fetch = async () => {
      throw new TypeError("Failed to fetch");
    };
    await expect(api("me")).rejects.toThrow("conectar con Castor");
    globalThis.fetch = async () =>
      new Response("<html>Proxy unavailable</html>", { status: 502 });
    await expect(api("me")).rejects.toThrow("respuesta inesperada");
  } finally {
    globalThis.fetch = original;
  }
});
