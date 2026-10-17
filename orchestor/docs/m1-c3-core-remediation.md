# M1-C.3 core remediation

Status: **STOP FOR SECURITY RE-REVIEW**. This is an offline fake-Lima change;
no VM, provider, global configuration, commit, merge, or push was used.

## Root causes

- A transport receipt could claim `VERIFIED_TRUSTED`, and an adapter-injected
  verifier could turn an execution result into that claim.
- The canary adapter synthesized expected fixture evidence instead of checking
  captured output, so a zero exit code was too close to success.
- Scheduler completion did not require the trusted attempt's final, cleanup
  confirmed journal record.

## Code changes

- `src/trusted-runner.mjs` rejects every transport-supplied
  `VERIFIED_TRUSTED` claim. A required, host-owned `hostVerifier` receives a
  cloned, bound request/receipt and is the only path that yields the trusted
  scheduler result. Receipt validation binds session, plan SHA, base SHA, task
  and attempt identity, runner identity, scopes, transport, status and bounded
  evidence; a changed observed receipt is rejected as conflicting.
- `infra/lima/canary-adapter.mjs` registers the immutable
  `ORCHESTOR_CANARY_V1` output and SHA-256 expectation at host construction.
  It records captured fake-transport output, exit code, instance ID and all
  request identities as evidence, but emits only `PENDING`. The host verifier
  checks the full evidence binding, exact output/digest and exit code before
  returning `VERIFIED_TRUSTED`.
- `src/m0-dag-scheduler.mjs` refuses trusted completion unless the persisted
  journal says `COMPLETED`, `cleanup_status: CONFIRMED`, successful terminal
  outcome, and host verification. Interrupted dispatch, result, verification,
  or cleanup journals restore as `BLOCKED_RECOVERY`; they are never replayed.
- `src/m0-simulation-workflow.mjs` is the actual durable handoff used by the
  scheduler integration: every checkpoint atomically writes the scheduler
  snapshot before execution proceeds. Its restart test confirms uncertain work
  becomes recovery-required rather than being redispatched.

## Regression coverage

`tests/trusted-runner.test.mjs` covers forged trusted claims, provenance and
attempt mismatches, stale plan/base/scope identities, conflicting receipts,
cleanup failure, cancellation race, and every nonterminal journal phase on
restart. `tests/m1-c2-lima-integration.test.mjs` covers captured wrong output,
zero exit with invalid output, valid output with a failed exit, fake verifier
claims, cleanup failure, duplicate dispatch, and dependent release only after
cleanup-confirmed host verification.

## Test results

- `node --test tests/trusted-runner.test.mjs tests/m1-c2-lima-integration.test.mjs`: **13 pass, 0 fail**.
- `npm test`: **130 pass, 0 fail, 2 NOT_EXECUTED**. The two expected isolation-
  gated tests remain not executed because `ORCHESTOR_SECURITY_SANDBOX` is not
  `verified`.

## Remaining trust assumptions and integration risks

- This is verification of host-captured fake-Lima transport evidence, not
  cryptographic guest/VM attestation. A real Lima controller must supply an
  authenticated host capture channel before it can be enabled.
- `hostVerifier` is deliberately an explicit host dependency. Production
  wiring must construct it from the immutable fixture registry, never from
  guest data or adapter configuration.
- The durable path proven here is `M0SimulationWorkflow`'s atomic checkpoint.
  Any future live scheduler integration must use an equally synchronous,
  durable checkpoint callback; otherwise it must fail closed as recovery
  required.

## Repository state

- Git root: `/Users/osariii/Documents/ORCHESTOR_M0_CONSOLIDATION`
- Branch: `feature/m0-consolidation`
- HEAD: `399378b2a1abb2a553636c460d6b43a395494a6c`
- Existing unrelated uncommitted work was preserved. This remediation changes
  `src/trusted-runner.mjs`, `src/m0-dag-scheduler.mjs`,
  `infra/lima/canary-adapter.mjs`, the two M1-C tests, and this document.
