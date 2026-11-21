// Configuración de Vite solo para `cargo tauri dev`: sin el plugin de Cloudflare, que deja colgada la ruta `/`.
import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

export default defineConfig({
  plugins: [svelte()],
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  server: { port: 5199, strictPort: true, host: '127.0.0.1' },
  base: './',
});
