/**
 * Inicializador de desarrollo para `dev/mock.html`.
 * Conecta los mismos módulos de `../dist/` contra respuestas simuladas locales.
 */

import { initApp } from '../dist/app.js';
import {
  MOCK_HEALTH_STATES,
  buildMockSearchResponse,
  buildMockImageResponse,
  buildMockFeedbackResponse,
} from './mock-data.js';

window.__CASTOR_DISABLE_AUTO_INIT__ = true;

const params = new URLSearchParams(window.location.search);
const forcedTheme = params.get('theme');
if (forcedTheme === 'light' || forcedTheme === 'dark') {
  document.documentElement.setAttribute('data-theme', forcedTheme);
}
if (params.get('viewport') === '360') {
  document.documentElement.setAttribute('data-viewport', '360');
}

function clearStoredVotes() {
  try {
    const keysToRemove = [];
    for (let i = 0; i < window.localStorage.length; i += 1) {
      const k = window.localStorage.key(i);
      if (k && k.startsWith('castor.voto.')) {
        keysToRemove.push(k);
      }
    }
    for (const k of keysToRemove) {
      window.localStorage.removeItem(k);
    }
  } catch {
    // ignore
  }
}

if (params.get('clearVotes') === '1') {
  clearStoredVotes();
}

let currentHealthMode = params.get('health') || 'ok';
let currentSearchScenario = params.get('scenario') || 'normal';
let currentImageScenario = params.get('imageScenario') || 'ok';
let currentFeedbackScenario = params.get('feedbackScenario') || '200';

/**
 * Espera `ms` milisegundos respetando `AbortSignal`.
 *
 * @param {number} ms
 * @param {AbortSignal} [signal]
 * @returns {Promise<void>}
 */
function delayWithAbort(ms, signal) {
  return new Promise((resolve, reject) => {
    if (signal && signal.aborted) {
      const abortErr = new Error('The operation was aborted');
      abortErr.name = 'AbortError';
      reject(abortErr);
      return;
    }

    const timer = window.setTimeout(() => {
      if (signal) {
        signal.removeEventListener('abort', onAbort);
      }
      resolve();
    }, ms);

    function onAbort() {
      window.clearTimeout(timer);
      const abortErr = new Error('The operation was aborted');
      abortErr.name = 'AbortError';
      reject(abortErr);
    }

    if (signal) {
      signal.addEventListener('abort', onAbort, { once: true });
    }
  });
}

async function mockFetch(url, options = {}) {
  const path = String(url);

  if (path.endsWith('/health')) {
    await delayWithAbort(100, options.signal);
    const payload = MOCK_HEALTH_STATES[currentHealthMode] || MOCK_HEALTH_STATES.ok;
    return {
      ok: currentHealthMode !== 'http503',
      status: currentHealthMode === 'http503' ? 503 : 200,
      json: async () => payload,
    };
  }

  if (path.endsWith('/imagen/texto')) {
    let fileName = 'captura.png';
    if (options.body && typeof options.body.get === 'function') {
      const fileObj = options.body.get('imagen');
      if (fileObj && typeof fileObj.name === 'string') {
        fileName = fileObj.name;
      }
    }

    const simulated = buildMockImageResponse(
      /** @type {any} */ (currentImageScenario),
      fileName
    );
    const customDelay = Number(params.get('imageDelayMs'));
    const waitMs = Number.isFinite(customDelay) && customDelay >= 0 ? customDelay : simulated.delayMs;

    await delayWithAbort(waitMs, options.signal);

    return {
      ok: simulated.ok,
      status: simulated.status,
      json: async () => simulated.body,
    };
  }

  if (path.endsWith('/search')) {
    await delayWithAbort(140, options.signal);
    let parsedBody = { texto: '', k: 5 };
    try {
      if (options.body) {
        parsedBody = JSON.parse(String(options.body));
      }
    } catch {
      // ignore
    }

    const simulated = buildMockSearchResponse(
      parsedBody.texto || '',
      parsedBody.k || 5,
      /** @type {any} */ (currentSearchScenario)
    );

    return {
      ok: simulated.ok,
      status: simulated.status,
      json: async () => simulated.body,
    };
  }

  if (path.endsWith('/feedback')) {
    await delayWithAbort(110, options.signal);
    let parsedVote = {};
    try {
      if (options.body) {
        parsedVote = JSON.parse(String(options.body));
      }
    } catch {
      // ignore
    }

    const simulated = buildMockFeedbackResponse(
      parsedVote,
      /** @type {any} */ (currentFeedbackScenario)
    );

    return {
      ok: simulated.ok,
      status: simulated.status,
      json: async () => simulated.body,
    };
  }

  return {
    ok: false,
    status: 404,
    json: async () => ({ error: 'Ruta no encontrada en el mock' }),
  };
}

const appController = initApp({
  fetchImpl: mockFetch,
  pollIntervalMs: 30000,
});

const healthSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-health-select'));
const feedbackSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-feedback-select'));
const clearVotesBtn = /** @type {HTMLButtonElement | null} */ (document.getElementById('mock-clear-votes-btn'));
const imageSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-image-select'));
const scenarioSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-scenario-select'));

if (healthSelect) {
  healthSelect.value = currentHealthMode;
  healthSelect.addEventListener('change', async (e) => {
    currentHealthMode = e.target.value;
    if (currentHealthMode === 'degradado') {
      currentSearchScenario = 'degradado';
      if (scenarioSelect) {
        scenarioSelect.value = 'degradado';
      }
    } else if (currentHealthMode === 'ok' && currentSearchScenario === 'degradado') {
      currentSearchScenario = 'normal';
      if (scenarioSelect) {
        scenarioSelect.value = 'normal';
      }
    }
    await appController.refreshHealth();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput && searchInput.value.trim()) {
      await appController.executeSearch();
    }
  });
}

if (feedbackSelect) {
  feedbackSelect.value = currentFeedbackScenario;
  feedbackSelect.addEventListener('change', (e) => {
    currentFeedbackScenario = e.target.value;
  });
}

if (clearVotesBtn) {
  clearVotesBtn.addEventListener('click', () => {
    clearStoredVotes();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput && searchInput.value.trim()) {
      appController.executeSearch();
    }
  });
}

if (imageSelect) {
  imageSelect.value = currentImageScenario;
  imageSelect.addEventListener('change', (e) => {
    currentImageScenario = e.target.value;
  });
}

if (scenarioSelect) {
  scenarioSelect.value = currentSearchScenario;
  scenarioSelect.addEventListener('change', (e) => {
    currentSearchScenario = e.target.value;
    appController.executeSearch();
  });
}

async function loadSampleCaptureFromPath(capturePath) {
  try {
    const resp = await window.fetch(capturePath);
    const blob = await resp.blob();
    const name = capturePath.split('/').pop() || 'captura.png';
    const file = new File([blob], name, { type: blob.type || 'image/png' });
    await appController.handleImageFile(file);
  } catch {
    // ignore in mock
  }
}

const sampleButtons = document.querySelectorAll('[data-sample-capture]');
for (const btn of sampleButtons) {
  btn.addEventListener('click', () => {
    const path = btn.getAttribute('data-sample-capture');
    if (path) {
      loadSampleCaptureFromPath(path);
    }
  });
}

const autoSample = params.get('autoSample');
const autoVote = params.get('autoVote');
const isVagueParam = params.get('vague') === '1';
const isVagueDockerParam = params.get('vagueDocker') === '1';
const isSpecificParam = params.get('specific') === '1';
const isSpecificDispersedParam = params.get('specificDispersed') === '1';
const initialEmpty = params.get('initialEmpty') === '1';

const btnVague = document.getElementById('mock-btn-vague');
const btnSpecific = document.getElementById('mock-btn-specific');
const btnSpecificDispersed = document.getElementById('mock-btn-specific-dispersed');

if (btnVague) {
  btnVague.addEventListener('click', () => {
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'la construcción de mi proyecto no funciona como debería, algo no está bien';
      currentSearchScenario = 'vaga';
      if (scenarioSelect) {
        scenarioSelect.value = 'vaga';
      }
      appController.executeSearch();
    }
  });
}

if (btnSpecificDispersed) {
  btnSpecificDispersed.addEventListener('click', () => {
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'ECONNREFUSED 127.0.0.1:5432';
      currentSearchScenario = 'especifica-dispersa';
      if (scenarioSelect) {
        scenarioSelect.value = 'especifica-dispersa';
      }
      appController.executeSearch();
    }
  });
}

if (btnSpecific) {
  btnSpecific.addEventListener('click', () => {
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'docker no levanta el contenedor con exit code 137';
      currentSearchScenario = 'especifica';
      if (scenarioSelect) {
        scenarioSelect.value = 'especifica';
      }
      appController.executeSearch();
    }
  });
}

if (autoSample) {
  window.setTimeout(() => {
    loadSampleCaptureFromPath(`./capturas/${autoSample}`);
  }, 220);
} else if (isVagueParam || isVagueDockerParam) {
  window.setTimeout(async () => {
    await appController.refreshHealth();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'la construcción de mi proyecto no funciona como debería, algo no está bien';
      currentSearchScenario = 'vaga';
      if (scenarioSelect) {
        scenarioSelect.value = 'vaga';
      }
      await appController.executeSearch();

      if (isVagueDockerParam) {
        window.setTimeout(() => {
          const dockerBtn = /** @type {HTMLButtonElement | null} */ (
            document.querySelector('.tool-filter-btn[data-family="Docker"]')
          );
          if (dockerBtn) {
            dockerBtn.click();
          }
        }, 120);
      }
    }
  }, 150);
} else if (isSpecificDispersedParam) {
  window.setTimeout(async () => {
    await appController.refreshHealth();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'ECONNREFUSED 127.0.0.1:5432';
      currentSearchScenario = 'especifica-dispersa';
      if (scenarioSelect) {
        scenarioSelect.value = 'especifica-dispersa';
      }
      await appController.executeSearch();
    }
  }, 150);
} else if (isSpecificParam) {
  window.setTimeout(async () => {
    await appController.refreshHealth();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'docker no levanta el contenedor con exit code 137';
      currentSearchScenario = 'especifica';
      if (scenarioSelect) {
        scenarioSelect.value = 'especifica';
      }
      await appController.executeSearch();
    }
  }, 150);
} else if (!initialEmpty) {
  window.setTimeout(async () => {
    await appController.refreshHealth();
    const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
    if (searchInput) {
      searchInput.value = 'npm ERR! code ERESOLVE\nnpm ERR! ERESOLVE unable to resolve dependency tree';
      await appController.executeSearch();

      if (autoVote === 'yes' || autoVote === 'no') {
        const selector =
          autoVote === 'yes'
            ? '.feedback-btn[data-vote="yes"]'
            : '.feedback-btn[data-vote="no"]';
        const firstVoteBtn = /** @type {HTMLButtonElement | null} */ (document.querySelector(selector));
        if (firstVoteBtn) {
          firstVoteBtn.click();
        }
      }
    }
  }, 150);
}
