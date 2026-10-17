import test from 'node:test';
import assert from 'node:assert/strict';
import { copyFileSync, mkdtempSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { FakeLimaTransport } from '../infra/lima/runner-transport.mjs';
import { authorizePreparedRequest, CANARY_PLAN, prepareAuthorization, requiredSources, runOneShot } from '../src/m1-c4-one-shot-launcher.mjs';
import { createSafeGit, registeredWorktreeIdentity } from '../src/safe-git.mjs';

const root = resolve('.'); const baseSha = createSafeGit(registeredWorktreeIdentity({ worktree: resolve('..') })).run(['rev-parse', 'HEAD']).trim();
function authorization(registryDir, id = '1'.repeat(32)) { const request = prepareAuthorization({ root, baseSha, sourceManifestSha: requiredSources().manifest_sha256, registryDir, approvalId: id }); return authorizePreparedRequest({ registryDir, approvalId: request.approval_id, confirm: `AUTHORIZE ${request.approval_id}` }); }
test('M1-C.4 preflight is side-effect-free and approved fake execution is globally one-shot', async () => {
  const registryDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-registry-')); const stateDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')); const approval = authorization(registryDir); const transport = new FakeLimaTransport();
  const preflight = await runOneShot({ root, stateDir, baseSha, approvalId: approval.approval_id, registryDir, transport, preflightOnly: true });
  assert.equal(preflight.status, 'PREFLIGHT_OK_NO_VM_EXECUTION'); assert.equal(transport.getInvocations().some(call => ['create', 'start', 'delete'].includes(call.argv[0])), false);
  const executed = await runOneShot({ root, stateDir, baseSha, approvalId: approval.approval_id, registryDir, transport, preflightOnly: false }); assert.equal(executed.status, 'COMPLETED', JSON.stringify(executed)); assert.equal(executed.state.tasks.canary.execution_id, approval.execution_id);
  await assert.rejects(runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-other-')), baseSha, approvalId: approval.approval_id, registryDir, transport: new FakeLimaTransport(), preflightOnly: false }), /AUTHORIZATION_CONSUMED/);
});
test('M1-C.4 consumes an authorization before failed or concurrent dispatch can replay it', async () => {
  const registryDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-registry-')); const failed = authorization(registryDir, '8'.repeat(32)); const failedTransport = new FakeLimaTransport({ taskStdout: 'bad\n' });
  assert.equal((await runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: failed.approval_id, registryDir, transport: failedTransport, preflightOnly: false })).status, 'RECOVERY_REQUIRED');
  await assert.rejects(runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: failed.approval_id, registryDir, transport: new FakeLimaTransport(), preflightOnly: false }), /AUTHORIZATION_CONSUMED/);
  const concurrent = authorization(registryDir, '9'.repeat(32)); const transports = [new FakeLimaTransport(), new FakeLimaTransport()]; const runs = await Promise.allSettled(transports.map(transport => runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: concurrent.approval_id, registryDir, transport, preflightOnly: false })));
  assert.equal(runs.filter(run => run.status === 'fulfilled' && run.value.status === 'COMPLETED').length, 1); assert.equal(transports.reduce((count, transport) => count + transport.getInvocations().filter(call => call.argv[0] === 'create').length, 0), 1);
});
test('M1-C.4 rejects alternate roots, forged approval, deleted authority evidence, and source tampering', async () => {
  const registryDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-registry-')); const stateDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')); const approval = authorization(registryDir, '2'.repeat(32));
  await assert.rejects(runOneShot({ root: mkdtempSync(join(tmpdir(), 'orchestor-other-root-')), stateDir, baseSha, approvalId: approval.approval_id, registryDir, transport: new FakeLimaTransport() }), /SOURCE_ROOT_UNTRUSTED/);
  const approvedPath = join(registryDir, 'approved', `${approval.approval_id}.json`); unlinkSync(approvedPath);
  await assert.rejects(runOneShot({ root, stateDir, baseSha, approvalId: approval.approval_id, registryDir, transport: new FakeLimaTransport(), preflightOnly: false }), /AUTHORIZATION_REQUIRED/);
  const tamperApproval = authorization(registryDir, '3'.repeat(32)); const manifest = join(root, 'infra/lima/m1-c4-source-manifest.json'); const original = readFileSync(manifest); writeFileSync(manifest, `${original} `); try { await assert.rejects(runOneShot({ root, stateDir, baseSha, approvalId: tamperApproval.approval_id, registryDir, transport: new FakeLimaTransport() }), /SOURCE_MANIFEST_MISMATCH/); } finally { writeFileSync(manifest, original); }
  assert.equal(CANARY_PLAN.tasks.length, 1);
});
test('M1-C.4 copied approvals and deleted consumption evidence cannot replay', async () => {
  const registryDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-registry-')); const approval = authorization(registryDir, '6'.repeat(32)); const copiedId = '7'.repeat(32);
  copyFileSync(join(registryDir, 'approved', `${approval.approval_id}.json`), join(registryDir, 'approved', `${copiedId}.json`)); copyFileSync(join(registryDir, 'requests', `${approval.approval_id}.json`), join(registryDir, 'requests', `${copiedId}.json`));
  await assert.rejects(runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: copiedId, registryDir, transport: new FakeLimaTransport(), preflightOnly: false }), /AUTHORIZATION_BINDING/);
  await runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: approval.approval_id, registryDir, transport: new FakeLimaTransport(), preflightOnly: false });
  unlinkSync(join(registryDir, 'used', `${approval.approval_id}.json`));
  await assert.rejects(runOneShot({ root, stateDir: mkdtempSync(join(tmpdir(), 'orchestor-m1c4-')), baseSha, approvalId: approval.approval_id, registryDir, transport: new FakeLimaTransport(), preflightOnly: false }), /AUTHORIZATION_REQUIRED/);
});
test('M1-C.4 binds authorization to the safe-git registered HEAD', () => {
  const registryDir = mkdtempSync(join(tmpdir(), 'orchestor-m1c4-registry-'));
  assert.throws(() => prepareAuthorization({ root, baseSha: '0'.repeat(40), sourceManifestSha: requiredSources().manifest_sha256, registryDir, approvalId: '4'.repeat(32) }), /ORCH_M1C4_OPTIONS/);
  assert.throws(() => prepareAuthorization({ root: mkdtempSync(join(tmpdir(), 'orchestor-untrusted-repo-')), baseSha, sourceManifestSha: requiredSources().manifest_sha256, registryDir, approvalId: '5'.repeat(32) }), /ORCH_M1C4_REPOSITORY_HEAD_UNAVAILABLE/);
});
