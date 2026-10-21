import test from 'node:test';
import assert from 'node:assert/strict';
import { respond } from './chat.mjs';

const context = { session: { id: '12345678' }, project: null, providers: [], isolation: { status: 'UNAVAILABLE', code: 'ISOLATION_UNAVAILABLE', evidence: 'host proof unavailable' }, liveModes: { single: true, mission: false, gravityCodex: false } };

test('chat separates the generic B2 launcher from enabled LiveRunner provider modes', () => {
  const status = respond({ ...context, text: 'estado' });
  assert.match(status, /Lanzador genérico B2: UNAVAILABLE/);
  assert.match(status, /este estado no representa los modos LiveRunner/);
  assert.match(status, /LiveRunner: single habilitado/);
  const isolation = respond({ ...context, text: 'aislamiento' });
  assert.match(isolation, /bloquea la inferencia del flujo genérico B2/);
  assert.match(isolation, /LiveRunner usa perfiles sandbox-exec separados/);
  assert.match(isolation, /Codex y Claude implementadores ejecutan un canario por ejecución/);
  assert.match(isolation, /Claude en solo lectura usa un perfil write-deny/);
  assert.match(isolation, /Antigravity usa un perfil propio con evidencia de canario de host/);
  const providers = respond({ ...context, text: 'proveedores' });
  assert.match(providers, /modos single, misión y Gravity → Codex pueden invocarlos/);
  assert.doesNotMatch(providers, /no ejecuta Claude ni Codex/);
});
