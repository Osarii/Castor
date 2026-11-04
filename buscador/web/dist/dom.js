/**
 * Construcción segura del DOM para los resultados y diagnósticos de Castor.
 *
 * REGLA DE SEGURIDAD ESTRICTA:
 * Todo texto proveniente de casos (mensajes, ejemplos, soluciones, fuentes)
 * se asigna exclusivamente mediante `textContent`. Prohibido usar sinks de HTML.
 */

import {
  validateHttpUrl,
  formatDurationMs,
  getActiveRankBadges,
  formatChannelDiagnostic,
} from './format.js';

const CHANNEL_ORDER = ['exacto', 'lexico', 'semantico'];

/**
 * Crea un elemento DOM asignando clase y texto seguro con `textContent`.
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
 * Construye el bloque DOM de una solución individual, incluyendo estadísticas,
 * marca de verificación en runtime y botón para copiar al portapapeles.
 *
 * @param {Document} doc
 * @param {any} solucion
 * @param {(summaryText: string, buttonEl: HTMLButtonElement) => void} [onCopy]
 * @returns {HTMLElement}
 */
export function buildSolutionItem(doc, solucion, onCopy) {
  const container = createEl(doc, 'div', 'solution-item');

  const summaryText = solucion && typeof solucion.summary === 'string'
    ? solucion.summary
    : '';
  const summaryEl = createEl(doc, 'p', 'solution-summary', summaryText || 'Sin descripción de solución.');
  container.appendChild(summaryEl);

  const footer = createEl(doc, 'div', 'solution-footer');
  const meta = createEl(doc, 'div', 'solution-meta');

  if (solucion && solucion.verified_by_runtime === true) {
    const verifiedBadge = createEl(
      doc,
      'span',
      'verified-runtime-badge',
      '✓ Verificada en runtime'
    );
    meta.appendChild(verifiedBadge);
  }

  const confirmations = solucion && Number.isFinite(Number(solucion.confirmations))
    ? Math.max(0, Math.trunc(Number(solucion.confirmations)))
    : 0;
  const failures = solucion && Number.isFinite(Number(solucion.failures))
    ? Math.max(0, Math.trunc(Number(solucion.failures)))
    : 0;

  const confirmPill = createEl(
    doc,
    'span',
    'stats-pill',
    `Confirmaciones: ${confirmations}`
  );
  const failurePill = createEl(
    doc,
    'span',
    'stats-pill',
    `Fallas: ${failures}`
  );

  meta.appendChild(confirmPill);
  meta.appendChild(failurePill);
  footer.appendChild(meta);

  const copyBtn = createEl(doc, 'button', 'copy-btn', 'Copiar solución');
  copyBtn.type = 'button';
  copyBtn.setAttribute('aria-label', 'Copiar solución al portapapeles');

  if (typeof onCopy === 'function' && summaryText) {
    copyBtn.addEventListener('click', () => {
      onCopy(summaryText, copyBtn);
    });
  } else if (!summaryText) {
    copyBtn.disabled = true;
  }

  footer.appendChild(copyBtn);
  container.appendChild(footer);

  return container;
}

/**
 * Construye un ítem de fuente verificando estrictamente que la URL sea http: o https:.
 * Si la URL no es válida o usa otro esquema (ej. javascript:), NO genera enlace <a>.
 *
 * @param {Document} doc
 * @param {any} fuente
 * @returns {HTMLLIElement}
 */
export function buildSourceItem(doc, fuente) {
  const li = createEl(doc, 'li', 'source-item');
  const header = createEl(doc, 'div', 'source-header');

  const safeHref = validateHttpUrl(fuente && fuente.url);
  const rawTitle = fuente && typeof fuente.title === 'string' && fuente.title.trim()
    ? fuente.title.trim()
    : (safeHref || 'Fuente de referencia');

  if (safeHref) {
    const link = createEl(doc, 'a', 'source-link', rawTitle);
    link.setAttribute('href', safeHref);
    link.setAttribute('target', '_blank');
    link.setAttribute('rel', 'noopener noreferrer');
    header.appendChild(link);
  } else {
    const spanTitle = createEl(doc, 'span', 'source-unlinked-title', rawTitle);
    header.appendChild(spanTitle);
  }

  if (fuente && fuente.verified === true) {
    const verifiedTag = createEl(doc, 'span', 'source-verified-tag', 'Fuente verificada');
    header.appendChild(verifiedTag);
  }

  li.appendChild(header);

  const excerpt = fuente && typeof fuente.excerpt === 'string' ? fuente.excerpt.trim() : '';
  if (excerpt) {
    const excerptEl = createEl(doc, 'p', 'source-excerpt', excerpt);
    li.appendChild(excerptEl);
  }

  return li;
}

/**
 * Construye una tarjeta completa `<article>` (dentro de un `<li>`) para un caso de error.
 *
 * @param {Document} doc
 * @param {any} caso
 * @param {{ onCopy?: (summaryText: string, buttonEl: HTMLButtonElement) => void }} [options]
 * @returns {HTMLLIElement}
 */
export function buildCaseCard(doc, caso, options = {}) {
  const listItem = createEl(doc, 'li', 'results-item');
  const article = createEl(doc, 'article', 'case-card');

  // 1. Encabezado de la tarjeta: herramienta, código de error, clase e insignias de canal
  const header = createEl(doc, 'header', 'case-header');
  const identifiers = createEl(doc, 'div', 'case-identifiers');

  const toolText = caso && typeof caso.tool === 'string' && caso.tool.trim()
    ? caso.tool.trim()
    : 'general';
  identifiers.appendChild(createEl(doc, 'span', 'tool-badge', toolText));

  const errorCode = caso && typeof caso.error_code === 'string' ? caso.error_code.trim() : '';
  if (errorCode) {
    identifiers.appendChild(createEl(doc, 'code', 'error-code-badge', errorCode));
  }

  const errorClass = caso && typeof caso.error_class === 'string' ? caso.error_class.trim() : '';
  if (errorClass && errorClass !== errorCode) {
    identifiers.appendChild(createEl(doc, 'span', 'error-class-badge', errorClass));
  }

  header.appendChild(identifiers);

  const activeBadges = getActiveRankBadges(caso && caso.rangos);
  if (activeBadges.length > 0) {
    const badgesGroup = createEl(doc, 'div', 'rank-badges');
    badgesGroup.setAttribute('aria-label', 'Canales donde apareció este resultado');
    for (const badge of activeBadges) {
      const badgeEl = createEl(doc, 'span', 'rank-badge', badge.text);
      badgeEl.setAttribute('data-channel', badge.key);
      badgesGroup.appendChild(badgeEl);
    }
    header.appendChild(badgesGroup);
  }

  article.appendChild(header);

  // 2. Mensaje principal del caso
  const mensajeText = caso && typeof caso.mensaje === 'string' && caso.mensaje.trim()
    ? caso.mensaje
    : 'Caso de error registrado';
  const heading = createEl(doc, 'h2', 'case-message', mensajeText);
  article.appendChild(heading);

  // 3. Ejemplo en bloque <pre><code> con scroll horizontal y enfoque por teclado
  const ejemploText = caso && typeof caso.ejemplo === 'string' ? caso.ejemplo.trim() : '';
  if (ejemploText) {
    const exampleWrapper = createEl(doc, 'div', 'case-example-wrapper');
    exampleWrapper.appendChild(createEl(doc, 'span', 'section-subtitle', 'Ejemplo de salida'));
    const pre = createEl(doc, 'pre', 'case-example');
    pre.setAttribute('tabindex', '0');
    const code = createEl(doc, 'code', '', ejemploText);
    pre.appendChild(code);
    exampleWrapper.appendChild(pre);
    article.appendChild(exampleWrapper);
  }

  // 4. Soluciones: primera visible, adicionales dentro de <details>
  const soluciones = Array.isArray(caso && caso.soluciones) ? caso.soluciones : [];
  if (soluciones.length > 0) {
    const solutionsSection = createEl(doc, 'section', 'solutions-section');
    solutionsSection.appendChild(createEl(doc, 'h3', 'section-subtitle', 'Soluciones verificadas'));

    const firstSolutionEl = buildSolutionItem(doc, soluciones[0], options.onCopy);
    solutionsSection.appendChild(firstSolutionEl);

    if (soluciones.length > 1) {
      const extraCount = soluciones.length - 1;
      const details = createEl(doc, 'details', 'extra-solutions-details');
      const summaryLabel = extraCount === 1
        ? 'Ver 1 solución adicional'
        : `Ver ${extraCount} soluciones adicionales`;
      const summary = createEl(doc, 'summary', 'extra-solutions-summary', summaryLabel);
      details.appendChild(summary);

      const extraList = createEl(doc, 'div', 'extra-solutions-list');
      for (let i = 1; i < soluciones.length; i += 1) {
        extraList.appendChild(buildSolutionItem(doc, soluciones[i], options.onCopy));
      }
      details.appendChild(extraList);
      solutionsSection.appendChild(details);
    }

    article.appendChild(solutionsSection);
  }

  // 5. Fuentes como enlaces seguros (solo http: o https:)
  const fuentes = Array.isArray(caso && caso.fuentes) ? caso.fuentes : [];
  if (fuentes.length > 0) {
    const sourcesSection = createEl(doc, 'section', 'sources-section');
    sourcesSection.appendChild(createEl(doc, 'h3', 'section-subtitle', 'Fuentes de referencia'));

    const sourcesList = createEl(doc, 'ul', 'sources-list');
    sourcesList.setAttribute('role', 'list');
    for (const fuente of fuentes) {
      sourcesList.appendChild(buildSourceItem(doc, fuente));
    }
    sourcesSection.appendChild(sourcesList);
    article.appendChild(sourcesSection);
  }

  listItem.appendChild(article);
  return listItem;
}

/**
 * Actualiza la barra de diagnóstico con el tiempo total y el detalle de cada canal.
 *
 * @param {Document} doc
 * @param {{ totalTimeEl: HTMLElement, channelsListEl: HTMLElement, sectionEl?: HTMLElement }} elements
 * @param {{ duracion_ms?: number, canales?: Record<string, any> } | null | undefined} resultado
 */
export function renderDiagnosticsBar(doc, elements, resultado) {
  if (!elements || !elements.totalTimeEl || !elements.channelsListEl) {
    return;
  }

  if (!resultado || typeof resultado !== 'object') {
    if (elements.sectionEl) {
      elements.sectionEl.hidden = true;
    }
    return;
  }

  elements.totalTimeEl.textContent = `Tiempo total: ${formatDurationMs(resultado.duracion_ms)}`;
  elements.channelsListEl.textContent = '';

  const canales = resultado.canales && typeof resultado.canales === 'object'
    ? resultado.canales
    : {};

  for (const key of CHANNEL_ORDER) {
    const diag = formatChannelDiagnostic(key, canales[key]);
    const li = createEl(doc, 'li', 'diag-pill', diag.text);
    li.setAttribute('data-channel', key);
    li.setAttribute('data-used', String(diag.usado));
    elements.channelsListEl.appendChild(li);
  }

  if (elements.sectionEl) {
    elements.sectionEl.hidden = false;
  }
}

