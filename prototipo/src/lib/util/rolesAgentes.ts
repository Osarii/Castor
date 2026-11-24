/** Agentes que Fiber admite en cualquier rol (supervisor, implementador o auditor). */
export const AGENTES = ['claude', 'codex', 'antigravity'] as const;
export type Agente = (typeof AGENTES)[number];
export const NOMBRE_AGENTE: Record<Agente, string> = { claude: 'Claude', codex: 'Codex', antigravity: 'Antigravity' };

/** Valores por omisión: funcionan sin que el usuario toque nada. */
export const ROLES_POR_DEFECTO = { implementador: 'codex', supervisor: 'claude', auditor: 'claude' } as const satisfies Record<string, Agente>;

/** El auditor no puede ser el implementador: si coinciden, se elige otro agente. */
export function auditorIndependiente(implementador: Agente, auditor: Agente): Agente {
  if (auditor !== implementador) return auditor;
  return AGENTES.find((a) => a !== implementador && a === ROLES_POR_DEFECTO.auditor) ?? AGENTES.find((a) => a !== implementador)!;
}
