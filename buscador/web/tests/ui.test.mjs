import test from 'node:test';
import assert from 'node:assert/strict';

import {
  validateHttpUrl,
  formatDurationMs,
  getActiveRankBadges,
  formatChannelDiagnostic,
  formatHealthStatus,
} from '../dist/format.js';

import {
  buildCaseCard,
  buildSourceItem,
  buildSolutionItem,
  renderDiagnosticsBar,
} from '../dist/dom.js';

/**
 * Implementación mínima de DOM (sin dependencias externas) para probar
 * de forma determinista el armado de nodos en Node.js con `node --test`.
 */
class FakeElement {
  constructor(tagName) {
    this.tagName = String(tagName).toUpperCase();
    this.className = '';
    this.textContent = '';
    this.attributes = new Map();
    this.children = [];
    this.listeners = new Map();
    this.hidden = false;
    this.disabled = false;
    this.type = '';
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

