import { describe, expect, test } from 'bun:test';
import { readFileSync } from 'node:fs';

// QA-08: en desarrollo Svelte hace que leer `globalThis.$state` lance `rune_outside_svelte`;
// si el módulo lo lee sin guarda, la interfaz queda en blanco con `vite` y `tauri dev`.
describe('tareas.svelte.ts en desarrollo', () => {
  test('la detección de runas de prueba está protegida con try/catch', () => {
    const fuente = readFileSync(new URL('./tareas.svelte.ts', import.meta.url), 'utf8');
    const lecturas = [...fuente.matchAll(/globalActual\['\$state'\]/g)];
    expect(lecturas.length).toBeGreaterThan(0);
    for (const lectura of lecturas) {
      const antes = fuente.slice(Math.max(0, (lectura.index ?? 0) - 160), lectura.index);
      expect(antes).toContain('try {');
    }
  });
});
