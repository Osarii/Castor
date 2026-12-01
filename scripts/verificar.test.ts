import { expect, test } from 'bun:test';
import { mkdtempSync, writeFileSync, readFileSync, rmSync } from 'fs';
import { tmpdir } from 'os';
import { resolve, join } from 'path';

test('verificar agrega fallos, ejecuta los seis pasos y no instala ni descarga', () => {
  const dir = mkdtempSync(join(tmpdir(), 'quimera-verificar-'));
  try {
    const log = join(dir, 'llamadas');
    for (const herramienta of ['bun', 'cargo']) {
      writeFileSync(join(dir, herramienta), '#!/bin/sh\nprintf "%s %s\\n" "$0" "$*" >> "$PRUEBA_LOG"\nif [ "$1" = "$PRUEBA_FALLA" ]; then exit 7; fi\n', { mode: 0o755 });
    }
    for (const falla of ['', 'test']) {
      writeFileSync(log, '');
      const r = Bun.spawnSync(['/bin/bash', resolve(import.meta.dir, 'verificar.sh')], {
        env: { ...process.env, PATH: `${dir}:/usr/bin:/bin`, PRUEBA_LOG: log, PRUEBA_FALLA: falla },
      });
      expect(r.exitCode).toBe(falla ? 1 : 0);
      const llamadas = readFileSync(log, 'utf8').trim().split('\n');
      expect(llamadas).toHaveLength(6);
      expect(llamadas[0]).toContain('install --frozen-lockfile --offline --ignore-scripts --dry-run');
      expect(llamadas.filter(l => l.includes('/cargo '))).toHaveLength(2);
      expect(llamadas.filter(l => l.includes('/cargo ')).every(l => l.includes('--offline'))).toBe(true);
    }
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
