import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

const ruta = (archivo: string) => decodeURIComponent(new URL(archivo, import.meta.url).pathname);

export default defineConfig({
  plugins: [svelte()],
  resolve: { alias: { $lib: ruta('./src/lib') } },
  base: './',
  server: { host: '0.0.0.0', port: 5198, strictPort: true },
  build: {
    target: 'es2022',
    outDir: 'dist-movil',
    rollupOptions: {
      input: { index: ruta('./movil.html') },
    },
  },
});
