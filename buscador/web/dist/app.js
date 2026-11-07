/**
 * Controlador principal de la interfaz web de Castor · Buscador de errores.
 * Ejecuta en el navegador sin dependencias externas.
 */

import {
  formatHealthStatus,
  validateImageFile,
  formatVisionHealth,
  formatVisionResponse,
  formatFeedbackHealth,
  hasStoredSolutionVote,
  esConsultaVaga,
  extraerFamiliasHerramientas,
  debeMostrarSelectorHerramientas,
  motivoDelAviso,
  CANONICAL_FAMILIES,
} from './format.js';
import {
  buildCaseCard,
  renderDiagnosticsBar,
  buildVagueNotice,
  buildToolFilterBar,
} from './dom.js';
import { createCropEditor } from './crop.js';

const HEALTH_POLL_INTERVAL_MS = 30000;

/**
 * Formatea un tamaño en bytes para mostrar junto al nombre de la captura.
 *
 * @param {unknown} bytes
 * @returns {string}
 */
function formatFileSize(bytes) {
  const num = Number(bytes);
  if (!Number.isFinite(num) || num <= 0) {
    return '0 KB';
  }
  if (num < 1024) {
    return `${Math.round(num)} B`;
  }
  if (num < 1024 * 1024) {
    return `${(num / 1024).toFixed(1)} KB`;
  }
  return `${(num / (1024 * 1024)).toFixed(2)} MB`;
}

/**
 * Lee un archivo como Data URL (`data:image/...;base64,...`) usando `FileReader.readAsDataURL`.
 * Cumple con la directiva CSP `img-src 'self' data:`.
 *
 * @param {Blob} file
 * @returns {Promise<string>}
 */
function defaultReadFileAsDataUrl(file) {
  return new Promise((resolve, reject) => {
    if (typeof FileReader === 'undefined') {
      resolve('data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNk+M9QDwADhgGAWjR9awAAAABJRU5ErkJggg==');
      return;
    }
    const reader = new FileReader();
    reader.addEventListener('load', () => {
      resolve(String(reader.result || ''));
    });
    reader.addEventListener('error', () => {
      reject(new Error('No se pudo leer el archivo para la vista previa'));
    });
    reader.readAsDataURL(file);
  });
}

/**
 * Copia texto al portapapeles usando Clipboard API y actualiza el estado accesible.
 *
 * @param {string} text
 * @param {HTMLButtonElement} buttonEl
 * @param {HTMLElement | null} announcerEl
 */
async function copySolutionToClipboard(text, buttonEl, announcerEl) {
  const originalLabel = 'Copiar solución';
  try {
    if (navigator.clipboard && typeof navigator.clipboard.writeText === 'function') {
      await navigator.clipboard.writeText(text);
    } else {
      throw new Error('Clipboard API no disponible');
    }
    buttonEl.textContent = '¡Solución copiada!';
    buttonEl.setAttribute('data-copied', 'true');
    if (announcerEl) {
      announcerEl.textContent = 'Solución copiada al portapapeles.';
    }
  } catch {
    buttonEl.textContent = 'No se pudo copiar';
    if (announcerEl) {
      announcerEl.textContent = 'No se pudo copiar la solución automáticamente.';
    }
  }

  const setTimer = typeof window !== 'undefined' && window.setTimeout ? window.setTimeout.bind(window) : setTimeout;
  setTimer(() => {
    buttonEl.textContent = originalLabel;
    buttonEl.removeAttribute('data-copied');
  }, 2200);
}

/**
 * Inicializa la aplicación conectando eventos del DOM, lectura de capturas y polling de salud.
 * Permite inyectar `fetchImpl` y `readFileAsDataUrl` para pruebas o entorno mock de desarrollo.
 *
 * @param {{
 *   doc?: Document,
 *   fetchImpl?: typeof fetch,
 *   readFileAsDataUrl?: (file: any) => Promise<string>,
 *   pollIntervalMs?: number
 * }} [config]
 */
export function initApp(config = {}) {
  const doc = config.doc || document;
  const fetchFn = config.fetchImpl || (typeof window !== 'undefined' && window.fetch ? window.fetch.bind(window) : fetch);
  const readFileFn = config.readFileAsDataUrl || defaultReadFileAsDataUrl;
  const pollIntervalMs = config.pollIntervalMs ?? HEALTH_POLL_INTERVAL_MS;

  const setInt = typeof window !== 'undefined' && window.setInterval ? window.setInterval.bind(window) : setInterval;
  const clearInt = typeof window !== 'undefined' && window.clearInterval ? window.clearInterval.bind(window) : clearInterval;

  const healthBadge = doc.getElementById('health-badge');
  const healthText = doc.getElementById('health-text');
  const healthMeta = doc.getElementById('health-meta');

  const searchForm = doc.getElementById('search-form');
  const searchInput = /** @type {HTMLTextAreaElement | null} */ (doc.getElementById('search-input'));
  const kSelect = /** @type {HTMLSelectElement | null} */ (doc.getElementById('k-select'));
  const searchSubmit = /** @type {HTMLButtonElement | null} */ (doc.getElementById('search-submit'));
  const searchSpinner = doc.getElementById('search-spinner');
  const searchSubmitText = doc.getElementById('search-submit-text');

  // Elementos de búsqueda desde captura de pantalla
  const visionSection = doc.getElementById('vision-section');
  const visionDropzone = doc.getElementById('vision-dropzone');
  const visionFileInput = /** @type {HTMLInputElement | null} */ (doc.getElementById('vision-file-input'));
  const visionUploadBtn = /** @type {HTMLButtonElement | null} */ (doc.getElementById('vision-upload-btn'));
  const visionDisabledNote = doc.getElementById('vision-disabled-note');
  const visionPreviewBox = doc.getElementById('vision-preview-box');
  const visionPreviewImg = /** @type {HTMLImageElement | null} */ (doc.getElementById('vision-preview-img'));
  const visionPreviewName = doc.getElementById('vision-preview-name');
  const visionPreviewSize = doc.getElementById('vision-preview-size');
  const visionReadBtn = doc.getElementById('vision-read-btn');
  const visionCropBtn = doc.getElementById('vision-crop-btn');
  const visionRemoveBtn = /** @type {HTMLButtonElement | null} */ (doc.getElementById('vision-remove-btn'));
  const visionReadingBox = doc.getElementById('vision-reading-box');
  const visionReadingStatus = doc.getElementById('vision-reading-status');
  const visionElapsed = doc.getElementById('vision-elapsed');
  const visionCancelBtn = /** @type {HTMLButtonElement | null} */ (doc.getElementById('vision-cancel-btn'));
  const visionProgress = doc.getElementById('vision-progress');
  const visionFeedback = doc.getElementById('vision-feedback');
  const visionFeedbackText = doc.getElementById('vision-feedback-text');

  const announcerEl = doc.getElementById('sr-announcer');

  const diagSection = doc.getElementById('diagnostics-section');
  const diagTotalTime = doc.getElementById('diag-total-time');
  const diagChannels = doc.getElementById('diag-channels');

  const stateContainer = doc.getElementById('state-container');
  const stateTitle = doc.getElementById('state-title');
  const stateMessage = doc.getElementById('state-message');
  const resultsList = doc.getElementById('results-list');
  const vagueNoticeSlot = doc.getElementById('vague-notice-slot');
  const toolFilterSlot = doc.getElementById('tool-filter-slot');

  let isSearching = false;
  let visionVisible = false;
  let visionAvailable = false;
  let feedbackEnabled = false;
  let isReadingImage = false;
  let selectedImage = null;
  let imageRevision = 0;
  const cropEditor = createCropEditor(doc, uploadAndReadImage);
  let activeImageAbortController = /** @type {AbortController | null} */ (null);
  let elapsedTimer = null;
  let elapsedSeconds = 0;
  const customStorage = config.storage;

  let originalQueryText = '';
  let selectedToolFamily = null;
  let originalFamilies = [];
  let isVagueNoticeDismissed = false;

  function extraerTextoBase(texto, familia) {
    if (typeof texto !== 'string') {
      return '';
    }
    const trimmed = texto.trim();
    if (!trimmed) {
      return '';
    }
    if (familia && trimmed.toLowerCase().startsWith(`${familia.toLowerCase()}:`)) {
      return trimmed.slice(familia.length + 1).trim();
    }
    const match = trimmed.match(/^([A-Za-z0-9._-]+):\s*(.*)$/);
    if (match) {
      const candidate = match[1].toLowerCase();
      if (CANONICAL_FAMILIES[candidate] || candidate === (familia || '').toLowerCase()) {
        return match[2].trim();
      }
    }
    return trimmed;
  }

  function announce(message) {
    if (announcerEl) {
      announcerEl.textContent = message;
    }
  }

  function showState(stateType, title, message) {
    if (vagueNoticeSlot) {
      vagueNoticeSlot.textContent = '';
    }
    if (toolFilterSlot) {
      toolFilterSlot.textContent = '';
    }
    if (resultsList) {
      resultsList.hidden = true;
      resultsList.textContent = '';
    }
    if (stateContainer && stateTitle && stateMessage) {
      stateContainer.setAttribute('data-state', stateType);
      stateTitle.textContent = title;
      stateMessage.textContent = message;
      stateContainer.hidden = false;
    }
  }

  function setLoading(loading) {
    isSearching = loading;
    if (searchSubmit) {
      searchSubmit.disabled = loading;
    }
    if (searchSpinner) {
      searchSpinner.hidden = !loading;
    }
    if (searchSubmitText) {
      searchSubmitText.textContent = loading ? 'Buscando…' : 'Buscar';
    }
  }

  function stopElapsedTimer() {
    if (elapsedTimer !== null) {
      clearInt(elapsedTimer);
      elapsedTimer = null;
    }
  }

  function updateVisionControlsInteractivity() {
    const canInteract = visionVisible && visionAvailable && !isReadingImage;
    if (visionUploadBtn) {
      visionUploadBtn.disabled = !canInteract;
    }
    if (visionFileInput) {
      visionFileInput.disabled = !canInteract;
    }
    if (visionReadBtn) visionReadBtn.disabled = !canInteract || !selectedImage;
    if (visionCropBtn) visionCropBtn.disabled = !canInteract || !selectedImage || !cropEditor;
    if (visionDropzone) {
      visionDropzone.setAttribute('data-disabled', String(!visionAvailable || isReadingImage));
    }
  }

  function showVisionFeedback(kind, message) {
    if (!visionFeedback || !visionFeedbackText) {
      return;
    }
    if (!message) {
      visionFeedback.hidden = true;
      visionFeedbackText.textContent = '';
      return;
    }
    visionFeedback.setAttribute('data-kind', kind);
    visionFeedbackText.textContent = message;
    visionFeedback.hidden = false;
  }

  function applyVisionHealth(payload) {
    const visionState = formatVisionHealth(payload);
    visionVisible = visionState.visible;
    visionAvailable = visionState.available;

    if (!visionSection) {
      return;
    }

    if (!visionState.visible) {
      visionSection.hidden = true;
      return;
    }

    visionSection.hidden = false;
    if (visionDisabledNote) {
      if (!visionState.available) {
        visionDisabledNote.textContent = visionState.message;
        visionDisabledNote.hidden = false;
      } else {
        visionDisabledNote.textContent = '';
        visionDisabledNote.hidden = true;
      }
    }

    updateVisionControlsInteractivity();
  }

  function applyFeedbackHealth(payload) {
    const fbState = formatFeedbackHealth(payload);
    feedbackEnabled = fbState.enabled;

    if (!resultsList) {
      return;
    }

    const rows =
      typeof resultsList.querySelectorAll === 'function'
        ? resultsList.querySelectorAll('.solution-feedback-row')
        : typeof resultsList.findByClass === 'function'
          ? resultsList.findByClass('solution-feedback-row')
          : [];

    for (const row of rows) {
      row.hidden = !feedbackEnabled;
      const solId = row.getAttribute ? row.getAttribute('data-solution-id') : '';
      const alreadyVoted = solId ? hasStoredSolutionVote(solId, customStorage) : false;

      const btnsGroups =
        typeof row.querySelectorAll === 'function'
          ? row.querySelectorAll('.feedback-buttons')
          : typeof row.findByClass === 'function'
            ? row.findByClass('feedback-buttons')
            : [];
      const btns =
        typeof row.querySelectorAll === 'function'
          ? row.querySelectorAll('.feedback-btn')
          : typeof row.findByClass === 'function'
            ? row.findByClass('feedback-btn')
            : [];

      const shouldShowButtons = feedbackEnabled && !alreadyVoted;
      for (const g of btnsGroups) {
        g.hidden = !shouldShowButtons;
      }
      for (const b of btns) {
        b.hidden = !shouldShowButtons;
      }
    }
  }

  async function submitSolutionFeedback(votePayload) {
    const response = await fetchFn('/feedback', {
      method: 'POST',
      headers: {
        'Content-Type': 'application/json',
        Accept: 'application/json',
      },
      body: JSON.stringify({
        solucion_id: votePayload.solucion_id,
        fingerprint: votePayload.fingerprint,
        funciono: Boolean(votePayload.funciono),
      }),
    });

    let body = null;
    try {
      body = await response.json();
    } catch {
      body = null;
    }

    return {
      status: response.status,
      body,
    };
  }

  function cancelImageReading() {
    if (activeImageAbortController) {
      activeImageAbortController.abort();
    }
  }

  function clearImageSelection() {
    imageRevision += 1;
    selectedImage = null;
    cancelImageReading();
    activeImageAbortController = null;
    stopElapsedTimer();
    isReadingImage = false;

    if (visionReadingBox) {
      visionReadingBox.hidden = true;
    }
    if (visionPreviewBox) {
      visionPreviewBox.hidden = true;
    }
    if (visionPreviewImg) {
      visionPreviewImg.removeAttribute('src');
    }
    if (visionPreviewName) {
      visionPreviewName.textContent = '';
    }
    if (visionPreviewSize) {
      visionPreviewSize.textContent = '';
    }
    if (visionFileInput) {
      visionFileInput.value = '';
    }
    showVisionFeedback('extracted', '');
    updateVisionControlsInteractivity();
    announce('Captura quitada.');
  }

  async function uploadAndReadImage(file) {
    if (!visionVisible || !visionAvailable || isReadingImage || !file) return;
    stopElapsedTimer();

    const controller = new AbortController();
    activeImageAbortController = controller;
    isReadingImage = true;
    elapsedSeconds = 0;
    updateVisionControlsInteractivity();

    showVisionFeedback('extracted', '');

    if (visionReadingStatus) {
      visionReadingStatus.textContent = 'Leyendo la captura… esto puede tardar hasta 30 segundos';
    }
    if (visionElapsed) {
      visionElapsed.textContent = '0 s';
    }
    if (visionProgress) {
      visionProgress.removeAttribute('value');
    }
    if (visionReadingBox) {
      visionReadingBox.hidden = false;
    }

    announce('Leyendo la captura… esto puede tardar hasta 30 segundos.');

    elapsedTimer = setInt(() => {
      elapsedSeconds += 1;
      if (visionElapsed) {
        visionElapsed.textContent = `${elapsedSeconds} s`;
      }
    }, 1000);

    try {
      const formData = new FormData();
      formData.append('imagen', file);

      const response = await fetchFn('/imagen/texto', {
        method: 'POST',
        body: formData,
        signal: controller.signal,
      });

      let payload = null;
      try {
        payload = await response.json();
      } catch {
        payload = null;
      }

      if (controller.signal.aborted) {
        return;
      }

      const formatted = formatVisionResponse(response.status, payload);

      if (formatted.kind === 'extracted') {
        if (searchInput) {
          searchInput.value = formatted.texto;
          if (typeof searchInput.focus === 'function') {
            searchInput.focus();
          }
        }
        showVisionFeedback('extracted', formatted.notice);
        announce(`Lectura de captura finalizada. ${formatted.notice}`);
      } else if (formatted.kind === 'no-error') {
        showVisionFeedback('no-error', formatted.notice);
        announce(formatted.notice);
      } else {
        showVisionFeedback('error', formatted.notice);
        announce(`Error al leer la captura: ${formatted.notice}`);
      }
    } catch (err) {
      if (activeImageAbortController !== controller) return;
      if (controller.signal.aborted || (err && err.name === 'AbortError')) {
        showVisionFeedback('no-error', 'Lectura de la captura cancelada.');
        announce('Lectura de la captura cancelada.');
        return;
      }
      const fallbackError = formatVisionResponse(503, {
        error: 'Error de red al enviar la captura al servidor',
      });
      showVisionFeedback('error', fallbackError.notice);
      announce(`Error al leer la captura: ${fallbackError.notice}`);
    } finally {
      if (activeImageAbortController === controller) {
        activeImageAbortController = null;
        stopElapsedTimer();
        isReadingImage = false;
        if (visionReadingBox) visionReadingBox.hidden = true;
        updateVisionControlsInteractivity();
      }
    }
  }

  async function handleImageFile(file) {
    if (!visionVisible || isReadingImage || cropEditor?.open) {
      return;
    }
    if (!visionAvailable) {
      const msg =
        'La lectura de capturas no está disponible ahora; podés copiar el texto del error a mano.';
      showVisionFeedback('error', msg);
      announce(msg);
      return;
    }

    const revision = ++imageRevision;
    selectedImage = null;
    updateVisionControlsInteractivity();
    showVisionFeedback('extracted', '');
    if (visionPreviewBox) visionPreviewBox.hidden = true;
    if (visionPreviewImg) visionPreviewImg.removeAttribute('src');
    const validation = validateImageFile(file);
    if (!validation.valid) {
      showVisionFeedback('error', validation.error);
      announce(validation.error);
      return;
    }

    try {
      const dataUrl = await readFileFn(file);
      if (revision !== imageRevision) return;
      if (typeof dataUrl !== 'string' || !dataUrl.startsWith('data:')) throw new Error('Vista previa inválida');
      selectedImage = { file, dataUrl };
      if (visionPreviewImg) {
        visionPreviewImg.setAttribute('src', dataUrl);
      }
      if (visionPreviewName) {
        visionPreviewName.textContent = file.name || 'captura.png';
      }
      if (visionPreviewSize) {
        visionPreviewSize.textContent = formatFileSize(file.size);
      }
      if (visionPreviewBox) {
        visionPreviewBox.hidden = false;
      }
    } catch {
      if (revision !== imageRevision) return;
      showVisionFeedback('error', 'No se pudo generar la vista previa de la imagen.');
      announce('No se pudo generar la vista previa de la imagen.');
      return;
    }
    updateVisionControlsInteractivity();
    announce('Captura lista. Podés leerla completa o recortarla.');
  }

  async function refreshHealth() {
    if (!healthBadge || !healthText) {
      return;
    }
    try {
      const response = await fetchFn('/health', {
        method: 'GET',
        headers: { Accept: 'application/json' },
      });
      let payload = null;
      try {
        payload = await response.json();
      } catch {
        payload = null;
      }

      if (!response.ok && !payload) {
        throw new Error(`HTTP ${response.status}`);
      }

      const formatted = formatHealthStatus(payload);
      healthBadge.setAttribute('data-state', formatted.state);
      healthText.textContent = formatted.text;

      if (healthMeta) {
        if (formatted.meta) {
          healthMeta.textContent = formatted.meta;
          healthMeta.hidden = false;
        } else {
          healthMeta.textContent = '';
          healthMeta.hidden = true;
        }
      }

      applyVisionHealth(payload);
      applyFeedbackHealth(payload);
    } catch {
      healthBadge.setAttribute('data-state', 'error');
      healthText.textContent = 'Sin conexión con el servidor (/health)';
      if (healthMeta) {
        healthMeta.textContent = '';
        healthMeta.hidden = true;
      }
    }
  }

  async function executeSearch(forcedQuery, triggerOpts = {}) {
    if (isSearching || !searchInput || !kSelect) {
      return;
    }

    let texto = '';
    if (typeof forcedQuery === 'string') {
      texto = forcedQuery.trim();
      searchInput.value = texto;
      if (triggerOpts.family) {
        selectedToolFamily = triggerOpts.family;
        if (!originalQueryText) {
          originalQueryText = extraerTextoBase(texto, triggerOpts.family);
        }
      } else if (triggerOpts.clearFilter) {
        selectedToolFamily = null;
        originalQueryText = texto;
      }
    } else {
      texto = searchInput.value.trim();
      if (selectedToolFamily && texto.startsWith(`${selectedToolFamily}: `)) {
        // El usuario mantuvo el prefijo de familia
      } else {
        selectedToolFamily = null;
        originalQueryText = texto;
        originalFamilies = [];
        isVagueNoticeDismissed = false;
      }
    }

    if (!texto) {
      if (diagSection) {
        diagSection.hidden = true;
      }
      showState(
        'empty',
        'Ingresá un mensaje o registro de error',
        'El campo de búsqueda está vacío. Pegá el mensaje de error exacto o seleccioná un ejemplo rápido.'
      );
      announce('Por favor ingresá un mensaje de error para buscar.');
      if (typeof searchInput.focus === 'function') {
        searchInput.focus();
      }
      return;
    }

    const baseForAnalysis = selectedToolFamily ? texto : (originalQueryText || texto);
    const vagueAnalysis = esConsultaVaga(baseForAnalysis);

    const userK = Math.max(1, Math.min(20, Number(kSelect.value) || 5));
    setLoading(true);
    announce('Buscando errores similares…');

    try {
      // Se pide K=20 internamente a /search para tener variedad y armar los filtros
      const response = await fetchFn('/search', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Accept: 'application/json',
        },
        body: JSON.stringify({ texto, k: 20 }),
      });

      let data = null;
      try {
        data = await response.json();
      } catch {
        data = null;
      }

      if (!response.ok) {
        if (diagSection) {
          diagSection.hidden = true;
        }
        if (vagueNoticeSlot) {
          vagueNoticeSlot.textContent = '';
        }
        if (toolFilterSlot) {
          toolFilterSlot.textContent = '';
        }
        const apiErrorMsg = data && typeof data.error === 'string' && data.error.trim()
          ? data.error.trim()
          : `Error del servidor (código HTTP ${response.status}).`;
        showState('error', 'Error en la consulta', apiErrorMsg);
        announce(`Error en la búsqueda: ${apiErrorMsg}`);
        return;
      }

      renderDiagnosticsBar(
        doc,
        {
          sectionEl: diagSection,
          totalTimeEl: diagTotalTime,
          channelsListEl: diagChannels,
        },
        data
      );

      const allCasos = data && Array.isArray(data.casos) ? data.casos : [];
      if (allCasos.length === 0) {
        if (vagueNoticeSlot) {
          vagueNoticeSlot.textContent = '';
        }
        if (toolFilterSlot) {
          toolFilterSlot.textContent = '';
        }
        showState(
          'no-results',
          'Sin resultados para esta consulta',
          'Sugerencia: pegá el mensaje de error exacto, el código de falla (por ejemplo ERESOLVE o SQLSTATE) o la primera línea del stack trace sin rutas locales.'
        );
        announce('No se encontraron casos para la búsqueda realizada.');
        return;
      }

      if (stateContainer) {
        stateContainer.hidden = true;
      }

      // 1. Manejo del aviso de consulta vaga o resultados dispersos
      const primeros5 = allCasos.slice(0, 5);
      const avisoMotivo = motivoDelAviso({
        vaga: vagueAnalysis.vaga,
        casosPrimeros5: primeros5,
        filtroActivo: Boolean(selectedToolFamily),
      });

      if (vagueNoticeSlot) {
        vagueNoticeSlot.textContent = '';
        if (avisoMotivo && !isVagueNoticeDismissed) {
          let message = 'Tu búsqueda es muy general. Para mejores resultados, contanos qué herramienta usabas y pegá el mensaje de error exacto si lo tenés.';
          let motivos = [];

          if (avisoMotivo === 'dispersa') {
            message = 'Encontramos errores de varias herramientas distintas. Si nos decís cuál usabas o pegás el mensaje de error exacto, los resultados mejoran.';
            motivos = ['Los resultados mezclan varias herramientas'];
          } else if (avisoMotivo === 'ambas') {
            motivos = [...vagueAnalysis.motivos, 'Los resultados mezclan varias herramientas'];
          } else {
            motivos = vagueAnalysis.motivos;
          }

          const noticeCard = buildVagueNotice(doc, {
            message,
            motivos,
            onDismiss: () => {
              isVagueNoticeDismissed = true;
            },
          });
          vagueNoticeSlot.appendChild(noticeCard);
        }
      }

      // 2. Manejo de botones «¿Tu error es de…?»
      const shouldShowTools =
        debeMostrarSelectorHerramientas({
          esVaga: vagueAnalysis.vaga,
          casosPrimeros5: primeros5,
        }) || selectedToolFamily !== null;

      if (toolFilterSlot) {
        toolFilterSlot.textContent = '';
        if (shouldShowTools) {
          if (!selectedToolFamily) {
            originalFamilies = extraerFamiliasHerramientas(allCasos, 6);
          }

          const baseFamilies = originalFamilies.length > 0
            ? originalFamilies
            : extraerFamiliasHerramientas(allCasos, 6);
          const topFamilies = [...baseFamilies];
          if (
            selectedToolFamily &&
            !topFamilies.some((f) => f.toLowerCase() === selectedToolFamily.toLowerCase())
          ) {
            topFamilies.unshift(selectedToolFamily);
          }

          const filterBar = buildToolFilterBar(doc, {
            families: topFamilies,
            selectedFamily: selectedToolFamily,
            onSelectFamily: (family) => {
              const base = originalQueryText || extraerTextoBase(texto, selectedToolFamily);
              return executeSearch(`${family}: ${base}`, { family });
            },
            onClearFilter: () => {
              const base = originalQueryText || extraerTextoBase(texto, selectedToolFamily);
              return executeSearch(base, { clearFilter: true });
            },
            onOther: () => {
              if (searchInput) {
                if (typeof searchInput.focus === 'function') {
                  searchInput.focus();
                }
                if (typeof searchInput.setSelectionRange === 'function') {
                  searchInput.setSelectionRange(0, 0);
                }
              }
              announce('Escribí el nombre de la herramienta al principio');
            },
          });
          toolFilterSlot.appendChild(filterBar);
        }
      }

      // 3. Renderizar los primeros userK casos que eligió el usuario
      const visibleCasos = allCasos.slice(0, userK);
      if (resultsList) {
        resultsList.textContent = '';
        for (const caso of visibleCasos) {
          const cardEl = buildCaseCard(doc, caso, {
            onCopy: (summaryText, btnEl) => copySolutionToClipboard(summaryText, btnEl, announcerEl),
            onVote: submitSolutionFeedback,
            onAnnounce: announce,
            feedbackEnabled,
            storage: customStorage,
          });
          resultsList.appendChild(cardEl);
        }
        resultsList.hidden = false;
      }

      const plural = visibleCasos.length === 1 ? '1 caso mostrado' : `${visibleCasos.length} casos mostrados`;
      announce(`Búsqueda completada: ${plural}.`);
    } catch {
      if (diagSection) {
        diagSection.hidden = true;
      }
      if (vagueNoticeSlot) {
        vagueNoticeSlot.textContent = '';
      }
      if (toolFilterSlot) {
        toolFilterSlot.textContent = '';
      }
      showState(
        'error',
        'Error de red al conectar con el buscador',
        'No se pudo establecer comunicación con el servidor local. Verificá que el servicio de Castor esté en ejecución.'
      );
      announce('Error de red al intentar realizar la búsqueda.');
    } finally {
      setLoading(false);
    }
  }

  if (searchForm) {
    searchForm.addEventListener('submit', (event) => {
      event.preventDefault();
      executeSearch();
    });
  }

  if (searchInput) {
    searchInput.addEventListener('keydown', (event) => {
      if (event.isComposing) {
        return;
      }
      if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
        event.preventDefault();
        executeSearch();
      }
    });
  }

  if (visionUploadBtn && visionFileInput) {
    visionUploadBtn.addEventListener('click', () => {
      if (visionVisible && visionAvailable && !isReadingImage) {
        visionFileInput.click();
      }
    });
  }

  if (visionFileInput) {
    visionFileInput.addEventListener('change', () => {
      const file = visionFileInput.files && visionFileInput.files[0];
      if (file) {
        handleImageFile(file);
      }
    });
  }

  if (visionDropzone) {
    visionDropzone.addEventListener('dragover', (event) => {
      event.preventDefault();
      if (visionVisible && visionAvailable && !isReadingImage) {
        visionDropzone.setAttribute('data-dragover', 'true');
      }
    });
    visionDropzone.addEventListener('dragleave', () => {
      visionDropzone.setAttribute('data-dragover', 'false');
    });
    visionDropzone.addEventListener('drop', (event) => {
      event.preventDefault();
      visionDropzone.setAttribute('data-dragover', 'false');
      if (!visionVisible || !visionAvailable || isReadingImage) {
        return;
      }
      const files = event.dataTransfer && event.dataTransfer.files;
      if (files && files[0]) {
        handleImageFile(files[0]);
      }
    });
  }

  visionReadBtn?.addEventListener('click', () => uploadAndReadImage(selectedImage?.file));
  visionCropBtn?.addEventListener('click', () => {
    if (selectedImage && visionAvailable && !isReadingImage) cropEditor?.show(selectedImage.dataUrl);
  });

  if (visionCancelBtn) {
    visionCancelBtn.addEventListener('click', () => {
      cancelImageReading();
    });
  }

  if (visionRemoveBtn) {
    visionRemoveBtn.addEventListener('click', () => {
      clearImageSelection();
    });
  }

  if (typeof doc.addEventListener === 'function') {
    doc.addEventListener('paste', (event) => {
      if (!visionVisible) {
        return;
      }
      const items = event.clipboardData && event.clipboardData.items;
      if (!items) {
        return;
      }
      for (const item of items) {
        if (item && typeof item.type === 'string' && item.type.startsWith('image/')) {
          event.preventDefault();
          const file = typeof item.getAsFile === 'function' ? item.getAsFile() : null;
          if (file) {
            handleImageFile(file);
          }
          break;
        }
      }
    });
  }

  const exampleButtons = doc.querySelectorAll ? doc.querySelectorAll('[data-example]') : [];
  for (const btn of exampleButtons) {
    btn.addEventListener('click', () => {
      const exampleText = btn.getAttribute('data-example');
      if (searchInput && exampleText) {
        searchInput.value = exampleText;
        if (typeof searchInput.focus === 'function') {
          searchInput.focus();
        }
        executeSearch();
      }
    });
  }

  refreshHealth();
  let pollTimer = null;
  if (pollIntervalMs > 0) {
    pollTimer = setInt(refreshHealth, pollIntervalMs);
  }

  return {
    refreshHealth,
    executeSearch,
    handleImageFile,
    cancelImageReading,
    clearImageSelection,
    stopPolling: () => {
      if (pollTimer !== null) {
        clearInt(pollTimer);
      }
      stopElapsedTimer();
    },
  };
}

if (typeof window !== 'undefined' && typeof document !== 'undefined') {
  if (!window.__CASTOR_DISABLE_AUTO_INIT__) {
    initApp();
  }
}
