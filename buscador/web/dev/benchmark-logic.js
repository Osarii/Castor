/**
 * Lógica pura de validación, ordenamiento, escalado y clasificación para la
 * página de resultados del benchmark (`web/dev/benchmark.html`).
 * Sin dependencias externas, 100 % verificable con `node --test`.
 */

const VALID_SORT_COLUMNS = new Set([
  'hit1',
  'hit3',
  'hit5',
  'mrr10',
  'p50_ms',
  'p95_ms',
  'nombre',
]);

/**
 * Valida que el objeto cargado cumpla con la estructura mínima de `resultados.json`.
 *
 * @param {unknown} raw
 * @returns {{ valid: boolean, error: string, data: any | null }}
 */
export function validateBenchmarkPayload(raw) {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) {
    return {
      valid: false,
      error: 'El archivo no contiene un objeto JSON válido.',
      data: null,
    };
  }

  const obj = /** @type {Record<string, any>} */ (raw);

  if (typeof obj.generado_utc !== 'string' || !obj.generado_utc.trim()) {
    return {
      valid: false,
      error: 'Falta el campo obligatorio "generado_utc" (cadena ISO).',
      data: null,
    };
  }

  if (!obj.base || typeof obj.base !== 'object' || !Number.isFinite(Number(obj.base.casos))) {
    return {
      valid: false,
      error: 'Falta el bloque "base" con el número de "casos".',
      data: null,
    };
  }

  if (!Number.isFinite(Number(obj.consultas_total)) || Number(obj.consultas_total) < 0) {
    return {
      valid: false,
      error: 'El campo "consultas_total" debe ser un número válido.',
      data: null,
    };
  }

  if (!Number.isFinite(Number(obj.k)) || Number(obj.k) < 1) {
    return {
      valid: false,
      error: 'El campo "k" debe ser un entero positivo.',
      data: null,
    };
  }

  if (!Array.isArray(obj.configuraciones) || obj.configuraciones.length === 0) {
    return {
      valid: false,
      error: 'La lista "configuraciones" debe ser un arreglo con al menos una configuración.',
      data: null,
    };
  }

  for (let i = 0; i < obj.configuraciones.length; i += 1) {
    const cfg = obj.configuraciones[i];
    if (!cfg || typeof cfg !== 'object') {
      return {
        valid: false,
        error: `La configuración en la posición ${i} no es un objeto válido.`,
        data: null,
      };
    }
    if (typeof cfg.nombre !== 'string' || !cfg.nombre.trim()) {
      return {
        valid: false,
        error: `La configuración en la posición ${i} no tiene "nombre".`,
        data: null,
      };
    }
    if (cfg.estado !== 'ok' && cfg.estado !== 'omitida') {
      return {
        valid: false,
        error: `La configuración "${cfg.nombre}" tiene un "estado" inválido (${String(cfg.estado)}). Debe ser "ok" u "omitida".`,
        data: null,
      };
    }
    if (cfg.estado === 'ok') {
      const m = cfg.metricas;
      if (!m || typeof m !== 'object') {
        return {
          valid: false,
          error: `La configuración "${cfg.nombre}" tiene estado "ok" pero carece de "metricas".`,
          data: null,
        };
      }
      for (const field of ['hit1', 'hit3', 'hit5', 'mrr10', 'p50_ms', 'p95_ms']) {
        if (!Number.isFinite(Number(m[field]))) {
          return {
            valid: false,
            error: `La configuración "${cfg.nombre}" tiene una métrica inválida en "${field}".`,
            data: null,
          };
        }
      }
    }
  }

  return {
    valid: true,
    error: '',
    data: obj,
  };
}

/**
 * Ordena las configuraciones manteniendo SIEMPRE las de `estado: "omitida"` al final.
 * Entre las activas (`estado: "ok"`), ordena por la columna indicada y dirección.
 * En caso de empate en la columna principal, desempata por `hit3` descendente,
 * luego `mrr10` descendente y luego `p50_ms` ascendente.
 *
 * @param {Array<any>} configuraciones
 * @param {string} [sortBy='hit3']
 * @param {'asc' | 'desc'} [direction='desc']
 * @returns {Array<any>}
 */
export function sortConfigurations(configuraciones, sortBy = 'hit3', direction = 'desc') {
  if (!Array.isArray(configuraciones)) {
    return [];
  }
  const col = VALID_SORT_COLUMNS.has(sortBy) ? sortBy : 'hit3';
  const dirMultiplier = direction === 'asc' ? 1 : -1;

  const active = [];
  const omitted = [];

  for (const cfg of configuraciones) {
    if (!cfg || typeof cfg !== 'object') {
      continue;
    }
    if (cfg.estado === 'ok' && cfg.metricas && typeof cfg.metricas === 'object') {
      active.push(cfg);
    } else {
      omitted.push(cfg);
    }
  }

  active.sort((a, b) => {
    if (col === 'nombre') {
      const cmp = String(a.nombre).localeCompare(String(b.nombre), 'es');
      if (cmp !== 0) {
        return cmp * dirMultiplier;
      }
    } else {
      const valA = Number(a.metricas[col]) || 0;
      const valB = Number(b.metricas[col]) || 0;
      if (valA !== valB) {
        return (valA - valB) * dirMultiplier;
      }
    }

    // Desempates deterministas
    const hit3Diff = (Number(b.metricas.hit3) || 0) - (Number(a.metricas.hit3) || 0);
    if (hit3Diff !== 0) return hit3Diff;

    const mrrDiff = (Number(b.metricas.mrr10) || 0) - (Number(a.metricas.mrr10) || 0);
    if (mrrDiff !== 0) return mrrDiff;

    return (Number(a.metricas.p50_ms) || 0) - (Number(b.metricas.p50_ms) || 0);
  });

  return [...active, ...omitted];
}

/**
 * Identifica la mejor configuración activa según el criterio principal del benchmark
 * (mayor Hit@3, desempatando por MRR@10 y menor p50_ms).
 *
 * @param {Array<any>} configuraciones
 * @returns {any | null}
 */
export function findBestConfiguration(configuraciones) {
  const sortedByDefault = sortConfigurations(configuraciones, 'hit3', 'desc');
  const firstActive = sortedByDefault.find((c) => c.estado === 'ok' && c.metricas);
  return firstActive || null;
}

/**
 * Calcula la comparación "Antes y después" entre la configuración `base`
 * (o la primera configuración activa si no existe una llamada `base`) y la mejor.
 *
 * @param {Array<any>} configuraciones
 * @returns {{
 *   baseConfig: any,
 *   bestConfig: any,
 *   baseHit3Pct: number,
 *   bestHit3Pct: number,
 *   diffPoints: number,
 *   formattedDiff: string
 * } | null}
 */
export function computeBeforeAfterComparison(configuraciones) {
  const bestConfig = findBestConfiguration(configuraciones);
  if (!bestConfig) {
    return null;
  }

  const activeList = Array.isArray(configuraciones)
    ? configuraciones.filter((c) => c && c.estado === 'ok' && c.metricas)
    : [];

  const baseConfig =
    activeList.find((c) => String(c.nombre).toLowerCase() === 'base') ||
    activeList[0];

  const baseHit3Pct = clampPercentage((Number(baseConfig.metricas.hit3) || 0) * 100);
  const bestHit3Pct = clampPercentage((Number(bestConfig.metricas.hit3) || 0) * 100);
  const rawDiff = bestHit3Pct - baseHit3Pct;
  const diffPoints = Math.round(rawDiff * 10) / 10;

  const sign = diffPoints > 0 ? '+' : '';
  const formattedDiff = `${sign}${diffPoints.toFixed(1).replace(/\.0$/, '')} pp`;

  return {
    baseConfig,
    bestConfig,
    baseHit3Pct,
    bestHit3Pct,
    diffPoints,
    formattedDiff,
  };
}

/**
 * Convierte un ratio (0..1) o porcentaje y lo acota estrictamente al rango [0, 100]
 * para garantizar que ninguna barra SVG se desborde ni tenga dimensiones negativas.
 *
 * @param {unknown} rawValue
 * @returns {number}
 */
export function clampPercentage(rawValue) {
  const num = Number(rawValue);
  if (!Number.isFinite(num) || num <= 0) {
    return 0;
  }
  if (num >= 100) {
    return 100;
  }
  return Math.round(num * 10) / 10;
}

/**
 * Convierte un ratio [0..1] a porcentaje [0..100] acotado sin desbordar.
 *
 * @param {unknown} ratio
 * @returns {number}
 */
export function ratioToClampedPercent(ratio) {
  const num = Number(ratio);
  if (!Number.isFinite(num)) {
    return 0;
  }
  return clampPercentage(num * 100);
}

/**
 * Formatea un ratio [0..1] como texto de porcentaje (ej. "77.0 %").
 *
 * @param {unknown} ratio
 * @returns {string}
 */
export function formatRatioPercent(ratio) {
  const pct = ratioToClampedPercent(ratio);
  return `${pct.toFixed(1)} %`;
}

/**
 * Calcula una escala para gráficas horizontales de latencia en milisegundos.
 *
 * @param {unknown} msValue
 * @param {unknown} maxMs
 * @returns {number} Porcentaje del ancho máximo en [0, 100]
 */
export function scaleLatencyWidthPercent(msValue, maxMs) {
  const val = Number(msValue);
  const max = Number(maxMs);
  if (!Number.isFinite(val) || val <= 0 || !Number.isFinite(max) || max <= 0) {
    return 0;
  }
  return clampPercentage((val / max) * 100);
}

/**
 * Clasifica el rango obtenido para una consulta individual:
 * - ✅ si `rango === 1`
 * - 🟡 si `2 <= rango <= 5`
 * - ❌ si `rango === 0` o `rango > 5` (o inválido)
 *
 * @param {unknown} rango
 * @returns {{
 *   status: 'hit1' | 'top5' | 'miss',
 *   icon: '✅' | '🟡' | '❌',
 *   label: string,
 *   isFailure: boolean
 * }}
 */
export function classifyQueryRank(rango) {
  const r = Number(rango);
  if (!Number.isInteger(r) || r <= 0) {
    return {
      status: 'miss',
      icon: '❌',
      label: '❌ No apareció (0)',
      isFailure: true,
    };
  }
  if (r === 1) {
    return {
      status: 'hit1',
      icon: '✅',
      label: '✅ Posición #1',
      isFailure: false,
    };
  }
  if (r >= 2 && r <= 5) {
    return {
      status: 'top5',
      icon: '🟡',
      label: `🟡 Posición #${r}`,
      isFailure: false,
    };
  }
  return {
    status: 'miss',
    icon: '❌',
    label: `❌ Posición #${r} (> 5)`,
    isFailure: true,
  };
}

/**
 * Detecta si el payload cargado corresponde al archivo de ejemplo inventado
 * (`resultados-ejemplo.json`) para mostrar el aviso «DATOS DE EJEMPLO».
 *
 * @param {any} payload
 * @param {string} [sourceName='']
 * @returns {boolean}
 */
export function isExampleDataset(payload, sourceName = '') {
  if (typeof sourceName === 'string' && sourceName.includes('resultados-ejemplo')) {
    return true;
  }
  if (payload && typeof payload === 'object' && payload.es_ejemplo === true) {
    return true;
  }
  return false;
}

/**
 * Formatea el nombre de una configuración para una etiqueta de eje SVG.
 * Si supera `maxChars`, recorta con «…» conservando el nombre completo en `full`
 * para el elemento `<title>`.
 *
 * @param {unknown} rawName
 * @param {number} [maxChars=28]
 * @returns {{ display: string, full: string, truncated: boolean }}
 */
export function formatSvgConfigLabel(rawName, maxChars = 28) {
  const full = typeof rawName === 'string' ? rawName.trim() : String(rawName ?? '');
  const limit = Number.isFinite(Number(maxChars)) && Number(maxChars) >= 6 ? Math.trunc(Number(maxChars)) : 28;
  if (full.length > limit) {
    return {
      display: `${full.slice(0, limit - 1)}…`,
      full,
      truncated: true,
    };
  }
  return {
    display: full,
    full,
    truncated: false,
  };
}

/**
 * Calcula dinámicamente el margen izquierdo (`leftMargin`) del SVG en función de la
 * etiqueta de configuración más larga para evitar que nombres como
 * `stop_and_rerank+desc_es` o `bge_pesos_10_1_2+desc_es` se corten por la izquierda.
 *
 * @param {Array<any>} configuraciones
 * @param {number} [maxChars=28]
 * @returns {number}
 */
export function computeSvgLeftMargin(configuraciones, maxChars = 28) {
  if (!Array.isArray(configuraciones) || configuraciones.length === 0) {
    return 175;
  }
  let maxLen = 0;
  for (const cfg of configuraciones) {
    if (!cfg || typeof cfg !== 'object') {
      continue;
    }
    const { display } = formatSvgConfigLabel(cfg.nombre || '', maxChars);
    if (display.length > maxLen) {
      maxLen = display.length;
    }
  }
  return Math.max(175, Math.ceil(maxLen * 8.4) + 28);
}

