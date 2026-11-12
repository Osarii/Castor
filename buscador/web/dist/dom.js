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
  getDiagnosticChannelsList,
  hasStoredSolutionVote,
  saveStoredSolutionVote,
  formatFeedbackResponse,
} from './format.js';

const SVG_NS = 'http://www.w3.org/2000/svg';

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
 * Crea un ícono SVG local decorativo (`aria-hidden="true"`) para los botones de voto.
 *
 * @param {Document} doc
 * @param {'yes' | 'no'} kind
 * @returns {Element}
 */
function createFeedbackIconSvg(doc, kind) {
  const createSvgNode = (tag) =>
    doc.createElementNS ? doc.createElementNS(SVG_NS, tag) : doc.createElement(tag);

  const svg = createSvgNode('svg');
  svg.setAttribute('viewBox', '0 0 16 16');
  svg.setAttribute('width', '15');
  svg.setAttribute('height', '15');
  svg.setAttribute('aria-hidden', 'true');
  svg.setAttribute('focusable', 'false');
  svg.setAttribute('class', 'feedback-icon');

  const path = createSvgNode('path');
  path.setAttribute('fill', 'none');
  path.setAttribute('stroke', 'currentColor');
  path.setAttribute('stroke-width', '2');
  path.setAttribute('stroke-linecap', 'round');
  path.setAttribute('stroke-linejoin', 'round');
  path.setAttribute(
    'd',
    kind === 'yes' ? 'M2.5 8.5L6.2 12.2L13.5 4.5' : 'M4 4L12 12M12 4L4 12'
  );

  svg.appendChild(path);
  return svg;
}

/**
 * Construye el bloque DOM de una solución individual, incluyendo estadísticas,
 * marca de verificación en runtime, botón para copiar al portapapeles y
 * controles de retroalimentación («¿Te sirvió esta solución?»).
 *
 * @param {Document} doc
 * @param {any} solucion
 * @param {((summaryText: string, buttonEl: HTMLButtonElement) => void) | {
 *   onCopy?: (summaryText: string, buttonEl: HTMLButtonElement) => void,
 *   onVote?: (payload: { solucion_id: string, fingerprint: string, funciono: boolean }) => Promise<{ status: number, body: any }>,
 *   onAnnounce?: (msg: string) => void,
 *   feedbackEnabled?: boolean,
 *   caseFingerprint?: string,
 *   storage?: Storage | null
 * }} [onCopyOrOptions]
 * @param {{
 *   onVote?: (payload: { solucion_id: string, fingerprint: string, funciono: boolean }) => Promise<{ status: number, body: any }>,
 *   onAnnounce?: (msg: string) => void,
 *   feedbackEnabled?: boolean,
 *   caseFingerprint?: string,
 *   storage?: Storage | null
 * }} [extraOptions]
 * @returns {HTMLElement}
 */
export function buildSolutionItem(doc, solucion, onCopyOrOptions, extraOptions = {}) {
  const opts =
    typeof onCopyOrOptions === 'function'
      ? { ...extraOptions, onCopy: onCopyOrOptions }
      : { ...(onCopyOrOptions || {}), ...extraOptions };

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

  let confirmations = solucion && Number.isFinite(Number(solucion.confirmations))
    ? Math.max(0, Math.trunc(Number(solucion.confirmations)))
    : 0;
  let failures = solucion && Number.isFinite(Number(solucion.failures))
    ? Math.max(0, Math.trunc(Number(solucion.failures)))
    : 0;

  const confirmPill = createEl(
    doc,
    'span',
    'stats-pill stats-confirmations sol-confirmations',
    `Confirmaciones: ${confirmations}`
  );
  const failurePill = createEl(
    doc,
    'span',
    'stats-pill stats-failures sol-failures',
    `Fallas: ${failures}`
  );

  meta.setAttribute('data-stats-summary', `Confirmaciones: ${confirmations} · Fallas: ${failures}`);
  meta.appendChild(confirmPill);
  meta.appendChild(failurePill);
  footer.appendChild(meta);

  const copyBtn = createEl(doc, 'button', 'copy-btn', 'Copiar solución');
  copyBtn.type = 'button';
  copyBtn.setAttribute('aria-label', 'Copiar solución al portapapeles');

  if (typeof opts.onCopy === 'function' && summaryText) {
    copyBtn.addEventListener('click', () => {
      opts.onCopy(summaryText, copyBtn);
    });
  } else if (!summaryText) {
    copyBtn.disabled = true;
  }

  footer.appendChild(copyBtn);
  container.appendChild(footer);

  // Bloque «¿Te sirvió esta solución?» (visible únicamente si feedbackEnabled === true)
  const solucionId =
    solucion && typeof solucion.id === 'string' && solucion.id.trim()
      ? solucion.id.trim()
      : solucion && solucion.rid !== undefined
        ? String(solucion.rid)
        : '';
  const fingerprint =
    (solucion && typeof solucion.fingerprint === 'string' && solucion.fingerprint.trim()) ||
    (typeof opts.caseFingerprint === 'string' ? opts.caseFingerprint.trim() : '');

  const feedbackEnabled = opts.feedbackEnabled === true;
  if (!feedbackEnabled || !solucionId) {
    return container;
  }

  const alreadyVoted = hasStoredSolutionVote(solucionId, opts.storage);

  const feedbackRow = createEl(doc, 'div', 'solution-feedback-row');
  feedbackRow.setAttribute('data-solution-id', solucionId);

  const feedbackMain = createEl(doc, 'div', 'solution-feedback-main');
  const promptEl = createEl(doc, 'span', 'feedback-prompt', '¿Te sirvió esta solución?');
  feedbackMain.appendChild(promptEl);

  const buttonsGroup = createEl(doc, 'div', 'feedback-buttons solution-feedback-controls');

  const statusEl = createEl(doc, 'span', 'feedback-status solution-feedback-status');
  statusEl.setAttribute('role', 'status');
  statusEl.setAttribute('aria-live', 'polite');
  statusEl.hidden = true;

  const privacyNote = createEl(
    doc,
    'p',
    'feedback-privacy-note solution-feedback-privacy',
    'Tu voto es anónimo y solo ayuda a ordenar mejor las soluciones'
  );

  const errorEl = createEl(doc, 'p', 'feedback-error');
  errorEl.setAttribute('role', 'status');
  errorEl.setAttribute('aria-live', 'polite');
  errorEl.hidden = true;

  if (alreadyVoted) {
    buttonsGroup.hidden = true;
    promptEl.hidden = true;
    statusEl.textContent = 'Gracias por tu respuesta';
    statusEl.setAttribute('data-state', 'voted');
    statusEl.setAttribute('data-kind', 'ok');
    statusEl.hidden = false;
    feedbackMain.appendChild(buttonsGroup);
    feedbackMain.appendChild(statusEl);
    feedbackRow.appendChild(feedbackMain);
    feedbackRow.appendChild(privacyNote);
    feedbackRow.appendChild(errorEl);
    container.appendChild(feedbackRow);
    return container;
  }

  const yesBtn = createEl(doc, 'button', 'feedback-btn feedback-btn-yes');
  yesBtn.type = 'button';
  yesBtn.setAttribute('data-vote', 'yes');
  yesBtn.setAttribute('aria-label', 'Sí, funcionó — Marcar que la solución funcionó');
  yesBtn.appendChild(createFeedbackIconSvg(doc, 'yes'));
  yesBtn.appendChild(createEl(doc, 'span', 'feedback-btn-label', 'Sí, funcionó'));

  const noBtn = createEl(doc, 'button', 'feedback-btn feedback-btn-no');
  noBtn.type = 'button';
  noBtn.setAttribute('data-vote', 'no');
  noBtn.setAttribute('aria-label', 'No funcionó — Marcar que la solución no funcionó');
  noBtn.appendChild(createFeedbackIconSvg(doc, 'no'));
  noBtn.appendChild(createEl(doc, 'span', 'feedback-btn-label', 'No funcionó'));

  buttonsGroup.appendChild(yesBtn);
  buttonsGroup.appendChild(noBtn);
  feedbackMain.appendChild(buttonsGroup);
  feedbackMain.appendChild(statusEl);

  feedbackRow.appendChild(feedbackMain);
  feedbackRow.appendChild(privacyNote);
  feedbackRow.appendChild(errorEl);

  async function handleVoteClick(funciono) {
    if (!solucionId || typeof opts.onVote !== 'function') {
      return;
    }

    yesBtn.disabled = true;
    noBtn.disabled = true;
    errorEl.hidden = true;
    errorEl.textContent = '';

    try {
      const response = await opts.onVote({
        solucion_id: solucionId,
        fingerprint,
        funciono,
      });

      const formatted = formatFeedbackResponse(
        response && typeof response.status === 'number' ? response.status : 0,
        response ? response.body : null
      );

      if (formatted.outcome === 'ok') {
        saveStoredSolutionVote(solucionId, funciono, opts.storage);

        if (formatted.confirmations !== null) {
          confirmations = formatted.confirmations;
        } else if (funciono) {
          confirmations += 1;
        }
        if (formatted.failures !== null) {
          failures = formatted.failures;
        } else if (!funciono) {
          failures += 1;
        }

        confirmPill.textContent = `Confirmaciones: ${confirmations}`;
        failurePill.textContent = `Fallas: ${failures}`;
        const combinedSummary = `Confirmaciones: ${confirmations} · Fallas: ${failures}`;
        meta.setAttribute('data-stats-summary', combinedSummary);

        buttonsGroup.textContent = '';
        buttonsGroup.hidden = true;
        yesBtn.hidden = true;
        noBtn.hidden = true;
        promptEl.hidden = true;

        statusEl.textContent = formatted.message;
        statusEl.setAttribute('data-state', 'voted');
        statusEl.setAttribute('data-kind', 'ok');
        statusEl.setAttribute('data-counters', combinedSummary);
        statusEl.hidden = false;

        if (typeof opts.onAnnounce === 'function') {
          opts.onAnnounce(formatted.message);
        }
        return;
      }

      if (formatted.outcome === 'already-voted') {
        saveStoredSolutionVote(solucionId, funciono, opts.storage);
        buttonsGroup.textContent = '';
        buttonsGroup.hidden = true;
        yesBtn.hidden = true;
        noBtn.hidden = true;
        promptEl.hidden = true;

        statusEl.textContent = formatted.message;
        statusEl.setAttribute('data-state', 'conflict');
        statusEl.setAttribute('data-kind', 'already-voted');
        statusEl.hidden = false;

        if (typeof opts.onAnnounce === 'function') {
          opts.onAnnounce(formatted.message);
        }
        return;
      }

      // Error recuperable (400, 404, 429, 503): reactivar botones y mostrar el error
      yesBtn.disabled = false;
      noBtn.disabled = false;
      errorEl.textContent = formatted.message;
      errorEl.setAttribute('data-kind', 'error');
      errorEl.hidden = false;

      if (typeof opts.onAnnounce === 'function') {
        opts.onAnnounce(formatted.message);
      }
    } catch {
      const fallback = formatFeedbackResponse(503, {
        error: 'No se pudo enviar tu respuesta por un error de red.',
      });
      yesBtn.disabled = false;
      noBtn.disabled = false;
      errorEl.textContent = fallback.message;
      errorEl.setAttribute('data-kind', 'error');
      errorEl.hidden = false;

      if (typeof opts.onAnnounce === 'function') {
        opts.onAnnounce(fallback.message);
      }
    }
  }

  yesBtn.addEventListener('click', () => {
    return handleVoteClick(true);
  });

  noBtn.addEventListener('click', () => {
    return handleVoteClick(false);
  });

  container.appendChild(feedbackRow);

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
 * @param {{
 *   onCopy?: (summaryText: string, buttonEl: HTMLButtonElement) => void,
 *   onVote?: (payload: { solucion_id: string, fingerprint: string, funciono: boolean }) => Promise<{ status: number, body: any }>,
 *   onAnnounce?: (msg: string) => void,
 *   feedbackEnabled?: boolean,
 *   storage?: Storage | null
 * }} [options]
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
  const caseFingerprint = caso && typeof caso.fingerprint === 'string' ? caso.fingerprint : '';

  if (soluciones.length > 0) {
    const solutionsSection = createEl(doc, 'section', 'solutions-section');
    solutionsSection.appendChild(createEl(doc, 'h3', 'section-subtitle', 'Soluciones verificadas'));

    const sharedSolutionOpts = {
      onCopy: options.onCopy,
      onVote: options.onVote,
      onAnnounce: options.onAnnounce,
      feedbackEnabled: options.feedbackEnabled === true,
      caseFingerprint,
      storage: options.storage,
    };

    const firstSolutionEl = buildSolutionItem(doc, soluciones[0], sharedSolutionOpts);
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
        extraList.appendChild(buildSolutionItem(doc, soluciones[i], sharedSolutionOpts));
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

  const diagList = getDiagnosticChannelsList(resultado.canales);
  for (const diag of diagList) {
    const li = createEl(doc, 'li', 'diag-pill', diag.text);
    li.setAttribute('data-channel', diag.key);
    li.setAttribute('data-used', String(diag.usado));
    elements.channelsListEl.appendChild(li);
  }

  if (elements.sectionEl) {
    elements.sectionEl.hidden = false;
  }
}

/**
 * Aviso para cuando el reranker no encuentra una coincidencia confiable
 * (`sin_coincidencia` del contrato). Los casos se muestran igual, como sugerencias.
 * @param {Document} doc
 * @returns {HTMLElement}
 */
export function buildSinCoincidenciaNotice(doc) {
  const aside = createEl(doc, 'aside', 'vague-notice-card sin-coincidencia-notice');
  aside.setAttribute('role', 'status');
  aside.setAttribute('aria-live', 'polite');
  const wrap = createEl(doc, 'div', 'vague-notice-content');
  const header = createEl(doc, 'div', 'vague-notice-header');
  const icon = createEl(doc, 'span', 'vague-notice-icon', '🔍');
  icon.setAttribute('aria-hidden', 'true');
  header.appendChild(icon);
  header.appendChild(
    createEl(
      doc,
      'p',
      'vague-notice-message',
      'No encontramos un caso que coincida con tu error. Los resultados de abajo son los más parecidos, pero probablemente no sean tu caso.'
    )
  );
  wrap.appendChild(header);
  aside.appendChild(wrap);
  return aside;
}

/**
 * Construye el aviso amable cuando una consulta es muy general (vaga).
 * Incluye el mensaje explicativo, lista de motivos, enlace a la sección de ayuda
 * y botón descartable «Entendido».
 *
 * @param {Document} doc
 * @param {{
 *   motivos?: string[],
 *   onDismiss?: () => void,
 *   helpHref?: string
 * }} options
 * @returns {HTMLElement}
 */
export function buildVagueNotice(doc, options = {}) {
  const aside = createEl(doc, 'aside', 'vague-notice-card');
  aside.setAttribute('role', 'status');
  aside.setAttribute('aria-live', 'polite');

  const contentWrap = createEl(doc, 'div', 'vague-notice-content');

  const headerRow = createEl(doc, 'div', 'vague-notice-header');
  const iconSpan = createEl(doc, 'span', 'vague-notice-icon', '💡');
  iconSpan.setAttribute('aria-hidden', 'true');
  headerRow.appendChild(iconSpan);

  const titleEl = createEl(
    doc,
    'p',
    'vague-notice-message',
    options.message ||
      'Tu búsqueda es muy general. Para mejores resultados, contanos qué herramienta usabas y pegá el mensaje de error exacto si lo tenés.'
  );
  headerRow.appendChild(titleEl);
  contentWrap.appendChild(headerRow);

  const motivos = Array.isArray(options.motivos) && options.motivos.length > 0
    ? options.motivos
    : ['No mencionás la herramienta', 'No hay un mensaje ni un código de error'];

  const listEl = createEl(doc, 'ul', 'vague-notice-motivos');
  listEl.setAttribute('role', 'list');
  for (const motivo of motivos) {
    const li = createEl(doc, 'li', 'vague-notice-motivo-item', motivo);
    listEl.appendChild(li);
  }
  contentWrap.appendChild(listEl);

  const actionsRow = createEl(doc, 'div', 'vague-notice-actions');

  const helpLink = createEl(
    doc,
    'a',
    'vague-notice-help-link',
    'Cómo escribir una buena consulta'
  );
  helpLink.setAttribute('href', options.helpHref || './ayuda.html#consulta');
  actionsRow.appendChild(helpLink);

  const dismissBtn = createEl(
    doc,
    'button',
    'btn-secondary vague-notice-dismiss',
    'Entendido'
  );
  dismissBtn.type = 'button';
  dismissBtn.setAttribute('aria-label', 'Descartar aviso de búsqueda general');

  if (typeof options.onDismiss === 'function') {
    dismissBtn.addEventListener('click', () => {
      aside.hidden = true;
      options.onDismiss();
    });
  } else {
    dismissBtn.addEventListener('click', () => {
      aside.hidden = true;
    });
  }
  actionsRow.appendChild(dismissBtn);

  contentWrap.appendChild(actionsRow);
  aside.appendChild(contentWrap);

  return aside;
}

/**
 * Construye la barra de botones «¿Tu error es de…?» para filtrar por familia de herramienta.
 *
 * @param {Document} doc
 * @param {{
 *   families: string[],
 *   selectedFamily?: string | null,
 *   onSelectFamily?: (family: string) => void,
 *   onClearFilter?: () => void,
 *   onOther?: (hintEl: HTMLElement) => void
 * }} options
 * @returns {HTMLElement}
 */
export function buildToolFilterBar(doc, options = {}) {
  const container = createEl(doc, 'section', 'tool-filter-section');
  container.setAttribute('aria-label', 'Sugerencias de herramientas');

  const inner = createEl(doc, 'div', 'tool-filter-inner');

  const title = createEl(
    doc,
    'span',
    'tool-filter-title',
    '¿Tu error es de alguna de estas herramientas?'
  );
  inner.appendChild(title);

  const group = createEl(doc, 'div', 'tool-filter-buttons');
  group.setAttribute('role', 'group');
  group.setAttribute('aria-label', 'Elegí la herramienta de tu error');

  const families = Array.isArray(options.families) ? options.families.slice(0, 6) : [];
  const selectedFamily = options.selectedFamily || null;

  for (const family of families) {
    const isSelected = family.toLowerCase() === (selectedFamily || '').toLowerCase();
    const btn = createEl(
      doc,
      'button',
      `tool-filter-btn${isSelected ? ' is-active' : ''}`,
      family
    );
    btn.type = 'button';
    btn.setAttribute('data-family', family);
    btn.setAttribute('aria-pressed', isSelected ? 'true' : 'false');

    if (typeof options.onSelectFamily === 'function') {
      btn.addEventListener('click', (event) => options.onSelectFamily(family, event));
    }

    group.appendChild(btn);
  }

  // Botón «Otra»
  const otherBtn = createEl(doc, 'button', 'tool-filter-btn tool-filter-other', 'Otra');
  otherBtn.type = 'button';
  otherBtn.setAttribute('data-family', 'otra');

  const hintEl = createEl(
    doc,
    'p',
    'tool-filter-hint',
    'Escribí el nombre de la herramienta al principio'
  );
  hintEl.setAttribute('role', 'status');
  hintEl.setAttribute('aria-live', 'polite');
  hintEl.hidden = true;

  if (typeof options.onOther === 'function') {
    otherBtn.addEventListener('click', () => {
      hintEl.hidden = false;
      options.onOther(hintEl);
    });
  } else {
    otherBtn.addEventListener('click', () => {
      hintEl.hidden = false;
    });
  }
  group.appendChild(otherBtn);

  // Botón «Quitar filtro» (visible únicamente si hay una familia seleccionada)
  if (selectedFamily) {
    const clearBtn = createEl(
      doc,
      'button',
      'tool-filter-btn tool-filter-clear',
      'Quitar filtro'
    );
    clearBtn.type = 'button';
    clearBtn.setAttribute('aria-label', 'Quitar filtro de herramienta');
    if (typeof options.onClearFilter === 'function') {
      clearBtn.addEventListener('click', (event) => options.onClearFilter(event));
    }
    group.appendChild(clearBtn);
  }

  inner.appendChild(group);
  inner.appendChild(hintEl);
  container.appendChild(inner);

  return container;
}

