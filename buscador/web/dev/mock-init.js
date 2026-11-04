/**
 * Inicializador de desarrollo para `dev/mock.html`.
 * Conecta los mismos módulos de `../dist/` contra respuestas simuladas locales.
 */

import { initApp } from '../dist/app.js';
import { MOCK_HEALTH_STATES, buildMockSearchResponse } from './mock-data.js';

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

async function mockFetch(url, options = {}) {
  await new Promise((resolve) => window.setTimeout(resolve, 140));

  const path = String(url);
  if (path.endsWith('/health')) {
    const payload = MOCK_HEALTH_STATES[currentHealthMode] || MOCK_HEALTH_STATES.ok;
    return {
      ok: currentHealthMode !== 'http503',
      status: currentHealthMode === 'http503' ? 503 : 200,
      json: async () => payload,
    };
  }

  if (path.endsWith('/search')) {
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
      currentSearchScenario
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

const healthSelect = document.getElementById('mock-health-select');
const scenarioSelect = document.getElementById('mock-scenario-select');

if (healthSelect) {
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

if (scenarioSelect) {
  scenarioSelect.addEventListener('change', (e) => {
    currentSearchScenario = e.target.value;
    appController.executeSearch();
  });
}

// Ejecutar una búsqueda inicial con el primer ejemplo para mostrar tarjetas de inmediato en dev
const searchInput = document.getElementById('search-input');
if (searchInput) {
  searchInput.value = 'npm ERR! code ERESOLVE\nnpm ERR! ERESOLVE unable to resolve dependency tree';
  appController.executeSearch();
}
