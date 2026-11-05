/**
 * Inicializador de desarrollo para `dev/mock.html`.
 * Conecta los mismos módulos de `../dist/` contra respuestas simuladas locales.
 */

import { initApp } from '../dist/app.js';
import {
  MOCK_HEALTH_STATES,
  buildMockSearchResponse,
  buildMockImageResponse,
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

let currentHealthMode = params.get('health') || 'ok';
let currentSearchScenario = params.get('scenario') || 'normal';
let currentImageScenario = params.get('imageScenario') || 'ok';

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
const imageSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-image-select'));
const scenarioSelect = /** @type {HTMLSelectElement | null} */ (document.getElementById('mock-scenario-select'));

if (healthSelect) {
  healthSelect.value = currentHealthMode;
  healthSelect.addEventListener('change', (e) => {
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
    appController.refreshHealth();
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
const initialEmpty = params.get('initialEmpty') === '1';

if (autoSample) {
  window.setTimeout(() => {
    loadSampleCaptureFromPath(`./capturas/${autoSample}`);
  }, 220);
} else if (!initialEmpty) {
  const searchInput = /** @type {HTMLTextAreaElement | null} */ (document.getElementById('search-input'));
  if (searchInput) {
    searchInput.value = 'npm ERR! code ERESOLVE\nnpm ERR! ERESOLVE unable to resolve dependency tree';
    appController.executeSearch();
  }
}
