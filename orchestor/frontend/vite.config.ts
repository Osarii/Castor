/// <reference types="vitest/config" />
import { defineConfig, searchForWorkspaceRoot } from "vite"
import fs from "node:fs"
import react from "@vitejs/plugin-react"
import tailwindcss from "@tailwindcss/vite"
import { fileURLToPath, URL } from "node:url"

const apiPort = Number(process.env.ORCHESTOR_API_PORT ?? 4317)

export default defineConfig({
  plugins: [react(), tailwindcss()],
  resolve: { alias: { "@": fileURLToPath(new URL("./src", import.meta.url)) } },
  server: {
    host: "127.0.0.1",
    port: 5173,
    strictPort: true,
    fs: {
      allow: [
        searchForWorkspaceRoot(process.cwd()),
        ...(() => {
          try {
            return [fs.realpathSync(fileURLToPath(new URL("./node_modules", import.meta.url)))]
          } catch {
            return []
          }
        })(),
      ],
    },
    // Same-origin in the browser; the API checks Host/Origin against 127.0.0.1:5173.
    proxy: { "/api": { target: `http://127.0.0.1:${apiPort}`, changeOrigin: false } },
  },
  preview: { host: "127.0.0.1", port: 4173, strictPort: true },
  build: { target: "es2022", sourcemap: false },
  test: {
    environment: "jsdom",
    setupFiles: ["./src/test/setup.ts"],
    css: false,
    restoreMocks: true,
  },
})
