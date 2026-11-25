import { expect, test } from "bun:test";
import { isDirectoryListing, landingUrl } from "./landing";

test("landing URL keeps the local origin and selects the detected index route", () => {
  expect(landingUrl("http://127.0.0.1:5301/", "/src/")).toBe("http://127.0.0.1:5301/src/");
});

test("directory listing is recognized from title or visible page text", () => {
  expect(isDirectoryListing({ title: "Index of /", elements: [] })).toBe(true);
  expect(isDirectoryListing({ title: "", elements: [{ text: "Directory listing for /" }] })).toBe(true);
  expect(isDirectoryListing({ title: "Server", elements: [{ text: "Name Last modified Index of /" }] })).toBe(true);
  expect(isDirectoryListing({ title: "La Esquinita", elements: [] })).toBe(false);
});
