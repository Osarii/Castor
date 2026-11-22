import { test, expect } from "bun:test";
import { changedStyles, visualInstruction, colorHex } from "./visualStyles";
test("visual changes include only edited supported properties and retain source context", () => {
  const original = { "font-size": "16px", padding: "8px" };
  const draft = { "font-size": "20px", padding: "8px", secret: "ignored" };
  expect(changedStyles(original, draft)).toEqual([["font-size", "20px"]]);
  const message = visualInstruction("#save", original, draft);
  expect(message).toContain("font-size: 20px;");
  expect(message).toContain("actual: 16px");
  expect(message).not.toContain("secret");
  expect(message).toContain("código fuente");
});
test("empty and oversized visual edits cannot become annotations", () => {
  expect(() =>
    visualInstruction("#save", { color: "red" }, { color: "red" }),
  ).toThrow();
  expect(() =>
    visualInstruction("#save", {}, { padding: "x".repeat(201) }),
  ).toThrow();
});
test("color swatches accept computed RGB values without changing alpha text", () => {
  expect(colorHex("rgb(23, 73, 58)")).toBe("#17493a");
  expect(colorHex("rgba(255, 0, 16, 0.4)")).toBe("#ff0010");
  expect(colorHex("#aabbcc")).toBe("#aabbcc");
  expect(colorHex("transparent")).toBe("#000000");
});
