import { existsSync } from 'node:fs';

// macOS removed sandbox-exec from supported developer workflows; no provider is launched until a separately verified launcher exists.
export function verifyRuntimeIsolation() {
  if (process.platform !== 'darwin') return { status: 'UNAVAILABLE', code: 'ISOLATION_UNAVAILABLE', evidence: 'macOS isolation is required' };
  return { status: 'UNAVAILABLE', code: 'ISOLATION_UNAVAILABLE', evidence: existsSync('/usr/bin/sandbox-exec') ? 'sandbox-exec present but no host-enforced policy proof' : 'sandbox-exec unavailable' };
}
