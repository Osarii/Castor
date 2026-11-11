/**
 * Controlador de la página de resultados del benchmark (`web/dev/benchmark.html`).
 * Soporta carga automática (`fetch('./resultados.json')` con respaldo a
 * `./resultados-ejemplo.json` en desarrollo), selector de archivo local con
 * `FileReader`, ordenamiento por columnas y filtrado de consultas.
 */

import {
  validateBenchmarkPayload,
  findBestConfiguration,
  isExampleDataset,
} from './benchmark-logic.js';

import {
  renderBeforeAfterSection,
  renderRankingTableBody,
  buildGroupedHitsSvg,
  buildLanguageComparisonSvg,
  buildLatencySvg,
  renderQueriesDetailTableBody,
} from './benchmark-dom.js';

export function initBenchmarkApp(config = {}) {
  const doc = config.doc || document;
  const fetchFn = config.fetchImpl || window.fetch.bind(window);

  const params = new URLSearchParams(window.location.search);
  const forcedTheme = params.get('theme');
  if (forcedTheme === 'light' || forcedTheme === 'dark') {
    doc.documentElement.setAttribute('data-theme', forcedTheme);
  }
  if (params.get('print') === '1') {
    doc.documentElement.setAttribute('data-print-preview', 'true');
  }

  const announcerEl = doc.getElementById('bench-announcer');
  const exampleBanner = doc.getElementById('example-banner');
  const errorCard = doc.getElementById('bench-error-card');
  const errorTitle = doc.getElementById('bench-error-title');
  const errorMsg = doc.getElementById('bench-error-msg');
  const dashboardEl = doc.getElementById('bench-dashboard');

  const metaDate = doc.getElementById('meta-date');
  const metaCases = doc.getElementById('meta-cases');
  const metaQueries = doc.getElementById('meta-queries');
  const metaK = doc.getElementById('meta-k');

  const beforeAfterContainer = doc.getElementById('before-after-container');
  const rankingTbody = doc.getElementById('ranking-tbody');
  const sortButtons = doc.querySelectorAll('.sort-btn[data-sort]');

  const chartHitsContainer = doc.getElementById('chart-hits-container');
  const chartLangContainer = doc.getElementById('chart-lang-container');
  const chartLatencyContainer = doc.getElementById('chart-latency-container');

  const selectDetailConfig = /** @type {HTMLSelectElement | null} */ (
    doc.getElementById('select-detail-config')
  );
  const checkOnlyFailures = /** @type {HTMLInputElement | null} */ (
    doc.getElementById('check-only-failures')
  );
  const queriesCountSummary = doc.getElementById('queries-count-summary');
  const queriesTbody = doc.getElementById('queries-tbody');

  const btnLoadDefault = doc.getElementById('btn-load-default');
  const btnLoadExample = doc.getElementById('btn-load-example');
  const fileInputJson = /** @type {HTMLInputElement | null} */ (
    doc.getElementById('file-input-json')
  );
  const btnPrintReport = doc.getElementById('btn-print-report');

  let currentPayload = null;
  let currentSortCol = 'hit3';
  let currentSortDir = /** @type {'asc' | 'desc'} */ ('desc');

  function announce(msg) {
    if (announcerEl) {
      announcerEl.textContent = msg;
    }
  }

  function showError(title, message) {
    if (dashboardEl) {
      dashboardEl.hidden = true;
    }
    if (exampleBanner) {
      exampleBanner.hidden = true;
    }
    if (errorCard && errorTitle && errorMsg) {
      errorTitle.textContent = title;
      errorMsg.textContent = message;
      errorCard.hidden = false;
    }
    announce(`${title}: ${message}`);
  }

  function updateSortHeadersUI() {
    for (const btn of sortButtons) {
      const col = btn.getAttribute('data-sort');
      const th = btn.closest('th');
      const ind = btn.querySelector('.sort-indicator');

      if (col === currentSortCol) {
        btn.classList.add('is-active');
        if (th) {
          th.setAttribute('aria-sort', currentSortDir === 'asc' ? 'ascending' : 'descending');
        }
        if (ind) {
          ind.textContent = currentSortDir === 'asc' ? '↑' : '↓';
        }
      } else {
        btn.classList.remove('is-active');
        if (th) {
          th.setAttribute('aria-sort', 'none');
        }
        if (ind) {
          ind.textContent = '↕';
        }
      }
    }
  }

  function refreshQueriesDetail() {
    if (!currentPayload || !queriesTbody || !selectDetailConfig) {
      return;
    }
    const selectedName = selectDetailConfig.value;
    const cfg =
      currentPayload.configuraciones.find((c) => c.nombre === selectedName) ||
      currentPayload.configuraciones.find((c) => c.estado === 'ok');

    const onlyFailures = Boolean(checkOnlyFailures && checkOnlyFailures.checked);
    const stats = renderQueriesDetailTableBody(doc, queriesTbody, cfg, onlyFailures);

    if (queriesCountSummary && cfg) {
      const filterNote = onlyFailures ? ' (filtrado: solo fallos ❌)' : '';
      queriesCountSummary.textContent = `Mostrando ${stats.totalShown} de ${stats.totalQueries} consultas para la configuración «${cfg.nombre}»${filterNote}.`;
    }
  }

  function renderFullPayload(rawPayload, sourceName = '') {
    const validation = validateBenchmarkPayload(rawPayload);
    if (!validation.valid || !validation.data) {
      showError('Estructura de resultados.json inválida', validation.error);
      return;
    }

    currentPayload = validation.data;
    if (errorCard) {
      errorCard.hidden = true;
    }
    if (dashboardEl) {
      dashboardEl.hidden = false;
    }

    // Mostrar u ocultar aviso de DATOS DE EJEMPLO
    if (exampleBanner) {
      exampleBanner.hidden = !isExampleDataset(currentPayload, sourceName);
    }

    // 1. Encabezado de metadatos
    if (metaDate) {
      metaDate.textContent = currentPayload.generado_utc.replace('T', ' ').replace('Z', ' UTC');
    }
    if (metaCases) {
      const numCasos = Number(currentPayload.base.casos).toLocaleString('es-CR');
      const esquema = currentPayload.base.esquema ? ` (esq. v${currentPayload.base.esquema})` : '';
      metaCases.textContent = `${numCasos} casos${esquema}`;
    }
    if (metaQueries) {
      metaQueries.textContent = String(currentPayload.consultas_total);
    }
    if (metaK) {
      metaK.textContent = `Top-${currentPayload.k}`;
    }

    // 7. Antes y después
    if (beforeAfterContainer) {
      renderBeforeAfterSection(doc, beforeAfterContainer, currentPayload.configuraciones);
    }

    // 2. Ranking de configuraciones
    updateSortHeadersUI();
    if (rankingTbody) {
      renderRankingTableBody(
        doc,
        rankingTbody,
        currentPayload.configuraciones,
        currentSortCol,
        currentSortDir
      );
    }

    // 3. Gráfica Hit@1, Hit@3, Hit@5
    if (chartHitsContainer) {
      chartHitsContainer.textContent = '';
      chartHitsContainer.appendChild(buildGroupedHitsSvg(doc, currentPayload.configuraciones));
    }

    // 4. Gráfica Español vs Inglés
    if (chartLangContainer) {
      chartLangContainer.textContent = '';
      chartLangContainer.appendChild(
        buildLanguageComparisonSvg(doc, currentPayload.configuraciones)
      );
    }

    // 5. Gráfica Latencia
    if (chartLatencyContainer) {
      chartLatencyContainer.textContent = '';
      chartLatencyContainer.appendChild(buildLatencySvg(doc, currentPayload.configuraciones));
    }

    // 6. Selector de configuración para detalle por consulta
    if (selectDetailConfig) {
      selectDetailConfig.textContent = '';
      const best = findBestConfiguration(currentPayload.configuraciones);
      const activeConfigs = currentPayload.configuraciones.filter((c) => c.estado === 'ok');

      for (const cfg of activeConfigs) {
        const opt = doc.createElement('option');
        opt.value = cfg.nombre;
        const isBest = best && best.nombre === cfg.nombre;
        opt.textContent = isBest
          ? `${cfg.nombre} ★ — ${cfg.descripcion || ''}`
          : `${cfg.nombre} — ${cfg.descripcion || ''}`;
        if (isBest) {
          opt.selected = true;
        }
        selectDetailConfig.appendChild(opt);
      }
    }

    refreshQueriesDetail();
    announce(`Resultados del benchmark cargados (${currentPayload.configuraciones.length} configuraciones).`);
  }

  async function fetchJsonFromUrl(url, fallbackToExample = false) {
    try {
      const response = await fetchFn(url, {
        method: 'GET',
        headers: { Accept: 'application/json' },
      });
      if (!response.ok) {
        throw new Error(`HTTP ${response.status}`);
      }
      const data = await response.json();
      renderFullPayload(data, url);
    } catch (err) {
      if (fallbackToExample) {
        try {
          const fallbackResp = await fetchFn('./resultados-ejemplo.json', {
            method: 'GET',
            headers: { Accept: 'application/json' },
          });
          if (fallbackResp.ok) {
            const exampleData = await fallbackResp.json();
            renderFullPayload(exampleData, 'resultados-ejemplo.json');
            return;
          }
        } catch {
          // continúa al mensaje de error
        }
      }
      showError(
        `No se encontró ${url}`,
        'Podés abrir cualquier archivo resultados.json desde tu disco con el botón «Abrir resultados.json local…» o cargar los datos de ejemplo.'
      );
    }
  }

  // Eventos de ordenamiento de columnas
  for (const btn of sortButtons) {
    btn.addEventListener('click', () => {
      const col = btn.getAttribute('data-sort');
      if (!col || !currentPayload) return;

      if (currentSortCol === col) {
        currentSortDir = currentSortDir === 'desc' ? 'asc' : 'desc';
      } else {
        currentSortCol = col;
        currentSortDir = col === 'p50_ms' || col === 'p95_ms' || col === 'nombre' ? 'asc' : 'desc';
      }

      updateSortHeadersUI();
      if (rankingTbody) {
        renderRankingTableBody(
          doc,
          rankingTbody,
          currentPayload.configuraciones,
          currentSortCol,
          currentSortDir
        );
      }
    });
  }

  if (selectDetailConfig) {
    selectDetailConfig.addEventListener('change', refreshQueriesDetail);
  }

  if (checkOnlyFailures) {
    checkOnlyFailures.addEventListener('change', refreshQueriesDetail);
  }

  if (btnLoadDefault) {
    btnLoadDefault.addEventListener('click', () => {
      fetchJsonFromUrl('./resultados.json', false);
    });
  }

  if (btnLoadExample) {
    btnLoadExample.addEventListener('click', () => {
      fetchJsonFromUrl('./resultados-ejemplo.json', false);
    });
  }

  if (fileInputJson) {
    fileInputJson.addEventListener('change', () => {
      const file = fileInputJson.files && fileInputJson.files[0];
      if (!file) return;

      const reader = new FileReader();
      reader.addEventListener('load', () => {
        try {
          const parsed = JSON.parse(String(reader.result));
          renderFullPayload(parsed, file.name);
        } catch {
          showError(
            'Error al leer el archivo JSON',
            `El archivo «${file.name}» no contiene JSON válido.`
          );
        }
      });
      reader.addEventListener('error', () => {
        showError('Error de lectura', `No se pudo leer el archivo «${file.name}».`);
      });
      reader.readAsText(file);
    });
  }

  if (btnPrintReport) {
    btnPrintReport.addEventListener('click', () => {
      window.print();
    });
  }

  const initialSource = params.get('source') === 'example'
    ? './resultados-ejemplo.json'
    : './resultados.json';
  fetchJsonFromUrl(initialSource, true);

  return {
    renderFullPayload,
    fetchJsonFromUrl,
  };
}

if (typeof window !== 'undefined' && typeof document !== 'undefined') {
  if (!window.__CASTOR_DISABLE_BENCHMARK_AUTO_INIT__) {
    initBenchmarkApp();
  }
}

