import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

export default defineConfig({
  plugins: [svelte()],
  define: { __QUIMERA_DEBUG__: process.env.TAURI_ENV_DEBUG === 'true' },
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  server: {
    port: 5199, strictPort: true, host: '127.0.0.1',
    warmup: { clientFiles: ['./src/lib/shell/Principal.svelte'] },
  },
  // Incluye las entradas HTML existentes y el escritorio diferido antes de terminar el escaneo.
  optimizeDeps: {
    entries: ['index.html', 'correo-confirmado.html', 'movil.html', 'src/lib/shell/Principal.svelte'],
    include: [
      '@tauri-apps/api',
      '@tauri-apps/api/app',
      '@tauri-apps/api/core',
      '@tauri-apps/api/dpi',
      '@tauri-apps/api/event',
      '@tauri-apps/api/menu',
      '@tauri-apps/api/window',
      '@tauri-apps/plugin-autostart',
      '@tauri-apps/plugin-clipboard-manager',
      '@tauri-apps/plugin-dialog',
      '@tauri-apps/plugin-global-shortcut',
      '@tauri-apps/plugin-notification',
      '@tauri-apps/plugin-opener',
      '@tauri-apps/plugin-process',
      '@tauri-apps/plugin-updater',
      '@supabase/supabase-js',
      'lucide-svelte',
    ],
  },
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
