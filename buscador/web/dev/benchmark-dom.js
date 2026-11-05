/**
 * Construcción segura del DOM y gráficas SVG (`document.createElementNS`)
 * para la página de resultados del benchmark (`web/dev/benchmark.html`).
 *
 * REGLA DE SEGURIDAD:
 * Todo texto se asigna exclusivamente mediante `textContent`.
 */

import { getActiveRankBadges, formatDurationMs } from '../dist/format.js';
import {
  sortConfigurations,
  findBestConfiguration,
  computeBeforeAfterComparison,
  ratioToClampedPercent,
  formatRatioPercent,
  scaleLatencyWidthPercent,
  classifyQueryRank,
  formatSvgConfigLabel,
  computeSvgLeftMargin,
} from './benchmark-logic.js';

const SVG_NS = 'http://www.w3.org/2000/svg';

/**
 * Crea un elemento HTML con clase y `textContent`.
 *
 * @param {Document} doc
 * @param {string} tagName
 * @param {string} [className]
 * @param {string} [text]
 * @returns {HTMLElement}
 */
function createEl(doc, tagName, className, text) {
  const el = doc.createElement(tagName);
  if (className) {
    el.className = className;
  }
  if (text !== undefined && text !== null) {
    el.textContent = String(text);
  }
  return el;
}

/**
 * Crea un elemento SVG en el namespace oficial `http://www.w3.org/2000/svg`.
 *
 * @param {Document} doc
 * @param {string} tagName
 * @param {Record<string, string | number>} [attrs]
 * @param {string} [text]
 * @returns {Element}
 */
function createSvgEl(doc, tagName, attrs = {}, text) {
  const el = doc.createElementNS
    ? doc.createElementNS(SVG_NS, tagName)
    : doc.createElement(tagName);
  for (const [k, v] of Object.entries(attrs)) {
    el.setAttribute(k, String(v));
  }
  if (text !== undefined && text !== null) {
    el.textContent = String(text);
  }
  return el;
}

/**
 * 1. Construye las tarjetas de "Antes y después" (configuración `base` vs mejor configuración).
 *
 * @param {Document} doc
 * @param {HTMLElement} container
 * @param {Array<any>} configuraciones
 */
export function renderBeforeAfterSection(doc, container, configuraciones) {
  container.textContent = '';
  const comparison = computeBeforeAfterComparison(configuraciones);
  if (!comparison) {
    container.hidden = true;
    return;
  }
  container.hidden = false;

  const grid = createEl(doc, 'div', 'ba-grid');

  // Tarjeta Antes (Base)
  const cardBefore = createEl(doc, 'article', 'ba-card');
  cardBefore.setAttribute('data-kind', 'base');
  cardBefore.appendChild(createEl(doc, 'span', 'ba-kicker', 'Antes · Configuración base'));
  cardBefore.appendChild(createEl(doc, 'h3', 'ba-config-name', comparison.baseConfig.nombre));
  cardBefore.appendChild(
    createEl(doc, 'p', 'ba-config-desc', comparison.baseConfig.descripcion || 'Configuración de referencia')
  );
  const valBefore = createEl(doc, 'div', 'ba-metric-value', `${comparison.baseHit3Pct.toFixed(1)} %`);
  cardBefore.appendChild(valBefore);
  cardBefore.appendChild(createEl(doc, 'span', 'ba-metric-label', 'Hit@3 global'));
  grid.appendChild(cardBefore);

  // Tarjeta Después (Mejor)
  const cardAfter = createEl(doc, 'article', 'ba-card');
  cardAfter.setAttribute('data-kind', 'best');
  const topRow = createEl(doc, 'div', 'ba-top-row');
  topRow.appendChild(createEl(doc, 'span', 'ba-kicker', 'Después · Mejor configuración'));
  const deltaBadge = createEl(doc, 'span', 'ba-delta-badge', `${comparison.formattedDiff} en Hit@3`);
  deltaBadge.setAttribute('data-positive', String(comparison.diffPoints >= 0));
  topRow.appendChild(deltaBadge);
  cardAfter.appendChild(topRow);

  cardAfter.appendChild(createEl(doc, 'h3', 'ba-config-name', comparison.bestConfig.nombre));
  cardAfter.appendChild(
    createEl(doc, 'p', 'ba-config-desc', comparison.bestConfig.descripcion || 'Configuración óptima')
  );
  const valAfter = createEl(doc, 'div', 'ba-metric-value', `${comparison.bestHit3Pct.toFixed(1)} %`);
  cardAfter.appendChild(valAfter);
  cardAfter.appendChild(createEl(doc, 'span', 'ba-metric-label', 'Hit@3 global'));
  grid.appendChild(cardAfter);

  container.appendChild(grid);
}

/**
 * 2. Construye el cuerpo de la tabla de Ranking de configuraciones.
 * Resalta la mejor fila y coloca las omitidas al final en gris con su motivo.
 *
 * @param {Document} doc
 * @param {HTMLElement} tbody
 * @param {Array<any>} configuraciones
 * @param {string} sortBy
 * @param {'asc' | 'desc'} direction
 */
export function renderRankingTableBody(doc, tbody, configuraciones, sortBy = 'hit3', direction = 'desc') {
  tbody.textContent = '';
  const sorted = sortConfigurations(configuraciones, sortBy, direction);
  const best = findBestConfiguration(configuraciones);
  const bestName = best ? best.nombre : null;

  let activePosition = 0;

  for (const cfg of sorted) {
    const tr = createEl(doc, 'tr', 'ranking-row');
    const isOmitted = cfg.estado !== 'ok' || !cfg.metricas;
    const isBest = !isOmitted && bestName !== null && cfg.nombre === bestName;

    if (isOmitted) {
      tr.setAttribute('data-state', 'omitida');
    } else if (isBest) {
      tr.setAttribute('data-state', 'best');
    } else {
      tr.setAttribute('data-state', 'ok');
    }

    // Columna #
    const posTd = createEl(doc, 'td', 'col-pos');
    if (isOmitted) {
      posTd.textContent = '—';
    } else {
      activePosition += 1;
      posTd.textContent = String(activePosition);
    }
    tr.appendChild(posTd);

    // Columna Configuración (th scope="row")
    const nameTh = createEl(doc, 'th', 'col-config');
    nameTh.setAttribute('scope', 'row');
    const nameWrap = createEl(doc, 'div', 'config-cell-wrap');
    const titleLine = createEl(doc, 'div', 'config-title-line');
    titleLine.appendChild(createEl(doc, 'code', 'config-code-name', cfg.nombre));
    if (isBest) {
      titleLine.appendChild(createEl(doc, 'span', 'best-pill', '★ Mejor Hit@3'));
    } else if (isOmitted) {
      titleLine.appendChild(createEl(doc, 'span', 'omitted-pill', 'Omitida'));
    }
    nameWrap.appendChild(titleLine);
    if (cfg.descripcion) {
      nameWrap.appendChild(createEl(doc, 'span', 'config-desc-text', cfg.descripcion));
    }
    nameTh.appendChild(nameWrap);
    tr.appendChild(nameTh);

    if (isOmitted) {
      const reasonTd = createEl(doc, 'td', 'col-omitted-reason');
      reasonTd.setAttribute('colspan', '6');
      const reasonText = cfg.motivo
        ? `Omitida: ${cfg.motivo}`
        : 'Configuración omitida durante la corrida del benchmark.';
      reasonTd.textContent = reasonText;
      tr.appendChild(reasonTd);
    } else {
      const m = cfg.metricas;
      tr.appendChild(createEl(doc, 'td', 'col-num', formatRatioPercent(m.hit1)));
      tr.appendChild(createEl(doc, 'td', 'col-num col-hit3', formatRatioPercent(m.hit3)));
      tr.appendChild(createEl(doc, 'td', 'col-num', formatRatioPercent(m.hit5)));
      tr.appendChild(createEl(doc, 'td', 'col-num', Number(m.mrr10).toFixed(3)));
      tr.appendChild(createEl(doc, 'td', 'col-num', formatDurationMs(m.p50_ms)));
      tr.appendChild(createEl(doc, 'td', 'col-num', formatDurationMs(m.p95_ms)));
    }

    tbody.appendChild(tr);
  }
}

/**
 * Construye una etiqueta `<text class="svg-config-label">` con ancho seguro y `<title>` completo.
 *
 * @param {Document} doc
 * @param {string} rawName
 * @param {number} x
 * @param {number} y
 * @param {number} [maxChars=28]
 * @returns {Element}
 */
function buildSvgConfigLabelEl(doc, rawName, x, y, maxChars = 28) {
  const { display, full, truncated } = formatSvgConfigLabel(rawName, maxChars);
  const labelEl = createSvgEl(
    doc,
    'text',
    {
      x,
      y,
      'text-anchor': 'end',
      class: 'svg-config-label',
      'data-full-name': full,
      'data-truncated': String(truncated),
    },
    display
  );
  labelEl.appendChild(createSvgEl(doc, 'title', {}, full));
  return labelEl;
}

/**
 * 3. Gráfica SVG de barras agrupadas: Hit@1, Hit@3 y Hit@5 por configuración.
 * Eje de 0 a 100 %, etiquetas legibles, `<title>` en cada barra y paleta apta para daltonismo.
 *
 * @param {Document} doc
 * @param {Array<any>} configuraciones
 * @param {{ maxLabelChars?: number }} [options]
 * @returns {Element} Elemento `<svg>`
 */
export function buildGroupedHitsSvg(doc, configuraciones, options = {}) {
  const active = sortConfigurations(configuraciones, 'hit3', 'desc').filter(
    (c) => c.estado === 'ok' && c.metricas
  );

  const maxLabelChars = options.maxLabelChars ?? 28;
  const rowHeight = 56;
  const topMargin = 32;
  const bottomMargin = 28;
  const leftMargin = computeSvgLeftMargin(active, maxLabelChars);
  const rightMargin = 65;
  const plotWidth = 520;
  const totalWidth = leftMargin + plotWidth + rightMargin;
  const totalHeight = Math.max(120, topMargin + active.length * rowHeight + bottomMargin);

  const svg = createSvgEl(doc, 'svg', {
    viewBox: `0 0 ${totalWidth} ${totalHeight}`,
    class: 'benchmark-svg',
    role: 'img',
    'aria-label': 'Gráfica de barras agrupadas de Hit@1, Hit@3 y Hit@5 por configuración',
    'data-left-margin': leftMargin,
  });

  // Líneas de cuadrícula vertical (0 %, 25 %, 50 %, 75 %, 100 %)
  const ticks = [0, 25, 50, 75, 100];
  for (const t of ticks) {
    const x = leftMargin + (t / 100) * plotWidth;
    svg.appendChild(
      createSvgEl(doc, 'line', {
        x1: x,
        y1: topMargin - 8,
        x2: x,
        y2: totalHeight - bottomMargin,
        class: 'svg-grid-line',
      })
    );
    svg.appendChild(
      createSvgEl(
        doc,
        'text',
        {
          x,
          y: topMargin - 14,
          'text-anchor': 'middle',
          class: 'svg-axis-label',
        },
        `${t} %`
      )
    );
  }

  const series = [
    { key: 'hit1', label: 'Hit@1', barClass: 'svg-bar-hit1', offset: 6 },
    { key: 'hit3', label: 'Hit@3', barClass: 'svg-bar-hit3', offset: 20 },
    { key: 'hit5', label: 'Hit@5', barClass: 'svg-bar-hit5', offset: 34 },
  ];

  active.forEach((cfg, idx) => {
    const groupY = topMargin + idx * rowHeight;
    const group = createSvgEl(doc, 'g', { class: 'svg-config-group' });

    // Etiqueta de configuración a la izquierda con ancho dinámico y <title> completo
    group.appendChild(
      buildSvgConfigLabelEl(doc, cfg.nombre, leftMargin - 10, groupY + 26, maxLabelChars)
    );

    for (const s of series) {
      const pct = ratioToClampedPercent(cfg.metricas[s.key]);
      const barW = Math.max(2, (pct / 100) * plotWidth);
      const barY = groupY + s.offset;

      const rect = createSvgEl(doc, 'rect', {
        x: leftMargin,
        y: barY,
        width: barW,
        height: 11,
        rx: 2,
        class: `svg-bar ${s.barClass}`,
        'data-metric': s.key,
        'data-percent': pct,
      });

      const titleEl = createSvgEl(
        doc,
        'title',
        {},
        `${cfg.nombre} · ${s.label}: ${pct.toFixed(1)} %`
      );
      rect.appendChild(titleEl);
      group.appendChild(rect);

      if (s.key === 'hit3') {
        group.appendChild(
          createSvgEl(
            doc,
            'text',
            {
              x: leftMargin + barW + 6,
              y: barY + 9,
              class: 'svg-value-label',
            },
            `${pct.toFixed(1)} %`
          )
        );
      }
    }

    svg.appendChild(group);
  });

  return svg;
}

/**
 * 4. Gráfica SVG Español contra Inglés: barras de Hit@3 por idioma para cada configuración.
 *
 * @param {Document} doc
 * @param {Array<any>} configuraciones
 * @param {{ maxLabelChars?: number }} [options]
 * @returns {Element} Elemento `<svg>`
 */
export function buildLanguageComparisonSvg(doc, configuraciones, options = {}) {
  const active = sortConfigurations(configuraciones, 'hit3', 'desc').filter(
    (c) => c.estado === 'ok' && c.metricas && c.por_idioma
  );

  const maxLabelChars = options.maxLabelChars ?? 28;
  const rowHeight = 46;
  const topMargin = 32;
  const bottomMargin = 24;
  const leftMargin = computeSvgLeftMargin(active, maxLabelChars);
  const rightMargin = 65;
  const plotWidth = 520;
  const totalWidth = leftMargin + plotWidth + rightMargin;
  const totalHeight = Math.max(110, topMargin + active.length * rowHeight + bottomMargin);

  const svg = createSvgEl(doc, 'svg', {
    viewBox: `0 0 ${totalWidth} ${totalHeight}`,
    class: 'benchmark-svg',
    role: 'img',
    'aria-label': 'Comparación de Hit@3 en español contra inglés por configuración',
    'data-left-margin': leftMargin,
  });

  const ticks = [0, 25, 50, 75, 100];
  for (const t of ticks) {
    const x = leftMargin + (t / 100) * plotWidth;
    svg.appendChild(
      createSvgEl(doc, 'line', {
        x1: x,
        y1: topMargin - 8,
        x2: x,
        y2: totalHeight - bottomMargin,
        class: 'svg-grid-line',
      })
    );
    svg.appendChild(
      createSvgEl(
        doc,
        'text',
        {
          x,
          y: topMargin - 14,
          'text-anchor': 'middle',
          class: 'svg-axis-label',
        },
        `${t} %`
      )
    );
  }

  active.forEach((cfg, idx) => {
    const groupY = topMargin + idx * rowHeight;
    const group = createSvgEl(doc, 'g', { class: 'svg-lang-group' });

    group.appendChild(
      buildSvgConfigLabelEl(doc, cfg.nombre, leftMargin - 10, groupY + 22, maxLabelChars)
    );

    const esHit3 = ratioToClampedPercent(cfg.por_idioma.es && cfg.por_idioma.es.hit3);
    const enHit3 = ratioToClampedPercent(cfg.por_idioma.en && cfg.por_idioma.en.hit3);

    // Barra Español
    const esW = Math.max(2, (esHit3 / 100) * plotWidth);
    const esRect = createSvgEl(doc, 'rect', {
      x: leftMargin,
      y: groupY + 6,
      width: esW,
      height: 12,
      rx: 2,
      class: 'svg-bar svg-bar-lang-es',
      'data-lang': 'es',
      'data-percent': esHit3,
    });
    esRect.appendChild(
      createSvgEl(doc, 'title', {}, `${cfg.nombre} · Español (Hit@3): ${esHit3.toFixed(1)} %`)
    );
    group.appendChild(esRect);
    group.appendChild(
      createSvgEl(
        doc,
        'text',
        { x: leftMargin + esW + 6, y: groupY + 15, class: 'svg-value-label' },
        `ES ${esHit3.toFixed(0)} %`
      )
    );

    // Barra Inglés
    const enW = Math.max(2, (enHit3 / 100) * plotWidth);
    const enRect = createSvgEl(doc, 'rect', {
      x: leftMargin,
      y: groupY + 21,
      width: enW,
      height: 12,
      rx: 2,
      class: 'svg-bar svg-bar-lang-en',
      'data-lang': 'en',
      'data-percent': enHit3,
    });
    enRect.appendChild(
      createSvgEl(doc, 'title', {}, `${cfg.nombre} · Inglés (Hit@3): ${enHit3.toFixed(1)} %`)
    );
    group.appendChild(enRect);
    group.appendChild(
      createSvgEl(
        doc,
        'text',
        { x: leftMargin + enW + 6, y: groupY + 30, class: 'svg-value-label' },
        `EN ${enHit3.toFixed(0)} %`
      )
    );

    svg.appendChild(group);
  });

  return svg;
}

/**
 * 5. Gráfica SVG de barras horizontales de latencia (p50 y p95 en ms).
 *
 * @param {Document} doc
 * @param {Array<any>} configuraciones
 * @param {{ maxLabelChars?: number }} [options]
 * @returns {Element} Elemento `<svg>`
 */
export function buildLatencySvg(doc, configuraciones, options = {}) {
  const active = sortConfigurations(configuraciones, 'p50_ms', 'asc').filter(
    (c) => c.estado === 'ok' && c.metricas
  );

  let maxMs = 100;
  for (const cfg of active) {
    const p95 = Number(cfg.metricas.p95_ms) || 0;
    const p50 = Number(cfg.metricas.p50_ms) || 0;
    if (p95 > maxMs) maxMs = p95;
    if (p50 > maxMs) maxMs = p50;
  }
  const scaleMax = Math.ceil(maxMs / 50) * 50;

  const maxLabelChars = options.maxLabelChars ?? 28;
  const rowHeight = 46;
  const topMargin = 32;
  const bottomMargin = 24;
  const leftMargin = computeSvgLeftMargin(active, maxLabelChars);
  const rightMargin = 85;
  const plotWidth = 500;
  const totalWidth = leftMargin + plotWidth + rightMargin;
  const totalHeight = Math.max(110, topMargin + active.length * rowHeight + bottomMargin);

  const svg = createSvgEl(doc, 'svg', {
    viewBox: `0 0 ${totalWidth} ${totalHeight}`,
    class: 'benchmark-svg',
    role: 'img',
    'aria-label': 'Latencia p50 y p95 en milisegundos por configuración',
    'data-left-margin': leftMargin,
  });

  const steps = [0, 0.25, 0.5, 0.75, 1];
  for (const factor of steps) {
    const msTick = Math.round(scaleMax * factor);
    const x = leftMargin + factor * plotWidth;
    svg.appendChild(
      createSvgEl(doc, 'line', {
        x1: x,
        y1: topMargin - 8,
        x2: x,
        y2: totalHeight - bottomMargin,
        class: 'svg-grid-line',
      })
    );
    svg.appendChild(
      createSvgEl(
        doc,
        'text',
        {
          x,
          y: topMargin - 14,
          'text-anchor': 'middle',
          class: 'svg-axis-label',
        },
        `${msTick} ms`
      )
    );
  }

  active.forEach((cfg, idx) => {
    const groupY = topMargin + idx * rowHeight;
    const group = createSvgEl(doc, 'g', { class: 'svg-latency-group' });

    group.appendChild(
      buildSvgConfigLabelEl(doc, cfg.nombre, leftMargin - 10, groupY + 22, maxLabelChars)
    );

    const p50 = Number(cfg.metricas.p50_ms) || 0;
    const p95 = Number(cfg.metricas.p95_ms) || 0;

    const p50Pct = scaleLatencyWidthPercent(p50, scaleMax);
    const p95Pct = scaleLatencyWidthPercent(p95, scaleMax);

    const p50W = Math.max(2, (p50Pct / 100) * plotWidth);
    const p50Rect = createSvgEl(doc, 'rect', {
      x: leftMargin,
      y: groupY + 6,
      width: p50W,
      height: 11,
      rx: 2,
      class: 'svg-bar svg-bar-p50',
    });
    p50Rect.appendChild(
      createSvgEl(doc, 'title', {}, `${cfg.nombre} · p50: ${formatDurationMs(p50)}`)
    );
    group.appendChild(p50Rect);
    group.appendChild(
      createSvgEl(
        doc,
        'text',
        { x: leftMargin + p50W + 6, y: groupY + 15, class: 'svg-value-label' },
        `p50: ${formatDurationMs(p50)}`
      )
    );

    const p95W = Math.max(2, (p95Pct / 100) * plotWidth);
    const p95Rect = createSvgEl(doc, 'rect', {
      x: leftMargin,
      y: groupY + 21,
      width: p95W,
      height: 11,
      rx: 2,
      class: 'svg-bar svg-bar-p95',
    });
    p95Rect.appendChild(
      createSvgEl(doc, 'title', {}, `${cfg.nombre} · p95: ${formatDurationMs(p95)}`)
    );
    group.appendChild(p95Rect);
    group.appendChild(
      createSvgEl(
        doc,
        'text',
        { x: leftMargin + p95W + 6, y: groupY + 30, class: 'svg-value-label' },
        `p95: ${formatDurationMs(p95)}`
      )
    );

    svg.appendChild(group);
  });

  return svg;
}

/**
 * 6. Construye las filas del detalle por consulta para una configuración seleccionada.
 * Permite filtrar "solo fallos" y expandir cada consulta con `<details>` para ver el top-5
 * y las insignias de cada canal (`Exacto`, `Texto`, `Semántica`, `Reranker`).
 *
 * @param {Document} doc
 * @param {HTMLElement} tbody
 * @param {any} config
 * @param {boolean} onlyFailures
 * @returns {{ totalShown: number, totalQueries: number }}
 */
export function renderQueriesDetailTableBody(doc, tbody, config, onlyFailures = false) {
  tbody.textContent = '';
  const allQueries = config && Array.isArray(config.consultas) ? config.consultas : [];

  let shown = 0;
  for (const q of allQueries) {
    const classification = classifyQueryRank(q && q.rango);
    if (onlyFailures && !classification.isFailure) {
      continue;
    }
    shown += 1;

    const tr = createEl(doc, 'tr', 'query-row');
    tr.setAttribute('data-rank-status', classification.status);

    // # consulta
    tr.appendChild(createEl(doc, 'td', 'col-q-num', String(q.n ?? shown)));

    // Columna con <details> para ver la consulta, el fingerprint esperado y el top-5
    const mainTd = createEl(doc, 'td', 'col-q-main');
    const details = createEl(doc, 'details', 'query-details');
    const summary = createEl(doc, 'summary', 'query-summary');

    summary.appendChild(createEl(doc, 'span', 'query-text', q.consulta || '(consulta vacía)'));
    if (q.esperado) {
      const expSpan = createEl(doc, 'code', 'query-expected-fp', `Esperado: ${q.esperado}`);
      summary.appendChild(expSpan);
    }
    details.appendChild(summary);

    // Contenido desplegable con el top-5 y sus insignias
    const topBox = createEl(doc, 'div', 'query-top-box');
    const topItems = Array.isArray(q.top) ? q.top.slice(0, 5) : [];

    if (topItems.length === 0) {
      topBox.appendChild(createEl(doc, 'p', 'query-top-empty', 'Sin candidatos en el top-5.'));
    } else {
      const ol = createEl(doc, 'ol', 'query-top-list');
      ol.setAttribute('role', 'list');

      topItems.forEach((candidate, idx) => {
        const li = createEl(doc, 'li', 'query-top-item');
        const left = createEl(doc, 'div', 'query-top-left');
        left.appendChild(createEl(doc, 'span', 'query-top-pos', `#${idx + 1}`));
        if (candidate.tool) {
          left.appendChild(createEl(doc, 'span', 'tool-badge', candidate.tool));
        }
        if (candidate.error_code) {
          left.appendChild(createEl(doc, 'code', 'error-code-badge', candidate.error_code));
        }
        left.appendChild(createEl(doc, 'code', 'query-candidate-fp', candidate.fingerprint || ''));
        li.appendChild(left);

        const badges = getActiveRankBadges(candidate.rangos);
        if (badges.length > 0) {
          const right = createEl(doc, 'div', 'rank-badges');
          for (const b of badges) {
            const bEl = createEl(doc, 'span', 'rank-badge', b.text);
            bEl.setAttribute('data-channel', b.key);
            right.appendChild(bEl);
          }
          li.appendChild(right);
        }

        ol.appendChild(li);
      });

      topBox.appendChild(ol);
    }

    details.appendChild(topBox);
    mainTd.appendChild(details);
    tr.appendChild(mainTd);

    // Idioma
    const langTd = createEl(doc, 'td', 'col-q-lang');
    langTd.appendChild(createEl(doc, 'span', 'lang-pill', String(q.idioma || '—').toUpperCase()));
    tr.appendChild(langTd);

    // Tipo
    const typeTd = createEl(doc, 'td', 'col-q-type');
    typeTd.appendChild(createEl(doc, 'span', 'type-pill', q.tipo || '—'));
    tr.appendChild(typeTd);

    // Rango del esperado (✅ / 🟡 / ❌)
    const rankTd = createEl(doc, 'td', 'col-q-rank');
    const rankBadge = createEl(doc, 'span', 'rank-outcome-badge', classification.label);
    rankBadge.setAttribute('data-status', classification.status);
    rankTd.appendChild(rankBadge);
    tr.appendChild(rankTd);

    tbody.appendChild(tr);
  }

  return { totalShown: shown, totalQueries: allQueries.length };
}
