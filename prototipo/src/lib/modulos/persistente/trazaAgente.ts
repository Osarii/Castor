const nombres = {
  codex: 'Codex',
  claude: 'Claude',
  gemini: 'Gemini',
  agy: 'Antigravity',
  antigravity: 'Antigravity',
} as const;

const roles = {
  supervisor: 'supervisor',
  implementer: 'implementador',
  implementador: 'implementador',
  auditor: 'auditor',
  destrabador: 'destrabador',
  redactor: 'redactor',
  ejecutor: 'ejecutor',
  verificador: 'verificador',
  planificador: 'planificador',
} as const;

export interface AgenteTraza {
  nombre: string;
  rol?: (typeof roles)[keyof typeof roles];
}

export function rolAgenteTraza(rol: string | null): AgenteTraza['rol'] {
  return rol && Object.hasOwn(roles, rol) ? roles[rol as keyof typeof roles] : undefined;
}

export function leerAgenteTraza(titulo?: string | null): AgenteTraza | undefined {
  const partes = titulo?.trim().toLowerCase().split('·').map(parte => parte.trim());
  if (!partes || partes.length !== 2) return;
  const [agente, rol] = partes;
  if (!agente || !rol || !Object.hasOwn(nombres, agente)) return;
  return {
    nombre: nombres[agente as keyof typeof nombres],
    rol: rolAgenteTraza(rol),
  };
}
