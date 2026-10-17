# ORCHESTOR M1-C.4B SI-09 Hotfix

## Root cause

SI-09 correctly found two forbidden statements in the launcher:

```js
import { execFileSync } from 'node:child_process';
execFileSync('git', ['-C', root, 'rev-parse', 'HEAD'], { encoding: 'utf8' });
```

They bypassed `safe-git`'s physical identity checks, protected-metadata
fingerprints, fixed binary, argument allowlist, configuration overrides, and
minimal environment. Hard-coded arguments did not make that bypass safe.

## Correction

The launcher now resolves the containing registered linked worktree through
`registeredWorktreeIdentity`, then executes only the fixed request through
`createSafeGit`:

```js
return createSafeGit(registeredWorktreeIdentity({ worktree: dirname(root) }))
  .run(['rev-parse', 'HEAD']).trim();
```

`registeredWorktreeIdentity` is a narrow safe-git extension. It requires a
physical worktree, a non-symlink gitlink with an absolute path, exact
`.git/worktrees/<name>` layout, and the existing `worktreeIdentity` metadata
checks. It supports the established uppercase consolidation worktree name only
on this resolver path; normal caller-provided worktree identities keep their
existing lowercase policy. Failures map to `REPOSITORY_HEAD_UNAVAILABLE`.

## Evidence

- `node --test tests/security-m0-integration.test.mjs`: 9 pass, 0 fail, 2
  intentional `NOT_EXECUTED` (SI-10/SI-11).
- `node --test tests/m1-c4-one-shot-launcher.test.mjs tests/m1-c3-r2-integration.test.mjs`:
  8 pass, 0 fail.
- `npm test`: 140 total, 138 pass, 0 fail, 2 `NOT_EXECUTED`.
- `git diff --check`: pass.

The launcher tests cover the registered correct base SHA, an incorrect base
SHA, an untrusted repository identity, and the existing one-shot behavior.
SI-09 itself proves no `execFileSync`, `execSync`, `spawnSync`, `git` literal,
or `-C` argument exists outside `safe-git.mjs` in `src/` or `server/`.

## Changed files and SHA-256

```text
2cc6172d403da1332c1925e4694ba5ff461b7b26520f18e0fe8b8fca113c254d  src/m1-c4-one-shot-launcher.mjs
39a93050081a37332adc9a017e50d6b93128242b808d37dc46c93d874b14472c  src/safe-git.mjs
90f616bd02439c1f2c839692585e3860d083111d79fbc440c9d8caeb8c2f507e  infra/lima/m1-c4-source-manifest.json
d497b2ab273f84d4fd859b682ac0d06c05c46df84fb9f736f785e2bbbe29c24c  tests/m1-c4-one-shot-launcher.test.mjs
```

`infra/lima/m1-c4-source-manifest.json` was updated to pin both loaded files.
The Lima template was not changed.

## Security impact and remaining blockers

The SI-09 bypass is closed without weakening the scanner or removing SHA
binding. No VM or provider path was run. Live execution remains blocked pending
the previously required independent review, a verified and pinned `limactl`,
and Director authorization.

**STOP FOR DIRECTOR REVIEW.**
