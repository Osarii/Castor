import { expect, test } from 'bun:test';
import { generateKeyPairSync, createHash } from 'node:crypto';
import { mkdtemp, mkdir, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { verificarFirmaActualizacion } from './firmaActualizacion';

test('el publicador firma el digest de los bytes finales del APK', async () => {
  const dir = await mkdtemp(join(tmpdir(), 'quimera-firma-'));
  try {
    const { privateKey, publicKey } = generateKeyPairSync('ed25519');
    const rutaClave = join(dir, 'clave.pem');
    await Bun.write(rutaClave, privateKey.export({ format: 'pem', type: 'pkcs8' }));
    await mkdir(join(dir, 'gen/publicar'), { recursive: true });
    const datos = { version: '1.0.0', archivo: 'quimera-1.0.0.apk', notas: 'Prueba de firma' };
    const ruta = join(dir, 'gen/publicar/movil.json');
    await Bun.write(ruta, JSON.stringify(datos));
    await Bun.write(join(dir, 'gen/publicar', datos.archivo), 'bytes de prueba');
    const script = join(dir, 'firmar-manifiesto.ts');
    await Bun.write(script, await Bun.file(new URL('../../../movil-tauri/firmar-manifiesto.ts', import.meta.url)).text());
    const proceso = Bun.spawn([process.execPath, script], {
      env: { ...process.env, QUIMERA_MANIFIESTO_CLAVE_PRIVADA: rutaClave }, stdout: 'pipe', stderr: 'pipe',
    });
    expect(await proceso.exited).toBe(0);
    const firmado = await Bun.file(ruta).json();
    expect(firmado.sha256).toBe(createHash('sha256').update('bytes de prueba').digest('hex'));
    const clave = publicKey.export({ format: 'jwk' }).x!;
    const base64 = clave.replace(/-/g, '+').replace(/_/g, '/') + '='.repeat((4 - clave.length % 4) % 4);
    expect(await verificarFirmaActualizacion(firmado, base64)).toBe(true);
  } finally { await rm(dir, { recursive: true, force: true }); }
});
