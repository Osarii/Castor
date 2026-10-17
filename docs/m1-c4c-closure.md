# ORCHESTOR M1-C.4C Closure

## Status

**BLOCKED_WITH_CAUSE.** Offline safety work remains in place and no VM or
provider was executed. A Director-recorded immutable trust anchor and a stable,
independently installed Lima bundle are still required before any live canary.

## R1–R8 disposition

- **R1 — implemented:** requests and approvals carry canonical digests;
  approval, request, and requested IDs must match. Consumption is an exclusive
  final-path write keyed by the approval digest and is fsynced before dispatch.
- **R2 — implemented within same-user limits:** registry, `requests/`,
  `approved/`, and `used/` require non-symlink, current-UID, exact-0700
  directories; files are 0600. A missing `used/` alongside approvals fails
  closed. This is not protection from a malicious process running as the same
  macOS user.
- **R3 — partial:** all Git calls stay behind `safe-git`, and the linked
  worktree identity is verified. The expected common-directory/config pin must
  be recorded independently by the Director with the final source anchor.
- **R4 — partial:** the candidate manifest is prepared and hashes all loaded
  modules, but this uncommitted snapshot has no external immutable bootstrap
  anchor. Real dispatch remains disabled until the Director records and accepts
  bootstrap, CLI, and manifest hashes.
- **R5 — partial:** the terminal ceremony binds the requested fields and
  consumption is durable. TTY plus same-user files is procedural evidence, not
  an OS-level authorization boundary; Director-only controls are mandatory.
- **R6 — partial:** missing `limactl` now returns structured
  `BLOCKED_WITH_CAUSE` before inventory. Future installation must be Director
  performed from the reviewed Lima 2.2.1 archive, verify
  `216450fc8e3eeb7f50e3030de216c32efeef505b111ed3fb24912a36feebea49`,
  and pin QEMU `d9ecb18f88506585040db4cee9136867607a6c049a822fbe3a1b6959e08ad917`,
  guest agent `4aa75eacc151cbf2b7aec1b9ebe3886a0fc3268977c108308c802ce267c76959`,
  and template `2a7483ff59e20f72bcf34d81571e304ddb82ff750d6e5a99e81c6292768d11d7`.
- **R7 — implemented:** a nonempty or symlinked run state directory is refused;
  existing evidence is never overwritten. The stale adapter comment was removed.
- **R8 — partial:** the existing production constructor remains on the required
  Scheduler → Dispatcher → Adapter → Controller → Production transport path,
  but real dispatch stays unreachable. Stand-in acceptance must be completed
  only after the Director anchor is accepted.

## R9 operational prerequisites

Use Node 22.23.2/libuv 1.51.0, AC plus battery or UPS, and never relaunch after
an interruption. Preserve all evidence and manually clean only an exact,
proven-owned VM identity. No durability claim is based on timing alone.

## Baseline and proposed anchor values

```text
Git root: /Users/osariii/Documents/ORCHESTOR_M0_CONSOLIDATION
Branch: feature/m0-consolidation
HEAD: 399378b2a1abb2a553636c460d6b43a395494a6c
170fb2e63ef4bfc2dc1e7f44dc6a6bb28292b1ddd1a49b53bda7522299310be6  src/m1-c4-one-shot-launcher.mjs
39a93050081a37332adc9a017e50d6b93128242b808d37dc46c93d874b14472c  src/safe-git.mjs
fc9090fed3e9c72745b94f43cf461c05e3d89eb84a5a3a077e6e513437a302f3  bin/m1-c4-one-shot-launcher.mjs
2a7483ff59e20f72bcf34d81571e304ddb82ff750d6e5a99e81c6292768d11d7  infra/lima/orchestor-runner.yaml
```

These are **proposed**, not self-approved trust anchors.

## CLI preflight

After the Director installs and independently records the pinned Lima bundle:

```sh
node bin/m1-c4-one-shot-launcher.mjs --prepare-authorization --base-sha <HEAD>
node bin/m1-c4-one-shot-launcher.mjs --authorize --approval-id <id>
node bin/m1-c4-one-shot-launcher.mjs --preflight --base-sha <HEAD> --approval-id <id> --state-dir /private/new-empty-state
```

Do not run `--execute` under this gate.
