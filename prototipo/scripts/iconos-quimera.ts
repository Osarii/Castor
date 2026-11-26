import { copyFileSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const temporal = mkdtempSync(join(tmpdir(), 'quimera-iconos-'));
function generar(args: string[]) {
  const result = spawnSync(process.execPath, ['x', '--no-install', 'tauri', 'icon', ...args], {
    cwd: root, stdio: 'inherit',
  });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error('No se pudieron generar los iconos de Quimera.');
}
try {
  copyFileSync(join(root, '../marca/quimera/panda.png'), join(root, 'src/lib/assets/quimera-panda.png'));
  const input = '../marca/quimera/app.png';
  generar([input, '--ios-color', '#f6faf9']);
  generar([input, '--output', temporal, '--png', '192', '--png', '512', '--png', '180', '--png', '64']);
  for (const [size, destinos] of [
    [192, ['iconos/quimera-192.png', 'iconos/castor-192.png']],
    [512, ['iconos/quimera-512.png', 'iconos/castor-512.png']],
    [180, ['iconos/apple-touch-icon.png']],
    [64, ['favicon.png']],
  ] as const) {
    for (const destino of destinos) {
      copyFileSync(join(temporal, `${size}x${size}.png`), join(root, 'public', destino));
    }
  }
} finally {
  rmSync(temporal, { recursive: true, force: true });
}
