import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import {
  validateHttpUrl,
  formatDurationMs,
  getActiveRankBadges,
  formatChannelDiagnostic,
  getDiagnosticChannelsList,
  formatHealthStatus,
  MAX_IMAGE_BYTES,
  validateImageFile,
  formatVisionHealth,
  formatVisionResponse,
  VOTE_STORAGE_PREFIX,
  formatFeedbackHealth,
  hasStoredSolutionVote,
  saveStoredSolutionVote,
  formatFeedbackResponse,
} from '../dist/format.js';

import { initApp } from '../dist/app.js';

import {
  buildCaseCard,
  buildSourceItem,
  buildSolutionItem,
  renderDiagnosticsBar,
} from '../dist/dom.js';

import {
  validateBenchmarkPayload,
  sortConfigurations,
  findBestConfiguration,
  computeBeforeAfterComparison,
  clampPercentage,
  ratioToClampedPercent,
  scaleLatencyWidthPercent,
  classifyQueryRank,
  formatSvgConfigLabel,
  computeSvgLeftMargin,
} from '../dev/benchmark-logic.js';

import {
  renderRankingTableBody,
  buildGroupedHitsSvg,
  buildLanguageComparisonSvg,
  buildLatencySvg,
  renderQueriesDetailTableBody,
} from '../dev/benchmark-dom.js';

const __dirname = path.dirname(fileURLToPath(import.meta.url));

/**
 * Implementación mínima de DOM (sin dependencias externas) para probar
 * de forma determinista el armado de nodos en Node.js con `node --test`.
 */
class FakeElement {
  constructor(tagName) {
    this.tagName = String(tagName).toUpperCase();
    this.className = '';
    this._textContent = '';
    this.attributes = new Map();
    this.children = [];
    this.listeners = new Map();
    this.hidden = false;
    this.disabled = false;
    this.type = '';
  }

  get textContent() {
    if (this._textContent) {
      return this._textContent;
    }
    return this.children
      .map((c) => (c && c.tagName !== 'TITLE' ? c.textContent : ''))
      .join('');
  }

  set textContent(val) {
    this._textContent = String(val ?? '');
    if (this._textContent === '') {
      this.children = [];
    }
  }

  setAttribute(name, value) {
    this.attributes.set(String(name), String(value));
    if (String(name) === 'class') {
      this.className = String(value);
    }
  }

  getAttribute(name) {
    return this.attributes.has(String(name)) ? this.attributes.get(String(name)) : null;
  }

  removeAttribute(name) {
    this.attributes.delete(String(name));
  }

  appendChild(child) {
    this.children.push(child);
    return child;
  }

  addEventListener(event, callback) {
    const list = this.listeners.get(event) || [];
    list.push(callback);
    this.listeners.set(event, list);
  }

  queryAll(predicate, acc = []) {
    if (predicate(this)) {
      acc.push(this);
    }
    for (const child of this.children) {
      if (child && typeof child.queryAll === 'function') {
        child.queryAll(predicate, acc);
      }
    }
    return acc;
  }

  findByClass(cls) {
    return this.queryAll((el) => el.className.split(/\s+/).includes(cls));
  }

  findByTag(tag) {
    const upper = String(tag).toUpperCase();
    return this.queryAll((el) => el.tagName === upper);
  }
}

function createFakeDocument() {
  return {
    createElement(tagName) {
      return new FakeElement(tagName);
    },
    createElementNS(_ns, tagName) {
      return new FakeElement(tagName);
    },
  };
}

test('validateHttpUrl permite solo esquemas http: y https: y bloquea javascript: o data:', () => {
  assert.equal(
    validateHttpUrl('https://docs.npmjs.com/cli/v10'),
    'https://docs.npmjs.com/cli/v10'
  );
  assert.equal(
    validateHttpUrl('http://localhost:8080/recurso'),
    'http://localhost:8080/recurso'
  );
  assert.equal(validateHttpUrl('javascript:alert(1)'), null);
  assert.equal(validateHttpUrl('JAVASCRIPT:alert(document.cookie)'), null);
  assert.equal(validateHttpUrl('data:text/html,<script>alert(1)</script>'), null);
  assert.equal(validateHttpUrl('vbscript:msgbox(1)'), null);
  assert.equal(validateHttpUrl('ftp://files.example.com/a.txt'), null);
  assert.equal(validateHttpUrl('no-es-una-url'), null);
  assert.equal(validateHttpUrl(''), null);
  assert.equal(validateHttpUrl(null), null);
});

test('getActiveRankBadges solo genera insignias para canales con rango mayor que 0', () => {
  assert.deepEqual(
    getActiveRankBadges({ exacto: 0, lexico: 0, semantico: 0 }),
    []
  );

  const partial = getActiveRankBadges({ exacto: 1, lexico: 0, semantico: 4 });
  assert.deepEqual(partial, [
    { key: 'exacto', label: 'Exacto', rank: 1, text: 'Exacto #1' },
    { key: 'semantico', label: 'Semántica', rank: 4, text: 'Semántica #4' },
  ]);

  const all = getActiveRankBadges({ exacto: 2, lexico: 1, semantico: 3 });
  assert.deepEqual(
    all.map((b) => b.text),
    ['Exacto #2', 'Texto #1', 'Semántica #3']
  );
});

test('mensaje con <img src=x onerror=alert(1)> se asigna como texto literal (textContent) sin crear nodos IMG', () => {
  const doc = createFakeDocument();
  const payloadMalicioso = '<img src=x onerror=alert(1)>';

  const card = buildCaseCard(doc, {
    id: 99,
    tool: 'npm',
    error_code: 'ERR_XSS',
    mensaje: payloadMalicioso,
    ejemplo: '<script>evil()</script>',
    rangos: { exacto: 1, lexico: 0, semantico: 0 },
    soluciones: [
      {
        summary: 'Usar textContent siempre: <svg onload=alert(1)>',
        confirmations: 5,
        failures: 0,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  });

  // No debe existir ningún elemento <img> ni <script> ni <svg> en el árbol construido
  assert.equal(card.findByTag('IMG').length, 0);
  assert.equal(card.findByTag('SCRIPT').length, 0);
  assert.equal(card.findByTag('SVG').length, 0);

  // El título h2.case-message debe conservar exactamente la cadena como textContent
  const headings = card.findByClass('case-message');
  assert.equal(headings.length, 1);
  assert.equal(headings[0].textContent, payloadMalicioso);

  // El bloque <pre><code> debe contener el ejemplo literal en textContent
  const codes = card.findByTag('CODE');
  const preCode = codes.find((c) => c.textContent === '<script>evil()</script>');
  assert.ok(preCode, 'El ejemplo se pintó con textContent dentro de <code>');
});

test('fuente con javascript:alert(1) no genera enlace <a>, mientras que https: genera enlace seguro', () => {
  const doc = createFakeDocument();

  const unsafeLi = buildSourceItem(doc, {
    url: 'javascript:alert(1)',
    title: 'Enlace malicioso',
    excerpt: 'Extracto de prueba',
    verified: false,
  });

  assert.equal(unsafeLi.findByTag('A').length, 0, 'No debe crear etiqueta <a> para javascript:');
  const unlinkedTitles = unsafeLi.findByClass('source-unlinked-title');
  assert.equal(unlinkedTitles.length, 1);
  assert.equal(unlinkedTitles[0].textContent, 'Enlace malicioso');

  const safeLi = buildSourceItem(doc, {
    url: 'https://postgresql.org/docs/current/errcodes-appendix.html',
    title: 'PostgreSQL Error Codes',
    excerpt: 'Tabla oficial SQLSTATE',
    verified: true,
  });

  const links = safeLi.findByTag('A');
  assert.equal(links.length, 1);
  assert.equal(
    links[0].getAttribute('href'),
    'https://postgresql.org/docs/current/errcodes-appendix.html'
  );
  assert.equal(links[0].getAttribute('rel'), 'noopener noreferrer');
  assert.equal(links[0].getAttribute('target'), '_blank');
  assert.equal(links[0].textContent, 'PostgreSQL Error Codes');
});

test('rangos en 0 no generan insignia en el DOM de la tarjeta', () => {
  const doc = createFakeDocument();

  const cardZero = buildCaseCard(doc, {
    id: 10,
    tool: 'go',
    error_code: 'E01',
    mensaje: 'Error de prueba',
    rangos: { exacto: 0, lexico: 0, semantico: 0 },
    soluciones: [],
    fuentes: [],
  });

  assert.equal(cardZero.findByClass('rank-badge').length, 0);

  const cardLexOnly = buildCaseCard(doc, {
    id: 11,
    tool: 'go',
    error_code: 'E02',
    mensaje: 'Error léxico',
    rangos: { exacto: 0, lexico: 3, semantico: 0 },
    soluciones: [],
    fuentes: [],
  });

  const badges = cardLexOnly.findByClass('rank-badge');
  assert.equal(badges.length, 1);
  assert.equal(badges[0].textContent, 'Texto #3');
  assert.equal(badges[0].getAttribute('data-channel'), 'lexico');
});

test('soluciones muestran la primera visible y agrupan las adicionales en <details>', () => {
  const doc = createFakeDocument();
  let copiedText = null;

  const card = buildCaseCard(
    doc,
    {
      id: 25,
      tool: 'docker',
      error_code: 'EXIT_137',
      mensaje: 'Container killed with exit code 137 (OOMKilled)',
      rangos: { exacto: 1, lexico: 2, semantico: 1 },
      soluciones: [
        {
          summary: 'Aumentar memory limit del contenedor.',
          confirmations: 12,
          failures: 1,
          verified_by_runtime: true,
        },
        {
          summary: 'Reducir heap máximo del proceso Node (--max-old-space-size).',
          confirmations: 4,
          failures: 0,
          verified_by_runtime: false,
        },
      ],
      fuentes: [],
    },
    {
      onCopy: (text) => {
        copiedText = text;
      },
    }
  );

  const detailsEls = card.findByTag('DETAILS');
  assert.equal(detailsEls.length, 1, 'Debe crear un bloque <details> para la segunda solución');

  const verifiedBadges = card.findByClass('verified-runtime-badge');
  assert.equal(verifiedBadges.length, 1, 'Solo la primera solución tiene verified_by_runtime=true');

  const copyButtons = card.findByClass('copy-btn');
  assert.equal(copyButtons.length, 2);

  // Simular click en el primer botón de copiar
  const clickHandlers = copyButtons[0].listeners.get('click') || [];
  assert.equal(clickHandlers.length, 1);
  clickHandlers[0]();
  assert.equal(copiedText, 'Aumentar memory limit del contenedor.');
});

test('formatChannelDiagnostic y renderDiagnosticsBar formatean motivos y canales no usados', () => {
  const diagUnused = formatChannelDiagnostic('semantico', {
    usado: false,
    resultados: 0,
    motivo: 'timeout',
    duracion_ms: 0,
  });
  assert.equal(diagUnused.usado, false);
  assert.equal(diagUnused.text, 'Semántica: no usada · timeout');

  const diagUsed = formatChannelDiagnostic('exacto', {
    usado: true,
    resultados: 1,
    motivo: '',
    duracion_ms: 2.3,
  });
  assert.equal(diagUsed.usado, true);
  assert.equal(diagUsed.text, 'Exacto: 1 resultado (2.3 ms)');

  const doc = createFakeDocument();
  const sectionEl = doc.createElement('section');
  sectionEl.hidden = true;
  const totalTimeEl = doc.createElement('strong');
  const channelsListEl = doc.createElement('ul');

  renderDiagnosticsBar(
    doc,
    { sectionEl, totalTimeEl, channelsListEl },
    {
      duracion_ms: 14.2,
      canales: {
        exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.2 },
        lexico: { usado: true, resultados: 3, motivo: '', duracion_ms: 4.0 },
        semantico: { usado: false, resultados: 0, motivo: 'timeout', duracion_ms: 9.0 },
      },
    }
  );

  assert.equal(sectionEl.hidden, false);
  assert.equal(totalTimeEl.textContent, 'Tiempo total: 14.2 ms');
  assert.equal(channelsListEl.children.length, 3);
  assert.equal(channelsListEl.children[2].textContent, 'Semántica: no usada · timeout');
});

test('formatHealthStatus traduce ok, degradado y error según especificación', () => {
  const ok = formatHealthStatus({ estado: 'ok', base: { casos: 3562 } });
  assert.equal(ok.state, 'ok');
  assert.equal(ok.text, 'Búsqueda completa');

  const deg = formatHealthStatus({ estado: 'degradado', base: { casos: 3562 } });
  assert.equal(deg.state, 'degradado');
  assert.equal(deg.text, 'Sin búsqueda semántica (Ollama no disponible)');

  const err = formatHealthStatus({ estado: 'error' });
  assert.equal(err.state, 'error');

  assert.equal(formatDurationMs(0.4), '< 1 ms');
  assert.equal(formatDurationMs(150.6), '151 ms');
});

test('reranker en tarjetas: insignia presente cuando rangos.reranker > 0 y ausente con 0 o sin el campo', () => {
  const doc = createFakeDocument();

  // 1. Sin el campo reranker (API B4 actual)
  const cardWithoutField = buildCaseCard(doc, {
    id: 1,
    tool: 'npm',
    error_code: 'E1',
    mensaje: 'Sin reranker',
    rangos: { exacto: 1, lexico: 2, semantico: 0 },
  });
  assert.deepEqual(
    cardWithoutField.findByClass('rank-badge').map((b) => b.textContent),
    ['Exacto #1', 'Texto #2']
  );

  // 2. Con rangos.reranker === 0
  const cardZeroReranker = buildCaseCard(doc, {
    id: 2,
    tool: 'npm',
    error_code: 'E2',
    mensaje: 'Reranker en cero',
    rangos: { exacto: 0, lexico: 1, semantico: 2, reranker: 0 },
  });
  assert.deepEqual(
    cardZeroReranker.findByClass('rank-badge').map((b) => b.textContent),
    ['Texto #1', 'Semántica #2']
  );

  // 3. Con rangos.reranker > 0
  const cardActiveReranker = buildCaseCard(doc, {
    id: 3,
    tool: 'npm',
    error_code: 'E3',
    mensaje: 'Reranker activo',
    rangos: { exacto: 0, lexico: 3, semantico: 2, reranker: 1 },
  });
  const badges = cardActiveReranker.findByClass('rank-badge');
  assert.deepEqual(
    badges.map((b) => b.textContent),
    ['Texto #3', 'Semántica #2', 'Reranker #1']
  );
  assert.equal(badges[2].getAttribute('data-channel'), 'reranker');
});

test('barra de diagnóstico con reranker (usado y no usado) y sin él', () => {
  const doc = createFakeDocument();
  const sectionEl = doc.createElement('section');
  const totalTimeEl = doc.createElement('strong');
  const channelsListEl = doc.createElement('ul');

  // Sin campo reranker: exactamente 3 píldoras
  renderDiagnosticsBar(
    doc,
    { sectionEl, totalTimeEl, channelsListEl },
    {
      duracion_ms: 10,
      canales: {
        exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1 },
        lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 3 },
        semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 6 },
      },
    }
  );
  assert.equal(channelsListEl.children.length, 3);

  // Con reranker usado: 4 píldoras
  renderDiagnosticsBar(
    doc,
    { sectionEl, totalTimeEl, channelsListEl },
    {
      duracion_ms: 35,
      canales: {
        exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1 },
        lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 3 },
        semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 6 },
        reranker: { usado: true, resultados: 3, motivo: '', duracion_ms: 25 },
      },
    }
  );
  assert.equal(channelsListEl.children.length, 4);
  assert.equal(channelsListEl.children[3].getAttribute('data-channel'), 'reranker');
  assert.equal(channelsListEl.children[3].getAttribute('data-used'), 'true');
  assert.equal(channelsListEl.children[3].textContent, 'Reranker: 3 resultados (25 ms)');

  // Con reranker no usado (caído / timeout): en ámbar (data-used="false") con motivo
  const listWithFailedReranker = getDiagnosticChannelsList({
    exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1 },
    lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 3 },
    semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 6 },
    reranker: { usado: false, resultados: 0, motivo: 'timeout', duracion_ms: 0 },
  });
  assert.equal(listWithFailedReranker.length, 4);
  assert.equal(listWithFailedReranker[3].usado, false);
  assert.equal(listWithFailedReranker[3].text, 'Reranker: no usado · timeout');
});

test('benchmark: ordenar el ranking deja siempre las omitidas al final y resalta la mejor', () => {
  const sampleConfigs = [
    {
      nombre: 'omitida_ollama',
      estado: 'omitida',
      motivo: 'sin modelo',
      metricas: null,
    },
    {
      nombre: 'base',
      estado: 'ok',
      metricas: { hit1: 0.4, hit3: 0.65, hit5: 0.75, mrr10: 0.55, p50_ms: 60, p95_ms: 110 },
    },
    {
      nombre: 'rerank_top15',
      estado: 'ok',
      metricas: { hit1: 0.64, hit3: 0.87, hit5: 0.91, mrr10: 0.76, p50_ms: 112, p95_ms: 190 },
    },
    {
      nombre: 'solo_lexico',
      estado: 'ok',
      metricas: { hit1: 0.35, hit3: 0.52, hit5: 0.6, mrr10: 0.45, p50_ms: 6, p95_ms: 14 },
    },
  ];

  // Orden por defecto: Hit@3 descendente
  const byHit3Desc = sortConfigurations(sampleConfigs, 'hit3', 'desc');
  assert.deepEqual(
    byHit3Desc.map((c) => c.nombre),
    ['rerank_top15', 'base', 'solo_lexico', 'omitida_ollama']
  );

  // Orden por p50_ms ascendente: las omitidas siguen al final
  const byP50Asc = sortConfigurations(sampleConfigs, 'p50_ms', 'asc');
  assert.deepEqual(
    byP50Asc.map((c) => c.nombre),
    ['solo_lexico', 'base', 'rerank_top15', 'omitida_ollama']
  );

  const best = findBestConfiguration(sampleConfigs);
  assert.equal(best.nombre, 'rerank_top15');

  const comp = computeBeforeAfterComparison(sampleConfigs);
  assert.ok(comp);
  assert.equal(comp.baseConfig.nombre, 'base');
  assert.equal(comp.bestConfig.nombre, 'rerank_top15');
  assert.equal(comp.diffPoints, 22);
  assert.equal(comp.formattedDiff, '+22 pp');
});

test('benchmark: escalas de gráficas acotan valores entre 0 y 100 % sin desbordar', () => {
  assert.equal(clampPercentage(-15), 0);
  assert.equal(clampPercentage(0), 0);
  assert.equal(clampPercentage(54.36), 54.4);
  assert.equal(clampPercentage(145.8), 100);
  assert.equal(clampPercentage(NaN), 0);

  assert.equal(ratioToClampedPercent(-0.2), 0);
  assert.equal(ratioToClampedPercent(0.778), 77.8);
  assert.equal(ratioToClampedPercent(1.35), 100);

  assert.equal(scaleLatencyWidthPercent(50, 200), 25);
  assert.equal(scaleLatencyWidthPercent(300, 200), 100);
  assert.equal(scaleLatencyWidthPercent(-10, 200), 0);

  // Verificar que el SVG generado tiene barras con data-percent en [0, 100]
  const doc = createFakeDocument();
  const svg = buildGroupedHitsSvg(doc, [
    {
      nombre: 'desborde_test',
      estado: 'ok',
      metricas: { hit1: -0.5, hit3: 0.75, hit5: 1.8, mrr10: 0.5, p50_ms: 10, p95_ms: 20 },
    },
  ]);
  const rects = svg.findByTag('RECT');
  assert.equal(rects.length, 3);
  for (const r of rects) {
    const pct = Number(r.getAttribute('data-percent'));
    assert.ok(pct >= 0 && pct <= 100, `Porcentaje fuera de [0, 100]: ${pct}`);
  }
});

test('benchmark: clasificación de rango devuelve ✅ para 1, 🟡 para 2–5 y ❌ para 0 o > 5', () => {
  const r1 = classifyQueryRank(1);
  assert.equal(r1.icon, '✅');
  assert.equal(r1.status, 'hit1');
  assert.equal(r1.isFailure, false);

  for (const r of [2, 3, 4, 5]) {
    const res = classifyQueryRank(r);
    assert.equal(res.icon, '🟡');
    assert.equal(res.status, 'top5');
    assert.equal(res.isFailure, false);
  }

  for (const r of [0, 6, 10, -1, null]) {
    const res = classifyQueryRank(r);
    assert.equal(res.icon, '❌');
    assert.equal(res.status, 'miss');
    assert.equal(res.isFailure, true);
  }
});

test('benchmark: validación del JSON acepta resultados-ejemplo.json y rechaza esquemas inválidos', () => {
  const examplePath = path.join(__dirname, '../dev/resultados-ejemplo.json');
  const rawJson = JSON.parse(fs.readFileSync(examplePath, 'utf8'));

  const validRes = validateBenchmarkPayload(rawJson);
  assert.equal(validRes.valid, true);
  assert.equal(validRes.data.configuraciones.length, 10);

  assert.equal(validateBenchmarkPayload(null).valid, false);
  assert.equal(validateBenchmarkPayload({}).valid, false);
  assert.equal(
    validateBenchmarkPayload({
      generado_utc: '2026-11-06T00:00:00Z',
      base: { casos: 3562 },
      consultas_total: 90,
      k: 5,
      configuraciones: [{ nombre: 'mal', estado: 'ok', metricas: null }],
    }).valid,
    false
  );
});

test('benchmark: ningún módulo usa innerHTML y payloads XSS en nombres o consultas se asignan como textContent', () => {
  const doc = createFakeDocument();
  const tbodyRank = doc.createElement('tbody');
  const tbodyQueries = doc.createElement('tbody');
  const xssString = '<img src=x onerror=alert("xss")>';

  const maliciousConfig = {
    nombre: xssString,
    descripcion: '<script>alert(1)</script>',
    estado: 'ok',
    metricas: { hit1: 0.5, hit3: 0.7, hit5: 0.8, mrr10: 0.6, p50_ms: 20, p95_ms: 40 },
    consultas: [
      {
        n: 1,
        consulta: xssString,
        idioma: 'es',
        tipo: 'sintoma',
        esperado: xssString,
        rango: 0,
        top: [
          {
            fingerprint: xssString,
            error_code: 'ERR_XSS',
            tool: 'npm',
            rangos: { exacto: 1, lexico: 0, semantico: 0, reranker: 1 },
          },
        ],
      },
    ],
  };

  renderRankingTableBody(doc, tbodyRank, [maliciousConfig], 'hit3', 'desc');
  assert.equal(tbodyRank.findByTag('IMG').length, 0);
  assert.equal(tbodyRank.findByTag('SCRIPT').length, 0);

  renderQueriesDetailTableBody(doc, tbodyQueries, maliciousConfig, true);
  assert.equal(tbodyQueries.findByTag('IMG').length, 0);
  assert.equal(tbodyQueries.findByTag('SCRIPT').length, 0);
  const queryTexts = tbodyQueries.findByClass('query-text');
  assert.equal(queryTexts.length, 1);
  assert.equal(queryTexts[0].textContent, xssString);
});

/**
 * Construye un documento simulado con todos los nodos por ID que requiere `initApp`
 * para probar el flujo completo de B6-UI (capturas de pantalla y salud de visión).
 */
function createFakeAppDocument() {
  const doc = createFakeDocument();
  const byId = new Map();
  const listeners = new Map();

  const ids = [
    ['health-badge', 'div'],
    ['health-text', 'span'],
    ['health-meta', 'span'],
    ['search-form', 'form'],
    ['search-input', 'textarea'],
    ['k-select', 'select'],
    ['search-submit', 'button'],
    ['search-spinner', 'span'],
    ['search-submit-text', 'span'],
    ['vision-section', 'section'],
    ['vision-dropzone', 'div'],
    ['vision-file-input', 'input'],
    ['vision-upload-btn', 'button'],
    ['vision-disabled-note', 'p'],
    ['vision-preview-box', 'div'],
    ['vision-preview-img', 'img'],
    ['vision-preview-name', 'span'],
    ['vision-preview-size', 'span'],
    ['vision-remove-btn', 'button'],
    ['vision-reading-box', 'div'],
    ['vision-reading-status', 'span'],
    ['vision-elapsed', 'span'],
    ['vision-cancel-btn', 'button'],
    ['vision-progress', 'progress'],
    ['vision-feedback', 'div'],
    ['vision-feedback-text', 'span'],
    ['sr-announcer', 'div'],
    ['diagnostics-section', 'section'],
    ['diag-total-time', 'strong'],
    ['diag-channels', 'ul'],
    ['state-container', 'div'],
    ['state-title', 'h2'],
    ['state-message', 'p'],
    ['results-list', 'ol'],
  ];

  for (const [id, tag] of ids) {
    const el = new FakeElement(tag);
    el.id = id;
    el.value = '';
    el.focus = () => {};
    el.click = () => {};
    byId.set(id, el);
  }

  byId.get('vision-section').hidden = true;
  byId.get('vision-disabled-note').hidden = true;
  byId.get('vision-preview-box').hidden = true;
  byId.get('vision-reading-box').hidden = true;
  byId.get('vision-feedback').hidden = true;
  byId.get('k-select').value = '5';

  doc.getElementById = (id) => byId.get(id) || null;
  doc.querySelectorAll = () => [];
  doc.addEventListener = (evt, cb) => {
    const arr = listeners.get(evt) || [];
    arr.push(cb);
    listeners.set(evt, arr);
  };
  doc.listeners = listeners;
  return doc;
}

test('B6-UI: validación del archivo en el cliente verifica tipo (PNG, JPEG, WebP) y tamaño máximo (5 MB)', () => {
  assert.equal(validateImageFile({ type: 'image/png', size: 120 * 1024 }).valid, true);
  assert.equal(validateImageFile({ type: 'image/jpeg', size: 500 * 1024 }).valid, true);
  assert.equal(validateImageFile({ type: 'image/webp', size: MAX_IMAGE_BYTES }).valid, true);

  // Tipo no permitido
  const badType = validateImageFile({ type: 'image/gif', size: 1024 });
  assert.equal(badType.valid, false);
  assert.match(badType.error, /PNG, JPEG o WebP/i);

  const pdfType = validateImageFile({ type: 'application/pdf', size: 1024 });
  assert.equal(pdfType.valid, false);

  // Tamaño superior a 5 MB
  const tooBig = validateImageFile({ type: 'image/png', size: MAX_IMAGE_BYTES + 1 });
  assert.equal(tooBig.valid, false);
  assert.match(tooBig.error, /5 MB/);

  // Archivo vacío o nulo
  assert.equal(validateImageFile({ type: 'image/png', size: 0 }).valid, false);
  assert.equal(validateImageFile(null).valid, false);
});

test('B6-UI: vista previa usa data: (FileReader.readAsDataURL) y jamás usa esquemas no permitidos por CSP', async () => {
  const doc = createFakeAppDocument();
  let searchCalled = false;

  const app = initApp({
    doc,
    pollIntervalMs: 0,
    readFileAsDataUrl: async () => 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUA',
    fetchImpl: async (url) => {
      if (String(url).endsWith('/health')) {
        return {
          ok: true,
          status: 200,
          json: async () => ({
            estado: 'ok',
            base: { casos: 3562 },
            vision: { url: 'http://192.168.1.145:11434', modelo: 'qwen3-vl:4b', disponible: true },
          }),
        };
      }
      if (String(url).endsWith('/imagen/texto')) {
        return {
          ok: true,
          status: 200,
          json: async () => ({
            texto: 'npm ERR! code ERESOLVE',
            sin_error: false,
            modelo: 'qwen3-vl:4b',
            duracion_ms: 4200,
          }),
        };
      }
      if (String(url).endsWith('/search')) {
        searchCalled = true;
      }
      return { ok: true, status: 200, json: async () => ({ casos: [] }) };
    },
  });

  await app.refreshHealth();

  const fakePng = new Blob([new Uint8Array([137, 80, 78, 71])], { type: 'image/png' });
  Object.defineProperty(fakePng, 'name', { value: 'captura-npm.png' });

  await app.handleImageFile(fakePng);

  const previewImg = doc.getElementById('vision-preview-img');
  const src = previewImg.getAttribute('src');
  assert.ok(src && src.startsWith('data:image/png;base64,'), `Se esperaba data: URL pero se obtuvo: ${src}`);
  assert.equal(doc.getElementById('vision-preview-box').hidden, false);

  // El texto extraído llega al área de texto existente sin buscar automáticamente
  const textarea = doc.getElementById('search-input');
  assert.equal(textarea.value, 'npm ERR! code ERESOLVE');
  assert.equal(searchCalled, false, 'No debe ejecutar /search automáticamente tras leer la imagen');

  const feedback = doc.getElementById('vision-feedback');
  const feedbackText = doc.getElementById('vision-feedback-text');
  assert.equal(feedback.hidden, false);
  assert.equal(feedback.getAttribute('data-kind'), 'extracted');
  assert.equal(
    feedbackText.textContent,
    'Revisá el texto: el modelo puede confundir letras o números'
  );
});

test('B6-UI: sin_error muestra el mensaje esperado y los códigos 400, 413, 415, 503 y 504 se mapean correctamente', () => {
  const resNoErr = formatVisionResponse(200, {
    texto: '',
    sin_error: true,
    modelo: 'qwen3-vl:4b',
    duracion_ms: 9840.2,
  });
  assert.equal(resNoErr.kind, 'no-error');
  assert.equal(resNoErr.notice, 'No se encontró ningún error en la captura');

  const res400 = formatVisionResponse(400, { error: 'falta el archivo en el campo imagen' });
  assert.equal(res400.kind, 'error');
  assert.equal(res400.notice, 'falta el archivo en el campo imagen');

  const res413 = formatVisionResponse(413, { error: 'la imagen supera el límite de 5 MB' });
  assert.equal(res413.kind, 'error');
  assert.equal(res413.notice, 'la imagen supera el límite de 5 MB');

  const res415 = formatVisionResponse(415, { error: 'formato de imagen no soportado' });
  assert.equal(res415.kind, 'error');
  assert.equal(res415.notice, 'formato de imagen no soportado');

  const res503 = formatVisionResponse(503, { error: 'Ollama visión apagado' });
  assert.equal(res503.kind, 'error');
  assert.ok(res503.notice.includes('Ollama visión apagado'));
  assert.ok(
    res503.notice.includes(
      'La lectura de capturas no está disponible ahora; podés copiar el texto del error a mano'
    )
  );

  const res504 = formatVisionResponse(504, { error: 'tiempo de espera agotado en visión' });
  assert.equal(res504.kind, 'error');
  assert.equal(res504.notice, 'tiempo de espera agotado en visión');
});

test('B6-UI: /health sin el campo vision oculta la función, y con disponible: false la deshabilita con explicación', async () => {
  // 1. Pruebas unitarias puras con formatVisionHealth
  const noField = formatVisionHealth({ estado: 'ok', base: { casos: 3562 } });
  assert.equal(noField.visible, false);
  assert.equal(noField.available, false);

  const disabledField = formatVisionHealth({
    estado: 'ok',
    base: { casos: 3562 },
    vision: { url: 'http://192.168.1.145:11434', modelo: 'qwen3-vl:4b', disponible: false },
  });
  assert.equal(disabledField.visible, true);
  assert.equal(disabledField.available, false);
  assert.ok(disabledField.message.length > 0);

  const activeField = formatVisionHealth({
    estado: 'ok',
    base: { casos: 3562 },
    vision: { url: 'http://192.168.1.145:11434', modelo: 'qwen3-vl:4b', disponible: true },
  });
  assert.equal(activeField.visible, true);
  assert.equal(activeField.available, true);

  // 2. Prueba integrada en el DOM con initApp
  const doc = createFakeAppDocument();
  let currentHealthPayload = { estado: 'ok', base: { casos: 3562 } };

  const app = initApp({
    doc,
    pollIntervalMs: 0,
    fetchImpl: async () => ({
      ok: true,
      status: 200,
      json: async () => currentHealthPayload,
    }),
  });

  // Sin campo vision -> sección oculta
  await app.refreshHealth();
  assert.equal(doc.getElementById('vision-section').hidden, true);

  // Con vision.disponible: false -> sección visible pero controles deshabilitados y explicación visible
  currentHealthPayload = {
    estado: 'ok',
    base: { casos: 3562 },
    vision: { url: 'http://192.168.1.145:11434', modelo: 'qwen3-vl:4b', disponible: false },
  };
  await app.refreshHealth();
  assert.equal(doc.getElementById('vision-section').hidden, false);
  assert.equal(doc.getElementById('vision-upload-btn').disabled, true);
  assert.equal(doc.getElementById('vision-file-input').disabled, true);
  assert.equal(doc.getElementById('vision-disabled-note').hidden, false);
  assert.ok(doc.getElementById('vision-disabled-note').textContent.includes('deshabilitada'));
});

test('B6-UI: presionar Cancelar durante la lectura aborta la solicitud mediante AbortController', async () => {
  const doc = createFakeAppDocument();
  let capturedSignal = null;

  const app = initApp({
    doc,
    pollIntervalMs: 0,
    readFileAsDataUrl: async () => 'data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUA',
    fetchImpl: async (url, options = {}) => {
      if (String(url).endsWith('/health')) {
        return {
          ok: true,
          status: 200,
          json: async () => ({
            estado: 'ok',
            base: { casos: 3562 },
            vision: { url: 'http://192.168.1.145:11434', modelo: 'qwen3-vl:4b', disponible: true },
          }),
        };
      }
      if (String(url).endsWith('/imagen/texto')) {
        capturedSignal = options.signal;
        return new Promise((_resolve, reject) => {
          options.signal.addEventListener('abort', () => {
            const err = new Error('Aborted');
            err.name = 'AbortError';
            reject(err);
          });
        });
      }
      return { ok: true, status: 200, json: async () => ({}) };
    },
  });

  await app.refreshHealth();

  const fakePng = new Blob([new Uint8Array([137, 80, 78, 71])], { type: 'image/png' });
  const pendingPromise = app.handleImageFile(fakePng);

  // Dar paso al microtask donde se inicia fetch('/imagen/texto')
  await new Promise((r) => setTimeout(r, 15));
  assert.ok(capturedSignal, 'Debe pasar un AbortSignal a fetch');
  assert.equal(capturedSignal.aborted, false);
  assert.equal(doc.getElementById('vision-reading-box').hidden, false);

  // Simular click en el botón Cancelar
  const cancelBtn = doc.getElementById('vision-cancel-btn');
  const clickListeners = cancelBtn.listeners.get('click') || [];
  assert.ok(clickListeners.length > 0);
  clickListeners[0]();

  await pendingPromise;
  assert.equal(capturedSignal.aborted, true, 'El AbortSignal debe marcarse como abortado');
  assert.equal(doc.getElementById('vision-reading-box').hidden, true);
  assert.match(doc.getElementById('vision-feedback-text').textContent, /cancelada/i);
});

test('B6-UI: etiquetas SVG con nombres largos ajustan el margen izquierdo o recortan con «…» e incluyen <title> completo', () => {
  const doc = createFakeDocument();

  const longConfigs = [
    {
      nombre: 'stop_and_rerank+desc_es',
      estado: 'ok',
      metricas: { hit1: 0.72, hit3: 0.94, hit5: 0.95, mrr10: 0.82, p50_ms: 85, p95_ms: 140 },
      por_idioma: { es: { hit3: 0.96 }, en: { hit3: 0.91 } },
    },
    {
      nombre: 'bge_pesos_10_1_2+desc_es',
      estado: 'ok',
      metricas: { hit1: 0.76, hit3: 0.89, hit5: 0.92, mrr10: 0.82, p50_ms: 48, p95_ms: 88 },
      por_idioma: { es: { hit3: 0.91 }, en: { hit3: 0.87 } },
    },
    {
      nombre: 'configuracion_extremadamente_larga_con_mas_de_veintiocho_caracteres',
      estado: 'ok',
      metricas: { hit1: 0.5, hit3: 0.7, hit5: 0.8, mrr10: 0.6, p50_ms: 30, p95_ms: 60 },
      por_idioma: { es: { hit3: 0.7 }, en: { hit3: 0.7 } },
    },
  ];

  // 1. Nombres de 23-24 caracteres como stop_and_rerank+desc_es caben completos y amplían leftMargin > 220
  const fmt23 = formatSvgConfigLabel('stop_and_rerank+desc_es', 28);
  assert.equal(fmt23.truncated, false);
  assert.equal(fmt23.display, 'stop_and_rerank+desc_es');
  assert.equal(fmt23.full, 'stop_and_rerank+desc_es');

  const margin = computeSvgLeftMargin(longConfigs, 28);
  assert.ok(margin >= 230, `leftMargin debe ampliarse para etiquetas largas, fue: ${margin}`);

  // 2. Nombres que superan maxChars se recortan con «…» pero mantienen full intacto
  const fmtVeryLong = formatSvgConfigLabel(
    'configuracion_extremadamente_larga_con_mas_de_veintiocho_caracteres',
    28
  );
  assert.equal(fmtVeryLong.truncated, true);
  assert.ok(fmtVeryLong.display.endsWith('…'));
  assert.equal(
    fmtVeryLong.full,
    'configuracion_extremadamente_larga_con_mas_de_veintiocho_caracteres'
  );

  // 3. Las tres gráficas SVG incluyen <title> con el nombre completo dentro de cada .svg-config-label
  for (const builder of [buildGroupedHitsSvg, buildLanguageComparisonSvg, buildLatencySvg]) {
    const svg = builder(doc, longConfigs, { maxLabelChars: 28 });
    const labelEls = svg.findByClass('svg-config-label');
    assert.equal(labelEls.length, 3);

    for (const labelEl of labelEls) {
      const fullName = labelEl.getAttribute('data-full-name');
      const titles = labelEl.findByTag('TITLE');
      assert.equal(titles.length, 1, 'Cada etiqueta SVG debe tener un elemento <title> hijo');
      assert.equal(titles[0].textContent, fullName);
      const xCoord = Number(labelEl.getAttribute('x'));
      assert.ok(xCoord >= 220, `La coordenada x (${xCoord}) debe dejar espacio suficiente a la izquierda`);
    }
  }
});

function createMemoryStorage() {
  const map = new Map();
  return {
    getItem(key) {
      return map.has(String(key)) ? map.get(String(key)) : null;
    },
    setItem(key, val) {
      map.set(String(key), String(val));
    },
    removeItem(key) {
      map.delete(String(key));
    },
    map,
  };
}

test('B7-UI: sin feedback en /health (o con disponible: false), los botones de voto no se muestran', async () => {
  assert.equal(formatFeedbackHealth(null).available, false);
  assert.equal(formatFeedbackHealth({ estado: 'ok' }).available, false);
  assert.equal(
    formatFeedbackHealth({ estado: 'ok', feedback: { disponible: false } }).available,
    false
  );
  assert.equal(
    formatFeedbackHealth({ estado: 'ok', feedback: { disponible: true } }).available,
    true
  );

  const doc = createFakeAppDocument();
  let currentHealth = { estado: 'ok', base: { casos: 3562 } };

  const app = initApp({
    doc,
    pollIntervalMs: 0,
    fetchImpl: async (url) => {
      if (String(url).endsWith('/health')) {
        return {
          ok: true,
          status: 200,
          json: async () => currentHealth,
        };
      }
      if (String(url).endsWith('/search')) {
        return {
          ok: true,
          status: 200,
          json: async () => ({
            duracion_ms: 8.2,
            canales: {
              exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1 },
              lexico: { usado: true, resultados: 1, motivo: '', duracion_ms: 3 },
              semantico: { usado: true, resultados: 1, motivo: '', duracion_ms: 4 },
            },
            casos: [
              {
                id: 1,
                fingerprint: 'npm:ERESOLVE:react-18',
                tool: 'npm',
                error_code: 'ERESOLVE',
                mensaje: 'peer dependency conflict',
                rangos: { exacto: 1, lexico: 1, semantico: 1 },
                soluciones: [
                  {
                    id: 's123',
                    summary: 'Update peer dependency',
                    confirmations: 3,
                    failures: 1,
                    verified_by_runtime: true,
                  },
                ],
                fuentes: [],
              },
            ],
          }),
        };
      }
      return { ok: true, status: 200, json: async () => ({}) };
    },
  });

  // 1. Sin campo feedback en /health: no hay botones de voto
  await app.refreshHealth();
  doc.getElementById('search-input').value = 'npm ERR! ERESOLVE';
  await app.executeSearch();

  const resultsList = doc.getElementById('results-list');
  assert.equal(resultsList.findByClass('feedback-btn').length, 0);
  assert.equal(resultsList.findByClass('solution-feedback-row').length, 0);

  // 2. Con feedback.disponible: false: tampoco se muestran los botones
  currentHealth = {
    estado: 'ok',
    base: { casos: 3562 },
    feedback: { disponible: false },
  };
  await app.refreshHealth();
  await app.executeSearch();
  assert.equal(resultsList.findByClass('feedback-btn').length, 0);

  // 3. Con feedback.disponible: true: se muestran los dos botones y la nota de privacidad
  currentHealth = {
    estado: 'ok',
    base: { casos: 3562 },
    feedback: { disponible: true },
  };
  await app.refreshHealth();
  await app.executeSearch();
  const feedbackButtons = resultsList.findByClass('feedback-btn');
  assert.equal(feedbackButtons.length, 2);
  assert.equal(feedbackButtons[0].textContent, 'Sí, funcionó');
  assert.equal(feedbackButtons[1].textContent, 'No funcionó');
  const privacyNotes = resultsList.findByClass('solution-feedback-privacy');
  assert.equal(privacyNotes.length, 1);
  assert.equal(
    privacyNotes[0].textContent,
    'Tu voto es anónimo y solo ayuda a ordenar mejor las soluciones'
  );
});

test('B7-UI: al votar se envía { solucion_id, fingerprint, funciono }, se reemplazan los botones y se actualizan contadores', async () => {
  const doc = createFakeDocument();
  const storage = createMemoryStorage();
  const sentPayloads = [];
  const announcedMessages = [];

  let resolveVoteRequest;
  const solNode = buildSolutionItem(
    doc,
    {
      id: 's123',
      fingerprint: 'npm:ERESOLVE:react-18',
      summary: 'Run npm install --legacy-peer-deps',
      confirmations: 3,
      failures: 1,
      verified_by_runtime: true,
    },
    {
      isPrimary: true,
      feedbackEnabled: true,
      caseFingerprint: 'npm:ERESOLVE:react-18',
      storage,
      onAnnounce: (msg) => announcedMessages.push(msg),
      onVote: (payload) => {
        sentPayloads.push(payload);
        return new Promise((resolve) => {
          resolveVoteRequest = resolve;
        });
      },
    }
  );

  const buttons = solNode.findByClass('feedback-btn');
  assert.equal(buttons.length, 2);
  const yesBtn = buttons[0];
  const noBtn = buttons[1];

  // Verificar íconos SVG locales y nombres accesibles claros
  assert.equal(yesBtn.findByTag('SVG').length, 1);
  assert.equal(noBtn.findByTag('SVG').length, 1);
  assert.ok(yesBtn.getAttribute('aria-label').includes('Marcar que la solución funcionó'));

  // Simular click en "Sí, funcionó"
  const clickHandlers = yesBtn.listeners.get('click') || [];
  assert.equal(clickHandlers.length, 1);
  const votePromise = clickHandlers[0]();

  // Mientras se envía, ambos botones quedan deshabilitados
  assert.equal(yesBtn.disabled, true);
  assert.equal(noBtn.disabled, true);
  assert.deepEqual(sentPayloads, [
    {
      solucion_id: 's123',
      fingerprint: 'npm:ERESOLVE:react-18',
      funciono: true,
    },
  ]);

  // Resolver respuesta 200 del servidor
  resolveVoteRequest({
    status: 200,
    body: {
      solucion_id: 's123',
      confirmations: 4,
      failures: 1,
    },
  });
  await votePromise;

  // Los botones se ocultan y aparece "Gracias por tu respuesta"
  const controlsWrap = solNode.findByClass('solution-feedback-controls')[0];
  assert.equal(controlsWrap.hidden, true);

  const statusSpan = solNode.findByClass('solution-feedback-status')[0];
  assert.equal(statusSpan.hidden, false);
  assert.equal(statusSpan.textContent, 'Gracias por tu respuesta');

  // Los contadores se actualizan con los valores del servidor
  const confSpan = solNode.findByClass('sol-confirmations')[0];
  const failSpan = solNode.findByClass('sol-failures')[0];
  assert.equal(confSpan.textContent, 'Confirmaciones: 4');
  assert.equal(failSpan.textContent, 'Fallas: 1');

  // El voto quedó guardado en localStorage bajo castor.voto.s123 y anunciado por aria-live
  assert.equal(storage.getItem(`${VOTE_STORAGE_PREFIX}s123`), 'si');
  assert.ok(announcedMessages.includes('Gracias por tu respuesta'));
});

test('B7-UI: el voto guardado en localStorage (castor.voto.<solucion_id>) oculta los botones; si localStorage lanza excepción no rompe la interfaz', async () => {
  const doc = createFakeDocument();
  const storage = createMemoryStorage();

  // Guardar voto previo para s999
  saveStoredSolutionVote('s999', true, storage);
  assert.equal(storage.getItem('castor.voto.s999'), 'si');
  assert.equal(hasStoredSolutionVote('s999', storage), true);

  // Al construir la solución con voto ya registrado en localStorage, no debe crear el bloque de botones
  const solAlreadyVoted = buildSolutionItem(
    doc,
    {
      id: 's999',
      summary: 'Solución ya votada antes',
      confirmations: 10,
      failures: 0,
    },
    {
      isPrimary: true,
      feedbackEnabled: true,
      caseFingerprint: 'pg:28P01',
      storage,
      onVote: async () => ({ status: 200, body: { solucion_id: 's999', confirmations: 11, failures: 0 } }),
    }
  );
  assert.equal(solAlreadyVoted.findByClass('feedback-btn').length, 0);
  assert.equal(solAlreadyVoted.findByClass('solution-feedback-controls')[0].hidden, true);
  assert.equal(
    solAlreadyVoted.findByClass('solution-feedback-status')[0].textContent,
    'Gracias por tu respuesta'
  );

  // Simular un localStorage que lanza SecurityError en getItem y setItem
  const brokenStorage = {
    getItem() {
      throw new Error('SecurityError: localStorage disabled');
    },
    setItem() {
      throw new Error('QuotaExceededError / SecurityError');
    },
  };

  assert.equal(hasStoredSolutionVote('s500', brokenStorage), false);
  assert.equal(saveStoredSolutionVote('s500', false, brokenStorage), false);

  const solWithBrokenStorage = buildSolutionItem(
    doc,
    {
      id: 's500',
      summary: 'Solución cuando localStorage falla',
      confirmations: 2,
      failures: 1,
    },
    {
      isPrimary: true,
      feedbackEnabled: true,
      caseFingerprint: 'vite:parse',
      storage: brokenStorage,
      onVote: async () => ({
        status: 200,
        body: { solucion_id: 's500', confirmations: 2, failures: 2 },
      }),
    }
  );

  const btns = solWithBrokenStorage.findByClass('feedback-btn');
  assert.equal(btns.length, 2, 'Los botones siguen mostrándose aunque localStorage falle');

  // Votar "No funcionó" con brokenStorage no debe lanzar excepción
  const noClick = btns[1].listeners.get('click')[0];
  await noClick();

  const statusSpan = solWithBrokenStorage.findByClass('solution-feedback-status')[0];
  assert.equal(statusSpan.textContent, 'Gracias por tu respuesta');
  const failSpan = solWithBrokenStorage.findByClass('sol-failures')[0];
  assert.equal(failSpan.textContent, 'Fallas: 2');
});

test('B7-UI: con 409 se muestra «Ya votaste por esta solución» y se ocultan los botones; con 503 o 429 se muestra el error y los botones quedan activos', async () => {
  const doc = createFakeDocument();
  const storage = createMemoryStorage();
  let currentResponse = {
    status: 503,
    body: { error: 'el servidor no acepta votos ahora' },
  };

  const solNode = buildSolutionItem(
    doc,
    {
      id: 's777',
      summary: 'Verificar pg_hba.conf',
      confirmations: 8,
      failures: 1,
    },
    {
      isPrimary: true,
      feedbackEnabled: true,
      caseFingerprint: 'postgres:28P01',
      storage,
      onVote: async () => currentResponse,
    }
  );

  const [yesBtn, noBtn] = solNode.findByClass('feedback-btn');
  const controlsWrap = solNode.findByClass('solution-feedback-controls')[0];
  const statusSpan = solNode.findByClass('solution-feedback-status')[0];
  const errorEl = solNode.findByClass('feedback-error')[0];

  // 1. Error 503: muestra el mensaje del JSON y reactiva los botones
  await yesBtn.listeners.get('click')[0]();
  assert.equal(controlsWrap.hidden, false);
  assert.equal(yesBtn.disabled, false);
  assert.equal(noBtn.disabled, false);
  assert.equal(errorEl.hidden, false);
  assert.equal(errorEl.getAttribute('data-kind'), 'error');
  assert.equal(errorEl.textContent, 'el servidor no acepta votos ahora');
  assert.equal(storage.getItem('castor.voto.s777'), null);

  // 2. Error 429: muestra el mensaje del JSON y mantiene los botones activos
  currentResponse = {
    status: 429,
    body: { error: 'demasiados votos seguidos' },
  };
  await noBtn.listeners.get('click')[0]();
  assert.equal(controlsWrap.hidden, false);
  assert.equal(yesBtn.disabled, false);
  assert.equal(noBtn.disabled, false);
  assert.equal(errorEl.hidden, false);
  assert.equal(errorEl.getAttribute('data-kind'), 'error');
  assert.equal(errorEl.textContent, 'demasiados votos seguidos');

  // 3. Error 409: muestra «Ya votaste por esta solución», oculta los botones y recuerda en localStorage
  currentResponse = {
    status: 409,
    body: { error: 'voto duplicado' },
  };
  await yesBtn.listeners.get('click')[0]();
  assert.equal(controlsWrap.hidden, true);
  assert.equal(statusSpan.hidden, false);
  assert.equal(statusSpan.getAttribute('data-kind'), 'already-voted');
  assert.equal(statusSpan.textContent, 'Ya votaste por esta solución');
  assert.equal(storage.getItem('castor.voto.s777'), 'si');
});

test('B7-UI: ayuda.html no tiene código inline, style=, on...=, blob: ni URLs externas, y todas las anclas del índice existen', () => {
  const ayudaPath = path.join(__dirname, '../dist/ayuda.html');
  const html = fs.readFileSync(ayudaPath, 'utf8');

  // 1. Sin código inline, style=, manejadores on...=, blob: ni URLs http(s):// en atributos src/href
  assert.equal(/style\s*=/i.test(html), false, 'ayuda.html no debe tener atributos style=');
  assert.equal(/\bon[a-z]+\s*=/i.test(html), false, 'ayuda.html no debe tener atributos on...=');
  assert.equal(/blob:/i.test(html), false, 'ayuda.html no debe usar blob:');
  assert.equal(
    /(?:src|href)\s*=\s*["']https?:\/\//i.test(html),
    false,
    'ayuda.html no debe cargar ni enlazar recursos externos con http(s)://'
  );

  // 2. Verificar que ningún <script> tenga contenido inline
  const scriptMatches = [...html.matchAll(/<script\b[^>]*>([\s\S]*?)<\/script>/gi)];
  assert.ok(scriptMatches.length >= 1, 'ayuda.html debe enlazar su script local');
  for (const match of scriptMatches) {
    assert.equal(match[1].trim(), '', 'Ningún <script> en ayuda.html debe contener código inline');
  }

  // 3. Extraer todas las anclas href="#..." y verificar que exista id="..." en ayuda.html
  const anchorRefs = [...html.matchAll(/href\s*=\s*["']#([^"']+)["']/gi)].map((m) => m[1]);
  assert.ok(anchorRefs.length >= 8, `Se esperaban al menos 8 anclas en ayuda.html, se encontraron: ${anchorRefs.length}`);

  const idsInDocument = new Set(
    [...html.matchAll(/\bid\s*=\s*["']([^"']+)["']/gi)].map((m) => m[1])
  );

  for (const anchor of anchorRefs) {
    assert.ok(
      idsInDocument.has(anchor),
      `El ancla #${anchor} referenciada en ayuda.html no tiene un elemento con id="${anchor}"`
    );
  }
});




