# M1-C.3-R2 integration report

## Verdict: BLOCKED

This is offline FakeLimaTransport evidence only. No VM was started, no real
provider or credential was used, and this report does **not** authorize a live
canary.

## Freeze

| Field | Value |
| --- | --- |
| Git root | `~/Documents/ORCHESTOR_M0_CONSOLIDATION` |
| Branch | `feature/m0-consolidation` |
| HEAD | `399378b2a1abb2a553636c460d6b43a395494a6c` |
| Model / effort | GPT-6 / high (requested; runtime exposure unavailable) |

The worktree had unrelated pre-existing modified and untracked files. They
were retained. The Antigravity and Claude worktrees were read only.

## Audit corrections and integration

| Re-audit finding | Correction / status |
| --- | --- |
| Fix 2: guest JSON controlled stdout | `LimaRunnerController.captureCanaryOutput` copies only the fixed guest path `/tmp/orchestor-task-<task>.stdout` with `limactl copy`, reads a host-owned file, rejects symlinks and oversize files, and bounds the command timeout. `executeCanaryTask` returns those bytes as `host_stdout`; the adapter never uses supervisor JSON stdout. Covered by the forged-output test. |
| Fixture mismatch / empty-digest proof | One fixture is now `/usr/bin/node /tmp/orchestor-canary-v1.js`, whose exact stdout is `ORCHESTOR_CANARY_V1\n`; expected output SHA-256 is `5d930609782d8222c31490a30e62a10c0a5899d77c19c1336bebe9043094aa68`. The fixture source SHA-256 is verified immediately before transfer. |
| Fix 3 collision cleanup | The adapter records `created` only after `allocateInstance` returns and never calls cleanup when allocation fails, including a collision. |
| X1 component mismatch | The adapter now calls `executeCanaryTask` on the copied real `LimaRunnerController`, reports `PENDING` only, uses the dispatcher runner id, and calls the existing dispatcher-held verifier. |
| Fix 4 durable ownership / recovery | **Open.** The copied registry remains in memory and Scheduler checkpoints are not yet a durable live-launcher path. This blocks a GO verdict. |

## Provenance

Copied, reviewed from the read-only Antigravity tree before modification:

| File | Source SHA-256 | Consolidation SHA-256 |
| --- | --- | --- |
| `infra/lima/runner-contract.mjs` | `b08eab4ec5d7b5fa033a8c132a2413faa5df110191bb96114805007e45955adf` | same |
| `infra/lima/runner-controller.mjs` | `2dcdcc66476424d4c4b3ac7d758345754a43cc031b636ad7b2dbc1f1a3178646` | `766ab53917cb17ed78a9b181656975213432df0219f2bce6b2964a4ffcf32d46` |
| `infra/lima/runner-transport.mjs` | `0fb0b0c8516d8ecb982c1b8896b3cfaa89e92487db1ac4c296c3915bb88c839e` | same |
| `infra/lima/guest-supervisor.sh` | `b8bc97546e5a17123f7de8cfc4e61321653737cfb87be4d785058d06e2e6c71f` | same |
| `infra/lima/canary-fixture.js` | `cdd00649cd5874371d398b45a8e5c9782c6b78d096d94f32a64bc0dfd05b47d8` | `c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710` |

Changed integration files: `infra/lima/canary-adapter.mjs`,
`infra/lima/runner-controller.mjs`, `infra/lima/canary-fixture.js`, existing
M1-C.2 test adaptation, and `tests/m1-c3-r2-integration.test.mjs`.

## Canonical contract and policy

`ORCHESTOR_CANARY_V1` accepts only the exact two-element argv
`['/usr/bin/node', '/tmp/orchestor-canary-v1.js']`, requires 30 seconds or
less, fixed fixture/output hashes above, and rejects arbitrary command input
through the existing canary command validator. Generic execution is not used
by the adapter. No provider command appears in the fake transport invocation
record.

## Evidence and tests

`tests/m1-c3-r2-integration.test.mjs` invokes actual modules in this order:

`TrustedRunnerDispatcher -> LimaCanaryAdapter -> LimaRunnerController -> FakeLimaTransport`.

It proves a valid host capture completes and a forged/invalid captured output
is `RECOVERY_REQUIRED`. The full suite passed: **132 passed, 0 failed, 2
skipped** (existing sandbox-gated SI-10/SI-11). `git diff --check` passed.

## Remaining mandatory gaps

The following acceptance criteria are not complete and therefore this work is
blocked: durable ownership/intent records with fsync before create; restart
recovery and operator quarantine release; exact collision checks inside the
controller registry (the adapter guard is not a substitute); failure-injection
coverage for terminal journal persistence and interrupted cleanup; a
single-use, SHA-bound, scrubbed-environment live launcher; and the complete
adversarial matrix requested by the Director.

## Proposed live-canary procedure (not executed)

1. An operator reviews frozen hashes and runs a one-shot launcher that refuses
   execution unless an explicit plan-SHA-bound authorization is supplied.
2. The launcher uses absolute, hash-pinned `limactl`, template, supervisor and
   fixture paths with a scrubbed environment and retries disabled.
3. Before create, it fsyncs the ownership intent; after create it fsyncs the
   confirmed identity; after completion it requires host-copied output,
   verified cleanup, and terminal journal persistence.
4. Any ambiguity quarantines the instance and blocks dependents; it never
   replays or deletes an instance without the persisted attempt proof.

No `ProductionLimaTransport` execution was performed.
