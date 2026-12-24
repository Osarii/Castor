/** Agentes que Fiber admite en cualquier rol (supervisor, implementador o auditor). */
export const AGENTES = ['claude', 'codex', 'antigravity', 'gemini', 'personalizado'] as const;
export const REVISORES_API = ['deepseek', 'openrouter'] as const;
export type Agente = (typeof AGENTES)[number];
export type AgenteRol = Agente | (typeof REVISORES_API)[number];
export const NOMBRE_AGENTE: Record<AgenteRol, string> = {
  gemini: 'Gemini CLI',
  deepseek: 'DeepSeek API',
  openrouter: 'OpenRouter API',
  personalizado: 'Agente personalizado',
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

export const MODELOS_SUGERIDOS: Record<AgenteRol, ReadonlyArray<{ valor: string; etiqueta: string }>> = {
  gemini: [],
  deepseek: [],
  openrouter: [],
  personalizado: [],
  claude: [
    { valor: 'claude-sonnet-5-5', etiqueta: 'claude-sonnet-5-5' },
    { valor: 'claude-opus-5-5', etiqueta: 'claude-opus-5-5' },
    { valor: 'claude-haiku-5-5', etiqueta: 'claude-haiku-5-5' },
    { valor: 'claude-fable-5-2', etiqueta: 'claude-fable-5-2' },
  ],
  codex: [
    { valor: 'gpt-6.2-sol', etiqueta: 'gpt-6.2-sol' },
    { valor: 'gpt-6.3-astra', etiqueta: 'gpt-6.3-astra' },
    { valor: 'gpt-6.1-sol', etiqueta: 'gpt-6.1-sol' },
    { valor: 'gpt-6.1-terra', etiqueta: 'gpt-6.1-terra' },
    { valor: 'gpt-6-luna', etiqueta: 'gpt-6-luna' },
  ],
  antigravity: [
    { valor: 'gemini-helium', etiqueta: 'gemini-helium' },
    { valor: 'gemini-4-neon', etiqueta: 'gemini-4-neon' },
    { valor: 'gemini-4-carbon', etiqueta: 'gemini-4-carbon' },
    { valor: 'gemini-4-hydrogen', etiqueta: 'gemini-4-hydrogen' },
  ],
};

export interface ConfigModelo {
  modelo?: string;
  esfuerzo?: Esfuerzo;
}

export interface ConfigRol {
  agente: AgenteRol;
  modelo: string;
  esfuerzo: Esfuerzo | '';
}

export interface ConfigRolesMision {
  supervisor: ConfigRol;
  implementador: ConfigRol & { agente: Agente };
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

/** Conserva la preferencia por un auditor distinto en las variantes con reemplazo. */
export function auditorIndependiente(implementador: Agente, auditor: AgenteRol): AgenteRol {
  if (auditor !== implementador) return auditor;
  return AGENTES.find((a) => a !== implementador && a === ROLES_POR_DEFECTO.auditor) ?? AGENTES.find((a) => a !== implementador)!;
}

const REGEX_MODELO = /^[A-Za-z0-9._:/-]+$/;

/** Valida un identificador de modelo igual que `valor_modelo_valido` en fiber-rs. */
export function validarNombreModelo(valor: string): boolean {
  return valor.length > 0 && valor.length <= 64 && !valor.startsWith('-') && REGEX_MODELO.test(valor);
}

export function esAgenteValido(valor: unknown): valor is Agente {
  return typeof valor === 'string' && (AGENTES as readonly string[]).includes(valor);
}

export function esRevisorValido(valor: unknown): valor is AgenteRol {
  return esAgenteValido(valor) || (REVISORES_API as readonly unknown[]).includes(valor);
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
        error: 'Modelo inválido: usa entre 1 y 64 caracteres [A-Za-z0-9._:/-] sin guion inicial',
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
    if (!(etiqueta === 'implementador' ? esAgenteValido(rol.agente) : esRevisorValido(rol.agente))) {
      return { ok: false, error: `Agente de ${etiqueta} no soportado` };
    }
    const modelo = rol.modelo.trim();
    if (!esAgenteValido(rol.agente) && !modelo) {
      return { ok: false, error: `Indica un modelo para el rol de ${etiqueta} por API` };
    }
    if (modelo && !validarNombreModelo(modelo)) {
      return {
        ok: false,
        error: `Modelo inválido en ${etiqueta}: usa [A-Za-z0-9._:/-] sin guion inicial (máx. 64 caracteres)`,
      };
    }
    if (rol.esfuerzo && !esEsfuerzoValido(rol.esfuerzo)) {
      return { ok: false, error: `Esfuerzo inválido en ${etiqueta}` };
    }
  }
  return { ok: true };
}

/** Aplica los roles, modelos y esfuerzo elegidos a una copia del manifiesto S0. */
export function aplicarRolesAManifiesto(
  manifiesto: Record<string, unknown>,
  roles: ConfigRolesMision,
): Record<string, unknown> {
  const supCfg = normalizarConfigModelo(roles.supervisor);
  const audCfg = normalizarConfigModelo(roles.auditor);
  const impCfg = normalizarConfigModelo(roles.implementador);

  const copia: Record<string, unknown> = { ...manifiesto };
  copia.supervisor = roles.supervisor.agente;
  copia.auditor = roles.auditor.agente;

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
