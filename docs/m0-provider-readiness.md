# M0 Codex Provider Readiness (Preflight)

Implementation: [`src/m0-provider-preflight.mjs`](../src/m0-provider-preflight.mjs) · Tests: [`tests/m0-provider-preflight.test.mjs`](../tests/m0-provider-preflight.test.mjs)

Governing rules (not restated here): [Security Rules](../../docs/rules/SECURITY_RULES.md), [Agent Rules](../../docs/rules/AGENT_RULES.md), [Research Rules](../../docs/rules/RESEARCH_RULES.md).

> [!IMPORTANT]
> This subsystem is **preflight only**. It does not spawn processes (the module does not import `node:child_process`), does not write to the filesystem, and does not read credential material. A `ready: true` result is **not** permission to run inference: execution remains gated by `invokeAuthorized` in [`src/provider-bridge.mjs`](../src/provider-bridge.mjs), which independently re-verifies isolation and authorization.

## 1. Flow

```mermaid
flowchart TD
  IN["assessCodexReadiness(input)"] --> ROOT["Isolation root + worktree (physical, owned, no overlap)"]
  ROOT --> EXE["Executable identity (canonical path, owner, mode, location pin, sha256 pin, no interpreter)"]
  EXE --> HOME["CODEX_HOME (physical dir, 0700, owned, inside isolation root, not global, entry allowlist)"]
  HOME --> ENV["Launch env (key allowlist, CODEX_HOME bound, HOME isolated, XDG/TMPDIR inside root)"]
  ENV --> GLOB["Global config (managed paths absent)"]
  GLOB --> AUTH["Authentication (attestation + metadata-only material check)"]
  AUTH --> ISO["Runtime isolation (VERIFIED + wrap)"]
  ISO --> R{"reasons empty?"}
  R -- yes --> READY["ready: true"]
  R -- no --> NR["ready: false"]
  READY --> PERM["permission: authorization bound to plan/base/provider/model/budget"]
  NR --> DENY["permission.granted: false (READINESS_NOT_MET)"]
  PERM --> OUT["report (execution_performed: false)"]
  DENY --> OUT
```

## 2. API contract

```js
import { assessCodexReadiness } from './src/m0-provider-preflight.mjs';
const report = assessCodexReadiness({
  executable,            // absolute canonical path of the Codex binary
  expectedExecutable,    // { path, sha256 } — location pin and digest pin (both required)
  codexHome,             // isolated CODEX_HOME (absolute, physical, 0700)
  isolationRoot,         // root that must contain CODEX_HOME, HOME, XDG_*, TMPDIR
  worktree,              // task worktree; must not overlap the isolation root or CODEX_HOME
  launchEnv,             // the exact env planned for the child (required; never defaults to process.env)
  codexConfigSha256,     // required only if CODEX_HOME/config.toml exists
  authAttestation,       // { method: 'isolated_login' | 'api_key_env', attested_by }
  isolation,             // defaults to verifyRuntimeIsolation(); tests may inject a double
  authorization,         // same shape as invokeAuthorized's authorization
  binding,               // { plan_hash, base_sha, model, budget } the authorization must match
  realHome,              // defaults to the passwd home (not $HOME)
  managedConfigPaths,    // defaults to ['/etc/codex']
});
```

Report (`schema: 'orchestor.codex-readiness/v1'`):

| Field | Meaning |
| --- | --- |
| `ready` | `true` only when `reasons` is empty |
| `reasons[]` | `{ code, subject }`, de-duplicated and sorted by `REASON_CODES` catalog order, then subject |
| `permission.granted` | `true` only when ready **and** the authorization matches the binding; reasons from `PERMISSION_CODES` |
| `checks.*` | Per-check evidence (paths, digests, env **key names only**, credential presence booleans) |
| `ignore_user_config_trusted` | Always `false`; `--ignore-user-config` is never accepted as isolation evidence |
| `execution_performed` | Always `false` |
| `assessment_sha256` | SHA-256 over the canonical JSON of the report; identical inputs yield identical hashes |

Helpers: `fingerprintGlobalCodexState({ realHome, managedConfigPaths })` + `compareGlobalFingerprints(before, after)` record metadata only (type, mode, size, mtime, inode; never contents) for `~/.codex` and the managed paths, so a future launcher can detect global mutation after a run.

## 3. Rejection codes

| Group | Codes |
| --- | --- |
| Input / boundaries | `INPUT_INVALID`, `ISOLATION_ROOT_INVALID`, `WORKTREE_INVALID` |
| Executable | `EXECUTABLE_PATH_INVALID`, `_MISSING`, `_SYMLINK`, `_NOT_CANONICAL`, `_NOT_REGULAR`, `_NOT_EXECUTABLE`, `_UNSAFE_OWNER`, `_UNSAFE_PERMISSIONS`, `_LOCATION_MISMATCH`, `_DIGEST_UNPINNED`, `_DIGEST_MISMATCH`, `_INTERPRETER_UNPINNED` |
| CODEX_HOME | `CODEX_HOME_PATH_INVALID`, `_MISSING`, `_SYMLINK`, `_NOT_CANONICAL`, `_NOT_DIRECTORY`, `_UNSAFE_OWNER`, `_UNSAFE_PERMISSIONS`, `_IS_GLOBAL`, `_OUTSIDE_ISOLATION_ROOT`, `_OVERLAPS_WORKTREE`, `_UNEXPECTED_ENTRY`, `_ENTRY_SYMLINK`, `_ENTRY_UNSAFE`, `CODEX_CONFIG_UNPINNED`, `CODEX_CONFIG_MISMATCH` |
| Launch env | `LAUNCH_ENV_UNEXPECTED_VARIABLE`, `_CODEX_HOME_UNBOUND`, `_HOME_NOT_ISOLATED`, `_INHERITED_CONFIG_PATH` |
| Global config | `GLOBAL_CONFIG_DEPENDENCY`, `GLOBAL_CONFIG_UNVERIFIABLE` |
| Authentication | `AUTH_UNVERIFIED`, `AUTH_MATERIAL_MISSING`, `AUTH_MATERIAL_UNSAFE`, `AUTH_MATERIAL_SHARED` |
| Isolation | `ISOLATION_UNVERIFIED` |
| Permission | `READINESS_NOT_MET`, `AUTHORIZATION_REQUIRED`, `AUTHORIZATION_INVALID` |

Any unexpected filesystem error during inspection is reported as `INPUT_INVALID` with subject `inspection:<errno>` (fail closed).

## 4. Design notes

- **Fresh home per attempt.** `CODEX_HOME` may contain only `auth.json` and `config.toml`. Any other entry (for example `sessions/` or `log/` left by an earlier run) is rejected, so a reused home cannot carry state between attempts.
- **Credentials.** `auth.json` is inspected via `lstat` only: regular file, owner, `0600`, `nlink === 1`, and an inode distinct from `~/.codex/auth.json`. A byte-for-byte copy cannot be detected without reading the file, so the `isolated_login` attestation must assert that the login was performed inside the isolated home. Copying credentials in is outside policy.
- **`config.toml`** can enable MCP servers or widen `sandbox_mode`, so its presence requires a caller-supplied SHA-256 pin.
- **Script launchers are rejected.** A `#!` interpreter (for example the npm `codex.js` with `#!/usr/bin/env node`) is resolved through `PATH` and is not covered by the executable digest.
- The **authorization predicate** mirrors `invokeAuthorized` (which is not exported). It is advisory and does not replace that gate.

## 5. Evidence status

| Claim | Status |
| --- | --- |
| Codex reads `CODEX_HOME` (default `~/.codex`) for config and `auth.json` | `LIKELY` (public Codex CLI docs; not re-verified in this phase) |
| `/etc/codex` holds system/managed configuration that can override user settings | `LIKELY` (not present on the reference host; path is configurable) |
| Global configuration was modified despite `--ignore-user-config` | `VERIFIED` by prior Codex testing (operator report); treated as a hard constraint |
| Codex honours `OPENAI_API_KEY` / `CODEX_API_KEY` from the environment | `UNKNOWN`; presence-only check |

## 6. Blockers before real Codex execution

1. **Runtime isolation:** [`verifyRuntimeIsolation`](../src/isolation.mjs) always returns `UNAVAILABLE`, so production readiness is always `ISOLATION_UNVERIFIED`.
2. **Broker environment:** [`runCommand`](../src/broker.mjs) replaces the child env with `{ PATH, LANG, LC_ALL }`. `CODEX_HOME` and `HOME` cannot reach Codex, so Codex would fall back to undefined home resolution. The isolation `wrap` (or a broker extension) must inject exactly the `launchEnv` that was assessed.
3. **Executable identity:** the reference host's `codex` (`~/.local/bin/codex`) is a symlink to an npm `codex.js` script (`#!/usr/bin/env node`). A pinned native binary path and its SHA-256 must be provisioned.
4. **Authentication provisioning:** there is no supervised flow yet to perform an isolated login (or inject an API key through the broker) without touching `~/.codex`.
5. **Post-run mutation check:** `fingerprintGlobalCodexState` exists, but nothing calls it before or after `executeProvider` yet.
6. **Single gate:** readiness is not yet wired into `invokeAuthorized`. That integration belongs to the Codex-owned API work.
