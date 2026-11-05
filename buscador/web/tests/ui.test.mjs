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
} from '../dist/format.js';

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
} from '../dev/benchmark-logic.js';

import {
  renderRankingTableBody,
  buildGroupedHitsSvg,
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
    return this._textContent;
  }

  set textContent(val) {
    this._textContent = String(val ?? '');
    if (this._textContent === '') {
      this.children = [];
    }
  }

  setAttribute(name, value) {
    this.attributes.set(String(name), String(value));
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


