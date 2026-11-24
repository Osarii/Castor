import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';
import { readFile } from 'node:fs/promises';
import { dirname, resolve } from 'node:path';

const estilosExternos = {
  name: 'estilos-externos',
  async style({ attributes, filename }) {
    if (typeof attributes.src !== 'string' || !filename) return;
    const path = resolve(dirname(filename), attributes.src);
    const { src, ...rest } = attributes;
    return { code: await readFile(path, 'utf8'), dependencies: [path], attributes: rest };
  },
};
export default { preprocess: [estilosExternos, vitePreprocess()] };
