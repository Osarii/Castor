import { defineConfig, mergeConfig } from "vite";
import base from "./vite.config.ts";

// Scan every test entry before serving: late optimization invalidates modules
// already requested by Chromium and produces 504 Outdated Optimize Dep errors.
export default mergeConfig(base, defineConfig({
  optimizeDeps: {
    entries: ["tests/design/*.html", "movil.html"],
    include: ["@xyflow/svelte"],
  },
}));
