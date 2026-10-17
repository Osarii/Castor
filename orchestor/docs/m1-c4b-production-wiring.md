# ORCHESTOR M1-C.4B — Production Wiring Evidence

## Status

**BLOCKED_WITH_CAUSE** — offline wiring is ready for independent review, but no
review has authorized a VM run. `limactl` is not installed at the pinned launch
path and its executable digest is therefore not recorded. No VM, provider,
credential, commit, merge, or push was performed.

## F1–F5 disposition

- **F1:** `m1-c4-source-manifest.json` pins every launcher runtime module, the
  fixture, supervisor, template, and CLI. The approval binds that manifest's
  SHA-256; the launcher only accepts its own repository root and rechecks before
  consumption. An altered manifest or source fails closed.
- **F2:** approvals live only in `$HOME/.orchestor-m1-c4-authorizations` for the
  CLI. `used/<approval-id>.json` is created atomically and durably before
  dispatch. A global exclusive lock rejects overlapping dispatch; changing
  `--state-dir` cannot replay an approval.
- **F3:** the adapter marks allocation as attempted before invoking create and
  always asks the controller to clean it up. The controller preserves an
  ambiguously-created, unproven VM and returns `CLEANUP_UNCONFIRMED`; it cannot
  be journaled as confirmed cleanup or release dependent work.
- **F4:** the parser accepts exactly one of `--preflight`,
  `--prepare-authorization`, `--authorize`, or `--execute`. Unknown options and
  multiple modes are rejected. Preflight requires an already approved identity
  and cannot dispatch.
- **F5:** preparation verifies the actual registered repository `HEAD`. Approval
  binds session, plan SHA, base SHA, task, scopes, fixture SHA, manifest SHA and
  fixed execution identity. Authorization is a trusted-local-terminal ceremony:
  only an interactive terminal may type `AUTHORIZE <approval-id>`; a flag or
  editable approval checksum is not authorization.

The trust boundary is the operator account and its protected home directory.
Host administrators can still alter it; that is outside this CLI-first MVP.

## Imported template and pins

The reviewed Antigravity template was checked before and after import:

```text
2a7483ff59e20f72bcf34d81571e304ddb82ff750d6e5a99e81c6292768d11d7  infra/lima/orchestor-runner.yaml
sha512:56c0bd55b6623f2739f377e983d2872e7b208d0cb9c3ba4e93d3f72929026da03637c598b3bd472b29998c31c8a4c17d8e6ae1c556852a8b83a66a09bf5c2b37  Debian image
d9ecb18f88506585040db4cee9136867607a6c049a822fbe3a1b6959e08ad917  /opt/local/bin/qemu-system-x86_64
0018c3eab8696020667e02e6238ff2856636411125caabaa26632e4e1384ac71  guest-supervisor.sh
c467b4a04eb8647e94128881ce11b53a0f17639c7b85bfce3403db843e587710  canary-fixture.js
```

The image remains digest-bound by the template. Node observed for this run was
`v22.23.2`. Lima and Node executable identity enforcement remains blocked until
the Director supplies the reviewed `limactl` binary/path and pins its SHA-256.
`limactl validate` was not run because no verified CLI is available.

## Production transport boundary

`createProductionController` constructs the only real path:

```text
Scheduler → TrustedRunnerDispatcher → LimaCanaryAdapter → LimaRunnerController → ProductionLimaTransport
```

`ProductionLimaTransport` uses `shell: false` and replaces the child environment
with `PATH=/opt/local/bin:/usr/local/bin:/usr/bin:/bin`, `HOME`, and `LANG=C`.
It does not inherit provider credentials, MCP variables, or SSH-agent settings.
The CLI's `--execute` still fails `LIVE_EXECUTION_DISABLED` unless an offline
fake transport is injected by tests; this is intentional under the current NO-GO.

## Offline evidence

`node --test tests/m1-c4-one-shot-launcher.test.mjs` passed: valid preflight,
alternate-root rejection, forged/deleted authority evidence, manifest tampering,
and global reuse across different state directories. The existing R2 suite also
passed for honest canary, forged guest output, ownership collision, timeout/error
handling, and dependency-release safety. `git diff --check` passed.

## Operator commands and future live preflight

```sh
node bin/m1-c4-one-shot-launcher.mjs --prepare-authorization --base-sha <HEAD>
node bin/m1-c4-one-shot-launcher.mjs --authorize --approval-id <id>
node bin/m1-c4-one-shot-launcher.mjs --preflight --base-sha <HEAD> --approval-id <id> --state-dir /private/path
```

Before a Director-authorized live run: independently hash the reviewed `limactl`,
QEMU, Node, supervisor, fixture, template and source manifest; confirm no Lima,
QEMU, or hostagent process exists; run the preflight above with a clean terminal;
inspect inventory; then obtain a fresh approval. Do not reuse an approval after
any interruption, crash, or power loss.

## Remaining limitations

The controlled `limactl` stand-in and full backend suite still need to be run for
the twenty-case acceptance matrix. There is no live `limactl` identity to pin,
no live environment evidence, and no independent post-change security audit.
