/**
 * Controlador principal de la interfaz web de Castor · Buscador de errores.
 * Ejecuta en el navegador sin dependencias externas.
 */

import { formatHealthStatus } from './format.js';
import { buildCaseCard, renderDiagnosticsBar } from './dom.js';

const HEALTH_POLL_INTERVAL_MS = 30000;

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
    buttonEl.textContent = '¡Solución copiada!';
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

  window.setTimeout(() => {
    buttonEl.textContent = originalLabel;
    buttonEl.removeAttribute('data-copied');
  }, 2200);
}

/**
 * Inicializa la aplicación conectando eventos del DOM y polling de salud.
 * Permite inyectar `fetchImpl` para pruebas o entorno mock de desarrollo.
 *
 * @param {{
 *   doc?: Document,
 *   fetchImpl?: typeof fetch,
 *   pollIntervalMs?: number
 * }} [config]
 */
export function initApp(config = {}) {
  const doc = config.doc || document;
  const fetchFn = config.fetchImpl || window.fetch.bind(window);
  const pollIntervalMs = config.pollIntervalMs ?? HEALTH_POLL_INTERVAL_MS;

  const healthBadge = doc.getElementById('health-badge');
  const healthText = doc.getElementById('health-text');
  const healthMeta = doc.getElementById('health-meta');

  const searchForm = doc.getElementById('search-form');
  const searchInput = /** @type {HTMLTextAreaElement | null} */ (doc.getElementById('search-input'));
  const kSelect = /** @type {HTMLSelectElement | null} */ (doc.getElementById('k-select'));
  const searchSubmit = /** @type {HTMLButtonElement | null} */ (doc.getElementById('search-submit'));
  const searchSpinner = doc.getElementById('search-spinner');
  const searchSubmitText = doc.getElementById('search-submit-text');

  const announcerEl = doc.getElementById('sr-announcer');

  const diagSection = doc.getElementById('diagnostics-section');
  const diagTotalTime = doc.getElementById('diag-total-time');
  const diagChannels = doc.getElementById('diag-channels');

  const stateContainer = doc.getElementById('state-container');
  const stateTitle = doc.getElementById('state-title');
  const stateMessage = doc.getElementById('state-message');
  const resultsList = doc.getElementById('results-list');

  let isSearching = false;

  function announce(message) {
    if (announcerEl) {
      announcerEl.textContent = message;
    }
  }

  function showState(stateType, title, message) {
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
    } catch {
      healthBadge.setAttribute('data-state', 'error');
      healthText.textContent = 'Sin conexión con el servidor (/health)';
      if (healthMeta) {
        healthMeta.textContent = '';
        healthMeta.hidden = true;
      }
    }
  }

  async function executeSearch() {
    if (isSearching || !searchInput || !kSelect) {
      return;
    }

    const texto = searchInput.value.trim();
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
      searchInput.focus();
      return;
    }

    const kValue = Number(kSelect.value) || 5;
    setLoading(true);
    announce('Buscando errores similares…');

    try {
      const response = await fetchFn('/search', {
        method: 'POST',
        headers: {
          'Content-Type': 'application/json',
          Accept: 'application/json',
        },
        body: JSON.stringify({ texto, k: kValue }),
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

      const casos = data && Array.isArray(data.casos) ? data.casos : [];
      if (casos.length === 0) {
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

      if (resultsList) {
        resultsList.textContent = '';
        for (const caso of casos) {
          const cardEl = buildCaseCard(doc, caso, {
            onCopy: (summaryText, btnEl) => copySolutionToClipboard(summaryText, btnEl, announcerEl),
          });
          resultsList.appendChild(cardEl);
        }
        resultsList.hidden = false;
      }

      const plural = casos.length === 1 ? '1 caso encontrado' : `${casos.length} casos encontrados`;
      announce(`Búsqueda completada: ${plural}.`);
    } catch {
      if (diagSection) {
        diagSection.hidden = true;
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

  const exampleButtons = doc.querySelectorAll('[data-example]');
  for (const btn of exampleButtons) {
    btn.addEventListener('click', () => {
      const exampleText = btn.getAttribute('data-example');
      if (searchInput && exampleText) {
        searchInput.value = exampleText;
        searchInput.focus();
        executeSearch();
      }
    });
  }

  refreshHealth();
  let pollTimer = null;
  if (pollIntervalMs > 0) {
    pollTimer = window.setInterval(refreshHealth, pollIntervalMs);
  }

  return {
    refreshHealth,
    executeSearch,
    stopPolling: () => {
      if (pollTimer !== null) {
        window.clearInterval(pollTimer);
      }
    },
  };
}

if (typeof window !== 'undefined' && typeof document !== 'undefined') {
  if (!window.__CASTOR_DISABLE_AUTO_INIT__) {
    initApp();
  }
}

