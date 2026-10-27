import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

export default defineConfig({
  plugins: [react()],
  // En desarrollo (`npm run dev`) las llamadas a /api van al backend en el puerto 3000.
  server: {
    proxy: { '/api': 'http://127.0.0.1:3000' },
  },
  test: {
    environment: 'jsdom',
    globals: true,
    include: ['tests/**/*.test.jsx'],
  },
});
