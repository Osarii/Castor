export type AgenteIcono = 'codex' | 'claude' | 'antigravity' | 'generico';

/** Normaliza el identificador o nombre visible de un agente hacia la silueta oficial correspondiente. */
export function resolverAgenteIcono(agente: string | null | undefined): AgenteIcono {
  const limpio = (agente ?? '').trim().toLowerCase();
  if (!limpio) return 'generico';

  if (
    limpio === 'codex'
    || limpio === 'openai'
    || /^(?:codex|openai)[\s:_-]/.test(limpio)
  ) {
    return 'codex';
  }

  if (
    limpio === 'claude'
    || limpio === 'anthropic'
    || /^(?:claude|anthropic)[\s:_-]/.test(limpio)
  ) {
    return 'claude';
  }

  if (
    limpio === 'agy'
    || limpio === 'gravity'
    || limpio === 'antigravity'
    || limpio === 'google-antigravity'
    || limpio === 'google antigravity'
    || /^(?:agy|gravity|antigravity)[\s:_-]/.test(limpio)
  ) {
    return 'antigravity';
  }

  return 'generico';
}
