import { expect, test } from 'bun:test';
import { mkdtempSync, mkdirSync, writeFileSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { ClienteFiber } from './fiber';

test('evidencia solo lee UUID dentro del directorio físico de evidencia', () => {
  const dir = mkdtempSync(join(tmpdir(), 'puente-evidencia-'));
  const id = '12345678-1234-1234-1234-123456789abc';
  try {
    mkdirSync(join(dir, 'evidence'));
    writeFileSync(join(dir, 'fuera.json'), '{"secreto":true}');
    const cliente = new ClienteFiber('http://localhost:4327', dir);
    expect(cliente.leerEvidencia('../fuera')).toBeNull();
    symlinkSync(join(dir, 'fuera.json'), join(dir, 'evidence', `${id}.json`));
    expect(cliente.leerEvidencia(id)).toBeNull();
    rmSync(join(dir, 'evidence', `${id}.json`));
    writeFileSync(join(dir, 'evidence', `${id}.json`), '{"ok":true}');
    expect(cliente.leerEvidencia(id)).toEqual({ ok: true });
  } finally { rmSync(dir, { recursive: true, force: true }); }
});
