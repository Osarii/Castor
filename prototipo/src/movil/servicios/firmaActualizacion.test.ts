import { expect, test } from 'bun:test';
import { verificarFirmaActualizacion } from './firmaActualizacion';

test('solo acepta firma de la clave embebida y de todos los campos', async () => {
  const claves = await crypto.subtle.generateKey('Ed25519', true, ['sign', 'verify']);
  const base64 = (bytes: ArrayBuffer) => btoa(String.fromCharCode(...new Uint8Array(bytes)));
  const clave = base64(await crypto.subtle.exportKey('raw', claves.publicKey));
  const datos = { version: '1.0.0', archivo: 'quimera-1.0.0.apk', notas: 'Cambios', sha256: 'a'.repeat(64) };
  const firma = base64(await crypto.subtle.sign('Ed25519', claves.privateKey,
    new TextEncoder().encode(JSON.stringify(Object.values(datos)))));
  expect(await verificarFirmaActualizacion({ ...datos, firma }, clave)).toBe(true);
  for (const campo of ['version', 'archivo', 'notas', 'sha256'] as const) {
    expect(await verificarFirmaActualizacion({ ...datos, [campo]: 'alterado', firma }, clave)).toBe(false);
  }
  expect(await verificarFirmaActualizacion({ ...datos, firma }, '')).toBe(false);
  expect(await verificarFirmaActualizacion({ ...datos, firma: 'incorrecta' }, clave)).toBe(false);
});
