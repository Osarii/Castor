# M1-C.3-R3 closure

## Status

- **OFFLINE_INTEGRATION_PASS:** yes
- **LIVE_CANARY_NOT_EXECUTED:** yes
- **REAL_PROVIDER_NOT_AUTHORIZED:** yes
- **Verdict:** **BLOCKED** pending independent review and an explicitly authorized live launcher.

No VM, QEMU process, provider, credential, global configuration, commit, merge,
or push was used.

## Frozen environment

| Field | Value |
| --- | --- |
| Git root | `~/Documents/ORCHESTOR_M0_CONSOLIDATION` |
| Branch | `feature/m0-consolidation` |
| HEAD | `399378b2a1abb2a553636c460d6b43a395494a6c` |
| Test command | `npm test` |
| Result | 135 pass, 0 fail, 2 existing sandbox-gated skips |

`git diff --check` passed. Pre-existing dirty/untracked work remains untouched.

## Closed offline findings

| Finding | Consolidated correction | Evidence |
| --- | --- | --- |
| Guest stdout provenance | The controller copies only `/tmp/orchestor-task-<validated-task>.stdout` with `limactl copy` into a private host temporary directory, rejects symlinks and oversize data, and verifies those read bytes. Guest JSON stdout is not used for canary evidence. | Honest completion and forged guest-receipt/captured-file mismatch tests. |
| Fixture integrity | Fixture SHA-256 is checked before transfer; output is fixed `ORCHESTOR_CANARY_V1\n`, SHA-256 `5d930609782d8222c31490a30e62a10c0a5899d77c19c1336bebe9043094aa68`. | Modified fixture test. |
| VM collision / ownership | Inventory check precedes durable intent. Intent is not creation proof; the confirmed `created` state is written only after `create` and inventory confirmation. Cleanup rejects unconfirmed/quarantined ownership. | Collision test asserts no `stop` or `delete`; restored controller reads confirmed ownership from the ledger. |
| No replay after terminal persistence failure | Scheduler classifies an attempted terminal journal persistence failure as `BLOCKED_RECOVERY`, regardless of retry budget. | Terminal-journal test: one attempt, dependent stays `PENDING`. |
| Contract and trust boundary | The one adapter reports only `PENDING`, preserves dispatcher receipt fields and runner identity, and leaves `VERIFIED_TRUSTED` solely to `TrustedRunnerDispatcher`’s verifier. | Existing dispatcher tests plus actual-controller integration test. |
| Command policy | Actual canary entrypoint uses `executeCanaryTask` / `validateCanaryCommand`, which accepts only the exact pinned argv. | `-e`, `--eval`, shell, git, path substitution, and extra arg cases rejected. |

## Actual offline call chain

`DagScheduler -> TrustedRunnerDispatcher -> LimaCanaryAdapter -> LimaRunnerController -> FakeLimaTransport -> host verifier -> scheduler journal`

The fake is used only as the `limactl` process transport. It emulates the real
supervisor’s JSON receipt without a stdout field and transfers the guest output
file only when the controller issues `limactl copy`.

## Changed integration files and SHA-256

```text
5a4319155bc4bff50bb8595051a473dd165dc9e77595b3d6de42a1f1731e66a2  src/m0-dag-scheduler.mjs
cfa0e9fb961471875658cebbd74f502681bc2acf8ebd480bc04db691b2d73012  infra/lima/canary-adapter.mjs
c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710  infra/lima/canary-fixture.js
65703bb57569635b363347b8ec2b42da9acb610fb3355c72e38a0b51a30d03f5  infra/lima/runner-contract.mjs
1ac90e1b8b6120c7fee851afbf2eadc5f62b32cbb0e9a9b5b36405fe298185e6  infra/lima/runner-controller.mjs
90a3b633e378339cad4c8eb062c58baef947afac7fbff13a28976be4770d2b27  infra/lima/runner-transport.mjs
2051a364a52ef436f9933a89f3622b4f419189b113581379725633b98dfa3da8  tests/m1-c3-r2-integration.test.mjs
```

## Remaining blocker

There is intentionally no production launcher or operator authorization path
in this change. A future live procedure must supply absolute pinned paths, a
scrubbed environment, a one-shot SHA-bound authorization, and an explicit
durable ownership ledger path. Until that independently reviewed launch path
exists, the live canary remains NO-GO.
