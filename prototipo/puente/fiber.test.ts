import { expect, test } from 'bun:test';
import { mkdtempSync, mkdirSync, writeFileSync, symlinkSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { ClienteFiber } from './fiber';

for (const estado of ['VERIFIED', 'FAILED', 'CANCELLED']) {
  test(`espera snapshots hasta ${estado} sin repetir eventos`, async () => {
    let consultas = 0;
    const eventos: string[] = [];
    const cliente = new ClienteFiber('http://localhost:4327', '/tmp', (async () => {
      consultas++;
      const snapshot = [{ type: 'run_started', status: 'RUNNING' }];
      if (consultas > 1) snapshot.push({ type: 'finished', status: estado });
      return new Response(snapshot.map((ev) => `data: ${JSON.stringify(ev)}\n\n`).join(''));
    }) as unknown as typeof fetch);
    const final = await cliente.escucharEventos('run', (ev) => { eventos.push(ev.status!); });
    expect(consultas).toBe(2);
    expect(eventos).toEqual(['RUNNING', estado]);
    expect(final?.status).toBe(estado);
  });
}

let permiteEnlacesSimbolicos = true;
{
  const prueba = mkdtempSync(join(tmpdir(), 'puente-symlink-'));
  try {
    writeFileSync(join(prueba, 'origen'), 'x');
    symlinkSync(join(prueba, 'origen'), join(prueba, 'enlace'));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === 'EPERM') permiteEnlacesSimbolicos = false;
    else throw error;
  } finally { rmSync(prueba, { recursive: true, force: true }); }
}

test.skipIf(!permiteEnlacesSimbolicos)('evidencia solo lee UUID dentro del directorio físico de evidencia', () => {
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
