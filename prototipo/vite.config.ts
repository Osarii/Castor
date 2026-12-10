import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

export default defineConfig({
  plugins: [svelte()],
  define: { __QUIMERA_DEBUG__: process.env.TAURI_ENV_DEBUG === 'true' },
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  server: { port: 5199, strictPort: true, host: '127.0.0.1' },
  // Evita que en desarrollo Vite recargue toda la página al descubrir esta dependencia al abrir el asistente.
  optimizeDeps: { include: ['@tauri-apps/api/event'] },
  // Tauri 2 sirve los archivos desde una ruta relativa
  base: './',
  build: {
    target: 'es2022',
    rollupOptions: {
      input: {
        correo: fileURLToPath(new URL('./correo-confirmado.html', import.meta.url)),
        main: fileURLToPath(new URL('./index.html', import.meta.url)),
        movil: fileURLToPath(new URL('./movil.html', import.meta.url)),
      },
    },
  },
});
