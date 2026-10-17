# M1-C.4 one-shot launcher

## Status

`READY_FOR_INDEPENDENT_LAUNCHER_AUDIT`. This is an offline implementation only.
The CLI accepts `--preflight` only; a production dispatch is deliberately refused with
`ORCH_M1C4_LIVE_EXECUTION_DISABLED`. No VM, QEMU process, provider, credential, or
global configuration was used.

## Modified files

- `src/m1-c4-one-shot-launcher.mjs`, `bin/m1-c4-one-shot-launcher.mjs`, and `tests/m1-c4-one-shot-launcher.test.mjs`
- `infra/lima/{runner-contract,runner-controller,runner-transport}.mjs`, `guest-supervisor.sh`
- `src/m0-dag-scheduler.mjs`, `tests/m1-c3-r2-integration.test.mjs`

## Security disposition

- C1: an unconfirmed create is re-inventoried; a remaining VM is `CLEANUP_UNCONFIRMED`, never `CONFIRMED`.
- C2: every interrupted ledger state, including `RECORDED`, `ALLOCATED`, `TERMINATING`, and stale `DELETED`, is quarantined; no adoption, deletion, or replay occurs.
- C3: private directory, `0600` atomic replacement, `O_EXCL|O_NOFOLLOW`, durable file/directory fsync, exclusive lock, schema checks, and stale `.next` recovery are used. macOS Node only exposes `fsync`, not `F_FULLFSYNC`: power-loss durability remains unproven and blocks live authorization.
- C4: the fixed guest producer has a 512-byte file limit before host copy; host capture still checks type, symlink, size, deadline, and cleans its private temporary directory.
- C5: production transport receives a replacement minimal environment (`PATH`, `HOME`, `LANG`), never an inherited merge.
- C6: dead payload constants/comments were removed and checkpoint failures carry the typed `SCHEDULER_CHECKPOINT_FAILED` code.
- C7: fixture transfer uses a private immutable snapshot built from the exact bytes that were SHA-256 checked.

L1/L2 use only the consolidated controller/transport chain and imported `verifyCanaryReceipt`.
L3 uses a SHA-bound approval record and durable consumption before offline fake dispatch.
L4/L11 hash all imported runtime sources before preflight. L5 uses atomic scheduler checkpoints.
L6 is transport-sanitized; L7 uses the ownership lock; L8 inventories/reconciles before any dispatch.
L9 rejects a non-empty Lima inventory. L10 requires retained state/evidence and manual, exact-name recovery.
L12 is covered by the offline fake transport tests; production execution is disabled.

## Authorization and recovery

The approval must contain `APPROVED`, `operator_authorized: true`, session, plan SHA,
base SHA, task, scope, and an `approval_sha` over the canonical approval object. A flag
alone is insufficient. The launcher has exactly one Plan v2 canary task, no dependencies,
and no retries. Any non-completed or ambiguous state requires Director review; preserve
`ownership.json`, `scheduler.json`, `authorization.json`, and Lima logs. Do not retry or
delete an instance automatically; an operator may inspect and remove only the exact
ledger instance name.

## Limits and future preflight

Guest stdout is producer-limited to 512 bytes; host capture allows at most 65536 bytes
and uses the task timeout. Future preflight command:

`node bin/m1-c4-one-shot-launcher.mjs --preflight --root "$PWD" --state-dir /private/path --base-sha <40-hex> --approval /private/approval.json`

The exact approval boundary is the durable authorization write immediately before the
offline fake scheduler dispatch. Production dispatch is not available in this revision.

## Test evidence

`node --test tests/m1-c4-one-shot-launcher.test.mjs`: 2 pass.  
`node --test tests/m1-c3-r2-integration.test.mjs`: 5 pass.  
`npm test`: blocked in this execution sandbox: 26 existing API tests could not bind
`127.0.0.1` (`EPERM`); remaining 111 passed, 2 pre-existing sandbox skips.  
`git diff --check`: pass.

## Remaining gaps

Independent review is still required. The repository has no consolidated Lima template,
so a live release must add and pin a reviewed local template before enabling dispatch.
`fsync` cannot claim power-loss durability on macOS without a reviewed full-flush helper.
