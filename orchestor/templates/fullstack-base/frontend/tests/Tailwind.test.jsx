import { describe, it, expect } from 'vitest';
import { readFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { build } from 'vite';

const dirActual = dirname(fileURLToPath(import.meta.url));
const dirFrontend = join(dirActual, '..');
const rutaTailwindCss = join(dirFrontend, 'src/styles/tailwind.css');

describe('Tailwind CSS conectado a los tokens (G26)', () => {
  it('el CSS producido por vite build define .bg-acento y .text-acento-texto con var(--color-...) y no con un hex fijo', async () => {
    const resultado = await build({
      root: dirFrontend,
      logLevel: 'silent',
      build: { write: false },
    });
    const salidas = Array.isArray(resultado)
      ? resultado.flatMap((r) => r.output)
      : resultado.output;
    const css = salidas
      .filter((archivo) => archivo.fileName.endsWith('.css'))
      .map((archivo) => String(archivo.source))
      .join('\n');

    const reglaBgAcento = css.match(/\.bg-acento\s*\{([^}]+)\}/);
    const reglaTextoAcento = css.match(/\.text-acento-texto\s*\{([^}]+)\}/);

    expect(reglaBgAcento).not.toBeNull();
    expect(reglaTextoAcento).not.toBeNull();

    expect(reglaBgAcento[1]).toContain('var(--color-acento)');
    expect(reglaBgAcento[1]).not.toMatch(/#[0-9a-f]{3,8}/i);

    expect(reglaTextoAcento[1]).toContain('var(--color-acento-texto)');
    expect(reglaTextoAcento[1]).not.toMatch(/#[0-9a-f]{3,8}/i);
  });

  it('tailwind.css importa solo theme.css y utilities.css sin preflight', () => {
    const contenido = readFileSync(rutaTailwindCss, 'utf8');
    const sinComentarios = contenido.replace(/\/\*[\s\S]*?\*\//g, '');

    expect(sinComentarios).toMatch(/@import\s+["']tailwindcss\/theme\.css["']/);
    expect(sinComentarios).toMatch(/@import\s+["']tailwindcss\/utilities\.css["']/);
    expect(sinComentarios).not.toMatch(/preflight/i);
    expect(sinComentarios).not.toMatch(/@import\s+["']tailwindcss["']/);
  });
});
