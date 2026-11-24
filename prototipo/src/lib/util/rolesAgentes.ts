/** Agentes que Fiber admite en cualquier rol (supervisor, implementador o auditor). */
export const AGENTES = ['claude', 'codex', 'antigravity'] as const;
export type Agente = (typeof AGENTES)[number];
export const NOMBRE_AGENTE: Record<Agente, string> = {
  claude: 'Claude',
  codex: 'Codex',
  antigravity: 'Antigravity (agy)',
};

export const ESFUERZOS = ['low', 'medium', 'high', 'xhigh', 'max'] as const;
export type Esfuerzo = (typeof ESFUERZOS)[number];
export const ETIQUETA_ESFUERZO: Record<Esfuerzo, string> = {
  low: 'Bajo (low)',
  medium: 'Medio (medium)',
  high: 'Alto (high)',
  xhigh: 'Muy alto (xhigh)',
  max: 'Máximo (max)',
};

export const MODELOS_SUGERIDOS: Record<Agente, ReadonlyArray<{ valor: string; etiqueta: string }>> = {
  claude: [
    { valor: 'claude-sonnet-4-6', etiqueta: 'claude-sonnet-4-6' },
    { valor: 'claude-opus-4-6', etiqueta: 'claude-opus-4-6' },
    { valor: 'claude-haiku-4-5', etiqueta: 'claude-haiku-4-5' },
  ],
  codex: [
    { valor: 'gpt-5.4', etiqueta: 'gpt-5.4' },
    { valor: 'gpt-5.3-codex', etiqueta: 'gpt-5.3-codex' },
    { valor: 'o3', etiqueta: 'o3' },
  ],
  antigravity: [
    { valor: 'gemini-3.1-pro', etiqueta: 'gemini-3.1-pro' },
    { valor: 'gemini-3-flash', etiqueta: 'gemini-3-flash' },
  ],
};

export interface ConfigModelo {
  modelo?: string;
  esfuerzo?: Esfuerzo;
}

export interface ConfigRol {
  agente: Agente;
  modelo: string;
  esfuerzo: Esfuerzo | '';
}

export interface ConfigRolesMision {
  supervisor: ConfigRol;
  implementador: ConfigRol;
  auditor: ConfigRol;
}

/** Valores por omisión: funcionan sin que el usuario toque nada. */
export const ROLES_POR_DEFECTO = {
  implementador: 'codex',
  supervisor: 'claude',
  auditor: 'claude',
} as const satisfies Record<string, Agente>;

export const ESFUERZO_POR_DEFECTO = {
  supervisor: 'medium',
  implementador: 'high',
  auditor: 'high',
} as const satisfies Record<string, Esfuerzo>;

export function crearConfigRolesPorDefecto(): ConfigRolesMision {
  return {
    supervisor: { agente: ROLES_POR_DEFECTO.supervisor, modelo: '', esfuerzo: ESFUERZO_POR_DEFECTO.supervisor },
    implementador: { agente: ROLES_POR_DEFECTO.implementador, modelo: '', esfuerzo: ESFUERZO_POR_DEFECTO.implementador },
    auditor: { agente: ROLES_POR_DEFECTO.auditor, modelo: '', esfuerzo: ESFUERZO_POR_DEFECTO.auditor },
  };
}

/** El auditor no puede ser el implementador: si coinciden, se elige otro agente. */
export function auditorIndependiente(implementador: Agente, auditor: Agente): Agente {
  if (auditor !== implementador) return auditor;
  return AGENTES.find((a) => a !== implementador && a === ROLES_POR_DEFECTO.auditor) ?? AGENTES.find((a) => a !== implementador)!;
}

const REGEX_MODELO = /^[A-Za-z0-9._:-]+$/;

/** Valida un identificador de modelo igual que `valor_modelo_valido` en fiber-rs. */
export function validarNombreModelo(valor: string): boolean {
  return valor.length > 0 && valor.length <= 64 && !valor.startsWith('-') && REGEX_MODELO.test(valor);
}

export function esAgenteValido(valor: unknown): valor is Agente {
  return typeof valor === 'string' && (AGENTES as readonly string[]).includes(valor);
}

export function esEsfuerzoValido(valor: unknown): valor is Esfuerzo {
  return typeof valor === 'string' && (ESFUERZOS as readonly string[]).includes(valor);
}

export function validarConfigModelo(cfg: unknown): { ok: boolean; error?: string } {
  if (cfg === undefined || cfg === null) return { ok: true };
  if (typeof cfg !== 'object') {
    return { ok: false, error: 'La configuración de modelo debe ser un objeto JSON válido' };
  }
  const { modelo, esfuerzo } = cfg as { modelo?: unknown; esfuerzo?: unknown };
  if (modelo !== undefined && modelo !== null) {
    if (typeof modelo !== 'string' || !validarNombreModelo(modelo)) {
      return {
        ok: false,
        error: 'Modelo inválido: usa entre 1 y 64 caracteres [A-Za-z0-9._:-] sin guion inicial',
      };
    }
  }
  if (esfuerzo !== undefined && esfuerzo !== null) {
    if (!esEsfuerzoValido(esfuerzo)) {
      return {
        ok: false,
        error: 'Esfuerzo inválido: usa low, medium, high, xhigh o max',
      };
    }
  }
  return { ok: true };
}

export function normalizarConfigModelo(rol: Pick<ConfigRol, 'modelo' | 'esfuerzo'>): ConfigModelo | undefined {
  const modelo = rol.modelo.trim();
  const esfuerzo = rol.esfuerzo;
  const cfg: ConfigModelo = {};
  if (modelo) cfg.modelo = modelo;
  if (esfuerzo) cfg.esfuerzo = esfuerzo;
  return Object.keys(cfg).length > 0 ? cfg : undefined;
}

export function validarConfigRolesMision(roles: ConfigRolesMision): { ok: boolean; error?: string } {
  for (const [etiqueta, rol] of [
    ['supervisor', roles.supervisor],
    ['implementador', roles.implementador],
    ['auditor', roles.auditor],
  ] as const) {
    if (!esAgenteValido(rol.agente)) {
      return { ok: false, error: `Agente de ${etiqueta} no soportado` };
    }
    const modelo = rol.modelo.trim();
    if (modelo && !validarNombreModelo(modelo)) {
      return {
        ok: false,
        error: `Modelo inválido en ${etiqueta}: usa [A-Za-z0-9._:-] sin guion inicial (máx. 64 caracteres)`,
      };
    }
    if (rol.esfuerzo && !esEsfuerzoValido(rol.esfuerzo)) {
      return { ok: false, error: `Esfuerzo inválido en ${etiqueta}` };
    }
  }
  if (roles.auditor.agente === roles.implementador.agente) {
    return { ok: false, error: 'El auditor no puede ser el mismo agente que implementa' };
  }
  return { ok: true };
}

/** Aplica los roles, modelos y esfuerzo elegidos a una copia del manifiesto S0. */
export function aplicarRolesAManifiesto(
  manifiesto: Record<string, unknown>,
  roles: ConfigRolesMision,
): Record<string, unknown> {
  const auditor = auditorIndependiente(roles.implementador.agente, roles.auditor.agente);
  const supCfg = normalizarConfigModelo(roles.supervisor);
  const audCfg = normalizarConfigModelo(roles.auditor);
  const impCfg = normalizarConfigModelo(roles.implementador);

  const copia: Record<string, unknown> = { ...manifiesto };
  copia.supervisor = roles.supervisor.agente;
  copia.auditor = auditor;

  if (supCfg) copia.supervisor_config = supCfg;
  else delete copia.supervisor_config;

  if (audCfg) copia.auditor_config = audCfg;
  else delete copia.auditor_config;

  if (Array.isArray(copia.assignments) && copia.assignments.length > 0) {
    copia.assignments = copia.assignments.map((item, idx) => {
      if (!item || typeof item !== 'object') return item;
      const asign = { ...(item as Record<string, unknown>) };
      if (idx === 0) {
        asign.agent = roles.implementador.agente;
        if (impCfg) asign.config = impCfg;
        else delete asign.config;
      }
      return asign;
    });
  }

  return copia;
}
