export function idCuentaCodexValido(id: unknown): id is string {
  return typeof id === 'string' && /^[a-z0-9-]{1,32}$/.test(id);
}

