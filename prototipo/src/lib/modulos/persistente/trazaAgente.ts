const nombres = {
  codex: 'Codex',
  claude: 'Claude',
  agy: 'Antigravity',
  antigravity: 'Antigravity',
} as const;

const roles = {
  supervisor: 'supervisor',
  implementer: 'implementador',
  implementador: 'implementador',
  auditor: 'auditor',
  redactor: 'redactor',
  ejecutor: 'ejecutor',
  verificador: 'verificador',
  planificador: 'planificador',
} as const;

export interface AgenteTraza {
  nombre: (typeof nombres)[keyof typeof nombres];
  rol?: (typeof roles)[keyof typeof roles];
}

export function leerAgenteTraza(titulo?: string | null): AgenteTraza | undefined {
  const partes = titulo?.trim().toLowerCase().split('·').map(parte => parte.trim());
  if (!partes || partes.length !== 2) return;
  const [agente, rol] = partes;
  if (!agente || !rol || !Object.hasOwn(nombres, agente)) return;
  return {
    nombre: nombres[agente as keyof typeof nombres],
    rol: Object.hasOwn(roles, rol) ? roles[rol as keyof typeof roles] : undefined,
  };
}
