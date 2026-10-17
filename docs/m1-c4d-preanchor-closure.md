# ORCHESTOR M1-C.4D pre-anchor closure

## Final status

**BLOCKED_WITH_CAUSE.** No Director-approved immutable trust anchor or
operator-owned Lima 2.2.1 installation was supplied. No VM, AI provider,
commit, merge, push, or real `limactl` invocation occurred.

## R1–R8

- **R1 — PASS (offline):** an approval copied unchanged under another ID fails
  binding. Consumption atomically hard-links the approved record into `used/`
  and removes the approved name; deleting the `used/` record therefore leaves
  no executable approval and fails closed.
- **R2 — PASS within the documented same-UID limit:** registry directories are
  non-symlink, current-UID, exact-0700; unsafe/missing records fail closed.
  A hostile process running as the same macOS UID can still alter files and is
  outside this file-permission boundary.
- **R3 — PASS for the launcher path:** Git HEAD is obtained only through
  `createSafeGit`. The bootstrap-supplied `repository_root` is bound into the
  approval and must equal the registered linked-worktree repository; an
  unregistered or forged repository is rejected.
- **R4 — PASS for offline bootstrap:** the bootstrap imports Node built-ins
  only, verifies its own hash, manifest hash, and every manifest module against
  an external anchor, then dynamically imports the launcher. Missing anchors,
  altered manifests/modules, symlink anchors, and alternate roots fail before
  project import. The test anchor is an explicit disposable-fixture anchor.
- **R5 — still conditional:** local terminal ceremony is not independent
  same-UID authorization. Director-held external approval is still required.
- **R6 — BLOCKED_WITH_CAUSE:** the candidate is Lima **2.2.1**, archive SHA-256
  `216450fc8e3eeb7f50e3030de216c32efeef505b111ed3fb24912a36feebea49`.
  No stable operator-owned bundle was present, so it is not trusted.
- **R7 — existing offline coverage retained:** nonempty/symlink state dirs and
  ambiguous ownership remain fail-closed.
- **R8 — PARTIAL:** existing fake-Lima tests exercise the scheduler → dispatcher
  → adapter → controller transport seam and adversarial outputs. The requested
  complete `ProductionLimaTransport` CLI stand-in matrix has not been added;
  it cannot be represented as proof of real virtualization behavior.

## Freeze candidate (proposed, not approved)

Git branch: `feature/m0-consolidation`  
HEAD: `399378b2a1abb2a553636c460d6b43a395494a6c`

```text
e1ae2983503ca96b50c704f9842bf72fbb3e41797788645663a5d255e0281356  bin/m1-c4-one-shot-launcher.mjs (bootstrap)
9015ed2d62091c9809f5b29c00cc2bdcdbff73b9e6a27383b0d210e2f2d4aa7c  infra/lima/m1-c4-source-manifest.json
7ac5daa66ff7109d909f89807fe72b27c2381d29a073968f629982a63e032ad9  src/m1-c4-one-shot-launcher.mjs
39a93050081a37332adc9a017e50d6b93128242b808d37dc46c93d874b14472c  src/safe-git.mjs
463108bc8c45e4cf398f0a0d6bc26ce5f45d22c1a0b4ee75d848cef8bce9598f  src/contracts.mjs
5d30ddff71ec1d6a460a4d5ed2d68efb20cf3025b1abbe50782f1458dfffc95a  src/trusted-runner.mjs
0a384ef0847720890ae18f922b23b04f3e1bdc4cb52bca878e4a90e427f433a9  src/m0-dag-scheduler.mjs
0d10061ea8c526477d5430d3a9a4b7df7f28d8ff710d7fa63e5d7265dfaf2cb7  src/dag.mjs
ce0fb040078100f664bcda996bfb140c2da7d4d0a5616987cf75ace2352b7b8a  infra/lima/runner-controller.mjs
96a76dc6a9586100997f91b5a5d4065505cc3cdb65411f37558a8ddedf39c3d1  infra/lima/runner-transport.mjs
8900346bf01437da4f5111c7b3e6583191b89da5e29f182d89132c8e25e93b6a  infra/lima/runner-contract.mjs
a30b952608546fdb1748a5110dcb4f2a4b4828c507439af3fede6f8a34282215  infra/lima/canary-adapter.mjs
1bd629dbaa2d0b3cda1375a67fdb6cec48bba4811c2a7b4b1a3eb20caa8e6d61  infra/lima/workspace-transfer.mjs
c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710  infra/lima/canary-fixture.js
0018c3eab8696020667e02e6238ff2856636411125caabaa26632e4e1384ac71  infra/lima/guest-supervisor.sh
2a7483ff59e20f72bcf34d81571e304ddb82ff750d6e5a99e81c6292768d11d7  infra/lima/orchestor-runner.yaml
```

The Director should independently create an immutable anchor with schema
`orchestor.m1-c4-trust-anchor/v1`, `source_root`, `repository_root`, the
manifest hash, bootstrap hash, and the exact `files` map above. The launcher
requires it via `--trust-anchor <absolute-director-owned-file>` and rejects
`--root` entirely.

## Lima installation verification procedure

1. The operator obtains the reviewed Lima 2.2.1 archive and verifies the
   archive SHA-256 above before extraction into an operator-owned, non-symlink
   directory.
2. Hash every extracted bundle file against the Director-recorded file manifest,
   including `limactl`, the guest agent/hostagent dependencies, QEMU
   `d9ecb18f88506585040db4cee9136867607a6c049a822fbe3a1b6959e08ad917`,
   and the Debian template/image pin
   `2a7483ff59e20f72bcf34d81571e304ddb82ff750d6e5a99e81c6292768d11d7`.
3. Record the absolute paths, owners, modes, and hashes in the same immutable
   Director anchor. Do not copy, install, or mark any executable trusted here.
4. Only after that independent record exists may a Director decide whether to
   run an offline stand-in or a separately authorized live preflight.

## Evidence

- `npm test`: **142 tests; 140 pass; 0 fail; 2 skipped** (SI-10/SI-11 are
  explicitly `NOT_EXECUTED` because the sandbox was not verified).
- SI-09: pass, as part of the full suite.
- Targeted bootstrap/replay tests: **5 pass; 0 fail**. The malicious disposable
  source copy attempted an import-time write; bootstrap returned
  `SOURCE_HASH_MISMATCH` and the marker was absent.
- `git diff --check`: pass after the final documentation diff.

## Remaining blockers

1. Director approval and immutable placement of the source/repository anchor.
2. Independent complete Lima bundle, guest-agent, QEMU, and Debian-template
   verification on an operator-owned installation.
3. The full requested production transport stand-in matrix, including start,
   collision, partial-create, cleanup, interruption, and restart cases.
4. Same-UID local filesystem controls are not a replacement for Director-held
   authorization.

STOP FOR DIRECTOR REVIEW.
