/**
 * Funciones puras de validación y formateo para la interfaz de Castor.
 * Sin dependencias externas.
 */

const CHANNEL_LABELS = {
  exacto: 'Exacto',
  lexico: 'Texto',
  semantico: 'Semántica',
  reranker: 'Reranker',
};

const CHANNEL_ORDER = ['exacto', 'lexico', 'semantico', 'reranker'];
const BASE_CHANNELS = ['exacto', 'lexico', 'semantico'];

/**
 * Valida que una URL sea segura y use únicamente protocolo http: o https:.
 * Retorna el href normalizado o null si no es válida o segura.
 *
 * @param {unknown} rawUrl
 * @returns {string | null}
 */
export function validateHttpUrl(rawUrl) {
  if (typeof rawUrl !== 'string') {
    return null;
  }
  const trimmed = rawUrl.trim();
  if (!trimmed) {
    return null;
  }
  try {
    const parsed = new URL(trimmed);
    if (parsed.protocol === 'http:' || parsed.protocol === 'https:') {
      return parsed.href;
    }
    return null;
  } catch {
    return null;
  }
}

/**
 * Formatea una duración en milisegundos para lectura humana.
 *
 * @param {unknown} ms
 * @returns {string}
 */
export function formatDurationMs(ms) {
  const num = Number(ms);
  if (!Number.isFinite(num) || num < 0) {
    return '0 ms';
  }
  if (num > 0 && num < 1) {
    return '< 1 ms';
  }
  if (num < 100) {
    return `${num.toFixed(1).replace(/\.0$/, '')} ms`;
  }
  return `${Math.round(num)} ms`;
}

/**
 * Extrae las insignias de canales ("por qué apareció") únicamente para
 * los canales cuyo rango sea un entero positivo (> 0).
 *
 * @param {Record<string, number> | null | undefined} rangos
 * @returns {Array<{ key: string, label: string, rank: number, text: string }>}
 */
export function getActiveRankBadges(rangos) {
  if (!rangos || typeof rangos !== 'object') {
    return [];
  }
  const badges = [];
  for (const key of CHANNEL_ORDER) {
    const rawRank = rangos[key];
    const rank = Number(rawRank);
    if (Number.isInteger(rank) && rank > 0) {
      const label = CHANNEL_LABELS[key] || key;
      badges.push({
        key,
        label,
        rank,
        text: `${label} #${rank}`,
      });
    }
  }
  return badges;
}

/**
 * Formatea la información de diagnóstico de un canal de búsqueda.
 *
 * @param {string} key
 * @param {{ usado?: boolean, resultados?: number, motivo?: string, duracion_ms?: number } | null | undefined} canal
 * @returns {{ key: string, label: string, usado: boolean, text: string }}
 */
export function formatChannelDiagnostic(key, canal) {
  const label = CHANNEL_LABELS[key] || key;
  if (!canal || typeof canal !== 'object') {
    const unusedWord = key === 'semantico' ? 'no usada' : 'no usado';
    return {
      key,
      label,
      usado: false,
      text: `${label}: ${unusedWord}`,
    };
  }

  const usado = Boolean(canal.usado);
  const resultados = Number.isFinite(Number(canal.resultados))
    ? Math.max(0, Math.trunc(Number(canal.resultados)))
    : 0;
  const motivo = typeof canal.motivo === 'string' ? canal.motivo.trim() : '';

  if (usado) {
    const noun = resultados === 1 ? 'resultado' : 'resultados';
    let text = `${label}: ${resultados} ${noun}`;
    if (Number.isFinite(Number(canal.duracion_ms)) && Number(canal.duracion_ms) > 0) {
      text += ` (${formatDurationMs(canal.duracion_ms)})`;
    }
    if (motivo) {
      text += ` · ${motivo}`;
    }
    return { key, label, usado: true, text };
  }

  const unusedWord = key === 'semantico' ? 'no usada' : 'no usado';
  const reasonSuffix = motivo ? ` · ${motivo}` : '';
  return {
    key,
    label,
    usado: false,
    text: `${label}: ${unusedWord}${reasonSuffix}`,
  };
}

/**
 * Devuelve la lista ordenada de diagnósticos de canales para mostrar en la barra.
 * Los tres canales base (exacto, lexico, semantico) siempre se incluyen;
 * `reranker` se incluye únicamente si `canales.reranker` está presente en la respuesta.
 *
 * @param {Record<string, any> | null | undefined} canales
 * @returns {Array<{ key: string, label: string, usado: boolean, text: string }>}
 */
export function getDiagnosticChannelsList(canales) {
  const safeCanales = canales && typeof canales === 'object' ? canales : {};
  const list = [];
  for (const key of BASE_CHANNELS) {
    list.push(formatChannelDiagnostic(key, safeCanales[key]));
  }
  if (
    Object.prototype.hasOwnProperty.call(safeCanales, 'reranker') &&
    safeCanales.reranker !== undefined &&
    safeCanales.reranker !== null
  ) {
    list.push(formatChannelDiagnostic('reranker', safeCanales.reranker));
  }
  return list;
}

/**
 * Interpreta la respuesta de GET /health y devuelve el estado normalizado y textos para UI.
 *
 * @param {any} payload
 * @returns {{ state: 'ok' | 'degradado' | 'error', text: string, meta: string }}
 */
export function formatHealthStatus(payload) {
  if (!payload || typeof payload !== 'object') {
    return {
      state: 'error',
      text: 'Error al consultar el estado del motor',
      meta: '',
    };
  }

  const rawState = typeof payload.estado === 'string' ? payload.estado.toLowerCase().trim() : '';
  const casos = payload.base && Number.isFinite(Number(payload.base.casos))
    ? Number(payload.base.casos).toLocaleString('es-CR')
    : '';
  const meta = casos ? `(${casos} casos)` : '';

  if (rawState === 'ok') {
    return {
      state: 'ok',
      text: 'Búsqueda completa',
      meta,
    };
  }

  if (rawState === 'degradado') {
    return {
      state: 'degradado',
      text: 'Sin búsqueda semántica (Ollama no disponible)',
      meta,
    };
  }

  return {
    state: 'error',
    text: 'Motor no disponible (error de salud)',
    meta,
  };
}

