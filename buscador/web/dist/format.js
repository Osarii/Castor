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

export const MAX_IMAGE_BYTES = 5 * 1024 * 1024;
export const ALLOWED_IMAGE_TYPES = ['image/png', 'image/jpeg', 'image/webp'];
export const VOTE_STORAGE_PREFIX = 'castor.voto.';

/**
 * Evalúa el bloque `feedback` de GET /health.
 * Si el campo `feedback` no viene (API actual) o `disponible` no es `true`,
 * devuelve `enabled: false` para ocultar los botones «¿Te sirvió?».
 *
 * @param {any} payload
 * @returns {{ enabled: boolean }}
 */
export function formatFeedbackHealth(payload) {
  if (
    !payload ||
    typeof payload !== 'object' ||
    !Object.prototype.hasOwnProperty.call(payload, 'feedback') ||
    !payload.feedback ||
    typeof payload.feedback !== 'object'
  ) {
    return { enabled: false, available: false };
  }
  const enabled = payload.feedback.disponible === true;
  return {
    enabled,
    available: enabled,
  };
}

/**
 * Consulta en `localStorage` si ya existe un voto guardado para `solucionId`.
 * Envuelve el acceso en `try/catch` por si `localStorage` no está disponible o lanza excepción.
 *
 * @param {unknown} solucionId
 * @param {Storage | null | undefined} [storage]
 * @returns {boolean}
 */
export function hasStoredSolutionVote(solucionId, storage) {
  const id = typeof solucionId === 'string' ? solucionId.trim() : String(solucionId ?? '').trim();
  if (!id) {
    return false;
  }
  try {
    const store =
      storage !== undefined
        ? storage
        : typeof localStorage !== 'undefined'
          ? localStorage
          : null;
    if (!store || typeof store.getItem !== 'function') {
      return false;
    }
    const val = store.getItem(`${VOTE_STORAGE_PREFIX}${id}`);
    return val !== null && val !== '';
  } catch {
    return false;
  }
}

/**
 * Guarda en `localStorage` el voto de `solucionId` bajo la clave `castor.voto.<solucion_id>`.
 * Envuelve todo acceso en `try/catch` para no interrumpir la interfaz si falla.
 *
 * @param {unknown} solucionId
 * @param {boolean} funciono
 * @param {Storage | null | undefined} [storage]
 * @returns {boolean} `true` si se pudo guardar, `false` si `localStorage` falló
 */
export function saveStoredSolutionVote(solucionId, funciono, storage) {
  const id = typeof solucionId === 'string' ? solucionId.trim() : String(solucionId ?? '').trim();
  if (!id) {
    return false;
  }
  try {
    const store =
      storage !== undefined
        ? storage
        : typeof localStorage !== 'undefined'
          ? localStorage
          : null;
    if (!store || typeof store.setItem !== 'function') {
      return false;
    }
    store.setItem(`${VOTE_STORAGE_PREFIX}${id}`, funciono ? 'si' : 'no');
    return true;
  } catch {
    return false;
  }
}

/**
 * Traduce la respuesta de POST /feedback (200 OK o errores 400, 404, 409, 429, 503).
 *
 * @param {number} status
 * @param {any} payload
 * @returns {{
 *   outcome: 'ok' | 'already-voted' | 'retryable-error',
 *   message: string,
 *   confirmations: number | null,
 *   failures: number | null,
 *   hideButtons: boolean
 * }}
 */
export function formatFeedbackResponse(status, payload) {
  const code = Number(status) || 0;
  const safePayload = payload && typeof payload === 'object' ? payload : {};

  if (code >= 200 && code < 300) {
    const confirmations = Number.isFinite(Number(safePayload.confirmations))
      ? Math.max(0, Math.trunc(Number(safePayload.confirmations)))
      : null;
    const failures = Number.isFinite(Number(safePayload.failures))
      ? Math.max(0, Math.trunc(Number(safePayload.failures)))
      : null;

    return {
      outcome: 'ok',
      message: 'Gracias por tu respuesta',
      confirmations,
      failures,
      hideButtons: true,
    };
  }

  if (code === 409) {
    return {
      outcome: 'already-voted',
      message: 'Ya votaste por esta solución',
      confirmations: null,
      failures: null,
      hideButtons: true,
    };
  }

  const defaultErrors = {
    400: 'Solicitud de voto inválida (código 400).',
    404: 'La solución indicada no existe (código 404).',
    429: 'Demasiados votos seguidos; esperá unos segundos e intentá de nuevo.',
    503: 'El servidor no acepta votos ahora; intentá más tarde.',
  };

  const errorMsg =
    typeof safePayload.error === 'string' && safePayload.error.trim()
      ? safePayload.error.trim()
      : defaultErrors[code] || `No se pudo registrar el voto (HTTP ${code}).`;

  return {
    outcome: 'retryable-error',
    message: errorMsg,
    confirmations: null,
    failures: null,
    hideButtons: false,
  };
}

/**
 * Valida en el cliente un archivo de captura de pantalla antes de enviarlo.
 * Comprueba que sea PNG, JPEG o WebP y que no supere 5 MB.
 *
 * @param {{ type?: unknown, size?: unknown, name?: unknown } | null | undefined} file
 * @returns {{ valid: boolean, error: string }}
 */
export function validateImageFile(file) {
  if (!file || typeof file !== 'object') {
    return {
      valid: false,
      error: 'Seleccioná una imagen válida (PNG, JPEG o WebP).',
    };
  }

  const mimeType = typeof file.type === 'string' ? file.type.toLowerCase().trim() : '';
  if (!ALLOWED_IMAGE_TYPES.includes(mimeType)) {
    return {
      valid: false,
      error: 'Formato no soportado: usá una imagen PNG, JPEG o WebP.',
    };
  }

  const size = Number(file.size);
  if (!Number.isFinite(size) || size <= 0) {
    return {
      valid: false,
      error: 'El archivo de imagen está vacío.',
    };
  }

  if (size > MAX_IMAGE_BYTES) {
    return {
      valid: false,
      error: 'La imagen supera el tamaño máximo permitido de 5 MB.',
    };
  }

  return {
    valid: true,
    error: '',
  };
}

/**
 * Evalúa el bloque `vision` de GET /health.
 * - Si el campo `vision` no existe (API actual), devuelve `visible: false` para ocultar la función.
 * - Si `vision.disponible === false`, devuelve `visible: true, available: false` con explicación.
 * - Si `vision.disponible === true`, devuelve `visible: true, available: true`.
 *
 * @param {any} payload
 * @returns {{ visible: boolean, available: boolean, message: string, model: string }}
 */
export function formatVisionHealth(payload) {
  if (
    !payload ||
    typeof payload !== 'object' ||
    !Object.prototype.hasOwnProperty.call(payload, 'vision') ||
    payload.vision === null ||
    payload.vision === undefined ||
    typeof payload.vision !== 'object'
  ) {
    return {
      visible: false,
      available: false,
      message: '',
      model: '',
    };
  }

  const vision = payload.vision;
  const model = typeof vision.modelo === 'string' ? vision.modelo.trim() : '';
  const available = Boolean(vision.disponible);

  if (!available) {
    return {
      visible: true,
      available: false,
      message:
        'La lectura de capturas está deshabilitada porque el servicio de visión local no está disponible en este momento.',
      model,
    };
  }

  return {
    visible: true,
    available: true,
    message: '',
    model,
  };
}

/**
 * Traduce la respuesta de POST /imagen/texto (200 OK o errores 400, 413, 415, 503, 504)
 * en un estado estructurado para la interfaz.
 *
 * @param {number} status
 * @param {any} payload
 * @returns {{
 *   kind: 'extracted' | 'no-error' | 'error',
 *   texto: string,
 *   notice: string,
 *   status: number
 * }}
 */
export function formatVisionResponse(status, payload) {
  const code = Number(status) || 0;
  const safePayload = payload && typeof payload === 'object' ? payload : {};

  if (code >= 200 && code < 300) {
    if (safePayload.sin_error === true) {
      return {
        kind: 'no-error',
        texto: '',
        notice: 'No se encontró ningún error en la captura',
        status: code,
      };
    }

    const extracted = typeof safePayload.texto === 'string' ? safePayload.texto.trim() : '';
    if (!extracted) {
      return {
        kind: 'no-error',
        texto: '',
        notice: 'No se encontró ningún error en la captura',
        status: code,
      };
    }

    return {
      kind: 'extracted',
      texto: extracted,
      notice: 'Revisá el texto: el modelo puede confundir letras o números',
      status: code,
    };
  }

  const defaultMessages = {
    400: 'Solicitud de imagen inválida (código 400).',
    413: 'La imagen supera el límite de 5 MB (código 413).',
    415: 'Formato no soportado: usá PNG, JPEG o WebP (código 415).',
    503: 'Servicio de lectura de imágenes no disponible.',
    504: 'Tiempo de espera agotado al leer la captura (código 504).',
  };

  const rawError =
    typeof safePayload.error === 'string' && safePayload.error.trim()
      ? safePayload.error.trim()
      : defaultMessages[code] || `Error al procesar la captura (HTTP ${code}).`;

  if (code === 503) {
    const fallbackNote =
      'La lectura de capturas no está disponible ahora; podés copiar el texto del error a mano';
    const combined = rawError.includes(fallbackNote)
      ? rawError
      : `${rawError}. ${fallbackNote}.`;
    return {
      kind: 'error',
      texto: '',
      notice: combined,
      status: code,
    };
  }

  return {
    kind: 'error',
    texto: '',
    notice: rawError,
    status: code,
  };
}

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

export {
  CANONICAL_FAMILIES,
  STOPWORDS,
  contarPalabrasUtiles,
  detectarHerramienta,
  detectarCodigoOMensajeError,
  esConsultaVaga,
  normalizarFamiliaHerramienta,
  coincidirFamiliaCanonica,
  extraerFamiliasHerramientas,
  debeMostrarSelectorHerramientas,
  motivoDelAviso,
} from './herramientas.js';


