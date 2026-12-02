import { cpSync, copyFileSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const temporal = mkdtempSync(join(tmpdir(), 'quimera-iconos-'));
const FONDO = '#121315';
function generar(args: string[]) {
  const result = spawnSync(process.execPath, ['--bun', 'x', '--no-install', 'tauri', 'icon', ...args], {
    cwd: root, stdio: 'inherit',
  });
  if (result.error) throw result.error;
  if (result.status !== 0) throw new Error('No se pudieron generar los iconos de Quimera.');
}
try {
  const escritorio = './src/lib/assets/quimera-logo-oscuro.png';
  const movil = join(temporal, 'movil');
  generar([escritorio]);
  // iOS y Android recortan con su propia máscara: usan el dibujo a sangre.
  generar(['./src/lib/assets/quimera-logo-claro.png', '--output', movil, '--ios-color', FONDO]);
  for (const carpeta of ['android', 'ios']) {
    cpSync(join(movil, carpeta), join(root, 'src-tauri/icons', carpeta), { recursive: true });
  }
  cpSync(join(movil, 'android'), join(root, 'movil-tauri/icons/android'), { recursive: true });
  for (const destino of ['src-tauri/icons', 'movil-tauri/icons']) {
    writeFileSync(join(root, destino, 'android/values/ic_launcher_background.xml'),
      `<?xml version="1.0" encoding="utf-8"?>\n<resources>\n  <color name="ic_launcher_background">${FONDO}</color>\n</resources>\n`);
  }
  for (const nombre of ['32x32.png', '128x128.png', '128x128@2x.png', 'icon.png']) {
    copyFileSync(join(root, 'src-tauri/icons', nombre), join(root, 'movil-tauri/icons', nombre));
  }

  generar([escritorio, '--output', temporal, '--png', '192', '--png', '512', '--png', '64']);
  generar(['./src/lib/assets/quimera-logo-claro.png', '--output', movil, '--png', '180']);
  generar([escritorio, '--output', join(temporal, 'logo'), '--png', '192']);
  copyFileSync(join(temporal, 'logo/192x192.png'), join(root, 'src/lib/assets/quimera-panda.png'));
  copyFileSync(join(movil, '180x180.png'), join(root, 'public/iconos/apple-touch-icon.png'));
  for (const [size, destinos] of [
    [192, ['iconos/quimera-192.png', 'iconos/castor-192.png']],
    [512, ['iconos/quimera-512.png', 'iconos/castor-512.png']],
    [64, ['favicon.png']],
  ] as const) {
    for (const destino of destinos) {
      copyFileSync(join(temporal, `${size}x${size}.png`), join(root, 'public', destino));
    }
  }
} finally {
  rmSync(temporal, { recursive: true, force: true });
}
