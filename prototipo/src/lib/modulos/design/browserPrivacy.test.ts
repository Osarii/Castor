import { expect, test } from "bun:test";
import { protectionStatus } from "./browserPrivacy";

test("protection state requires real counters and rejects unsupported responses", () => {
  for (const value of [null, true, {}, { engine: "Brave", enabled: true, checked: -1 }]) {
    expect(() => protectionStatus(value)).toThrow();
  }
  const status = { engine: "Brave adblock-rust", enabled: true, checked: 4, adblock_blocked: 2, policy_blocked: 1, allowed: 1, custom_rules: "", hosts: [] };
  expect(protectionStatus(status)).toEqual(status);
  expect(() => protectionStatus({ ...status, checked: Number.NaN })).toThrow();
});
