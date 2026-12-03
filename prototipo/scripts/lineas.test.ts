import { expect, test } from 'bun:test';
import { mkdtemp, mkdir, rm, symlink } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { archivosCodigo } from './lineas';

test('revisa interfaz y todos los crates pedidos sin recorrer target ni enlaces', async () => {
  const raiz = await mkdtemp(join(tmpdir(), 'quimera-lineas-'));
  const incluidos = ['src/vista.svelte', 'src/modelo.ts', 'puente/main.ts', 'puente/ciclo.ts',
    'src-tauri/build.rs', 'src-tauri/src/lib.rs', 'fiber-rs/src/modulo/tests.rs', 'servidor-rs/src/lib.rs'];
  const excluidos = ['fiber-rs/target/debug/generado.rs', 'src-tauri/src/target/generado.rs',
    'otro/src/lib.rs', 'puente-windows/src/lib.rs'];
  try {
    for (const ruta of [...incluidos, ...excluidos]) {
      await mkdir(join(raiz, ruta, '..'), { recursive: true });
      await Bun.write(join(raiz, ruta), '// prueba\n');
    }
    await symlink(join(raiz, 'otro'), join(raiz, 'fiber-rs', 'enlace'), process.platform === 'win32' ? 'junction' : 'dir');
    const encontrados = [];
    for await (const ruta of archivosCodigo(raiz)) encontrados.push(ruta.replaceAll('\\', '/'));
    expect(encontrados.sort()).toEqual(incluidos.sort());
  } finally {
    await rm(raiz, { recursive: true, force: true });
  }
});
