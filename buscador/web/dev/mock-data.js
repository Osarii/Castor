/**
 * Datos simulados realistas para probar la interfaz de Castor sin servidor Go.
 * Incluye casos con múltiples soluciones, canales híbridos, intento XSS en texto
 * y URL maliciosa (`javascript:`) para comprobar visualmente la sanitización.
 */

export const MOCK_HEALTH_STATES = {
  ok: {
    estado: 'ok',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: true,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 8.4,
    },
    vision: {
      url: 'http://192.168.1.145:11434',
      modelo: 'qwen3-vl:4b',
      disponible: true,
    },
    feedback: {
      disponible: true,
    },
  },
  'feedback-off': {
    estado: 'ok',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: true,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 8.4,
    },
    vision: {
      url: 'http://192.168.1.145:11434',
      modelo: 'qwen3-vl:4b',
      disponible: true,
    },
    feedback: {
      disponible: false,
    },
  },
  'sin-feedback': {
    estado: 'ok',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: true,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 8.4,
    },
    vision: {
      url: 'http://192.168.1.145:11434',
      modelo: 'qwen3-vl:4b',
      disponible: true,
    },
  },
  'vision-off': {
    estado: 'ok',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: true,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 8.4,
    },
    vision: {
      url: 'http://192.168.1.145:11434',
      modelo: 'qwen3-vl:4b',
      disponible: false,
    },
    feedback: {
      disponible: true,
    },
  },
  'sin-vision': {
    estado: 'ok',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: true,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 8.4,
    },
    feedback: {
      disponible: true,
    },
  },
  degradado: {
    estado: 'degradado',
    base: {
      casos: 3562,
      vectores: 3562,
      cobertura: 100.0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: false,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 0,
    },
    vision: {
      url: 'http://192.168.1.145:11434',
      modelo: 'qwen3-vl:4b',
      disponible: true,
    },
    feedback: {
      disponible: true,
    },
  },
  error: {
    estado: 'error',
    base: {
      casos: 0,
      vectores: 0,
      cobertura: 0,
      modelo: 'bge-m3',
    },
    ollama: {
      disponible: false,
      url: 'http://127.0.0.1:11434',
      latencia_ms: 0,
    },
  },
};

/**
 * Construye una respuesta simulada para POST /imagen/texto según el escenario elegido.
 *
 * @param {'ok' | 'sin_error' | '413' | '415' | '503' | '504'} scenario
 * @param {string} [fileName='']
 * @returns {{ delayMs: number, status: number, ok: boolean, body: Record<string, any> }}
 */
export function buildMockImageResponse(scenario = 'ok', fileName = '') {
  const lowerName = String(fileName || '').toLowerCase();

  if (scenario === 'sin_error') {
    return {
      delayMs: 1200,
      status: 200,
      ok: true,
      body: {
        texto: '',
        sin_error: true,
        modelo: 'qwen3-vl:4b',
        duracion_ms: 9840.2,
      },
    };
  }

  if (scenario === '413') {
    return {
      delayMs: 250,
      status: 413,
      ok: false,
      body: {
        error: 'la imagen supera el tamaño máximo de 5 MB',
      },
    };
  }

  if (scenario === '415') {
    return {
      delayMs: 250,
      status: 415,
      ok: false,
      body: {
        error: 'formato de imagen no soportado (usa PNG, JPEG o WebP)',
      },
    };
  }

  if (scenario === '503') {
    return {
      delayMs: 300,
      status: 503,
      ok: false,
      body: {
        error: 'servicio de visión local no disponible (connection refused)',
      },
    };
  }

  if (scenario === '504') {
    return {
      delayMs: 4000,
      status: 504,
      ok: false,
      body: {
        error: 'tiempo de espera agotado al leer la captura en el modelo de visión',
      },
    };
  }

  const isCors = lowerName.includes('cors');
  const extractedText = isCors
    ? "Access to fetch at 'https://api.castor.local/v1/search' from origin 'http://localhost:5173' has been blocked by CORS policy: No 'Access-Control-Allow-Origin' header is present on the requested resource."
    : 'npm ERR! code ERESOLVE\nnpm ERR! ERESOLVE could not resolve\nnpm ERR! Peer react@"^16.8.0 || ^17.0.0" from @material-ui/core@4.12.4';

  return {
    delayMs: 4000,
    status: 200,
    ok: true,
    body: {
      texto: extractedText,
      sin_error: false,
      modelo: 'qwen3-vl:4b',
      duracion_ms: 11370.5,
    },
  };
}

export const MOCK_CASOS = [
  {
    id: 1042,
    fingerprint: 'npm:ERESOLVE:peer-dependency-conflict-react-18',
    tool: 'npm',
    error_class: 'DependencyResolutionError',
    error_code: 'ERESOLVE',
    mensaje: 'npm ERR! code ERESOLVE unable to resolve dependency tree when installing packages with conflicting peerDependencies',
    ejemplo: `npm ERR! code ERESOLVE
npm ERR! ERESOLVE unable to resolve dependency tree
npm ERR!
npm ERR! While resolving: frontend-app@0.1.0
npm ERR! Found: react@18.3.1
npm ERR! node_modules/react
npm ERR!   react@"^18.3.1" from the root project
npm ERR!
npm ERR! Could not resolve dependency:
npm ERR! peer react@"^17.0.0" from legacy-chart-component@2.4.0`,
    score: 0.2098,
    rangos: {
      exacto: 1,
      lexico: 1,
      semantico: 2,
    },
    soluciones: [
      {
        rid: 501,
        id: 'sol-npm-eresolve-1',
        fingerprint: 'npm:ERESOLVE:peer-dependency-conflict-react-18',
        summary: 'Update the conflicting package to a version compatible with React 18, or explicitly declare an override in package.json under the "overrides" field so npm forces the root React version across sub-dependencies.',
        confirmations: 48,
        failures: 2,
        verified_by_runtime: true,
      },
      {
        rid: 502,
        id: 'sol-npm-eresolve-2',
        fingerprint: 'npm:ERESOLVE:peer-dependency-conflict-react-18',
        summary: 'Run `npm install --legacy-peer-deps` as a temporary workaround in CI environments where upgrading the upstream peer dependency is blocked.',
        confirmations: 19,
        failures: 4,
        verified_by_runtime: true,
      },
      {
        rid: 503,
        id: 'sol-npm-eresolve-3',
        fingerprint: 'npm:ERESOLVE:peer-dependency-conflict-react-18',
        summary: 'Clear node_modules and package-lock.json before regenerating lockfile with npm v10+.',
        confirmations: 6,
        failures: 5,
        verified_by_runtime: false,
      },
    ],
    fuentes: [
      {
        url: 'https://docs.npmjs.com/cli/v10/using-npm/config#legacy-peer-deps',
        title: 'npm Docs · legacy-peer-deps configuration',
        excerpt: 'Causes npm to restore the peerDependency resolution behavior from npm v4 through v6.',
        verified: true,
      },
      {
        url: 'https://nodejs.org/en/learn/getting-started/an-introduction-to-the-npm-package-manager',
        title: 'Node.js Documentation · Package Manager',
        excerpt: 'Managing dependency trees and resolving peer dependency mismatches.',
        verified: false,
      },
    ],
  },
  {
    id: 2189,
    fingerprint: 'postgres:28P01:password-authentication-failed',
    tool: 'postgres',
    error_class: 'InvalidAuthorizationSpecification',
    error_code: '28P01',
    mensaje: 'FATAL: password authentication failed for user "postgres" (SQLSTATE 28P01)',
    ejemplo: `psql: error: connection to server at "localhost" (127.0.0.1), port 5432 failed:
FATAL:  password authentication failed for user "postgres"
connection to server at "localhost" (127.0.0.1), port 5432 failed:
fe_sendauth: no password supplied`,
    score: 0.0476,
    rangos: {
      exacto: 0,
      lexico: 2,
      semantico: 1,
    },
    soluciones: [
      {
        rid: 812,
        id: 'sol-pg-28p01-1',
        fingerprint: 'postgres:28P01:password-authentication-failed',
        summary: 'Verify DATABASE_URL credentials in .env and check pg_hba.conf authentication method (scram-sha-256 vs md5 vs trust) for local loopback connections (127.0.0.1/32). Reload PostgreSQL configuration with SELECT pg_reload_conf();',
        confirmations: 34,
        failures: 1,
        verified_by_runtime: true,
      },
    ],
    fuentes: [
      {
        url: 'https://www.postgresql.org/docs/current/auth-pg-hba-conf.html',
        title: 'PostgreSQL Documentation · 21.1. The pg_hba.conf File',
        excerpt: 'Client authentication is controlled by a configuration file, which traditionally is named pg_hba.conf.',
        verified: true,
      },
    ],
  },
  {
    id: 3091,
    fingerprint: 'vite:jsx:untrusted-markup-injection-test',
    tool: 'vite',
    error_class: 'SyntaxError',
    error_code: 'VITE_PARSE_ERR',
    mensaje: 'Failed to parse source for import analysis because the content contains <img src=x onerror=alert(1)> invalid JSX token',
    ejemplo: `[vite] Internal server error: Failed to parse source for import analysis:
  Plugin: vite:import-analysis
  File: /src/components/Navbar.jsx:11:4
  10 |  return (
  11 |    <div className="nav"><script>alert("xss")</script></div>
     |                         ^`,
    score: 0.0156,
    rangos: {
      exacto: 0,
      lexico: 0,
      semantico: 3,
    },
    soluciones: [
      {
        rid: 990,
        id: 'sol-vite-parse-1',
        fingerprint: 'vite:jsx:untrusted-markup-injection-test',
        summary: 'Rename files containing JSX syntax from .js to .jsx or configure esbuild loader in vite.config.js. Escape literal angle brackets in text nodes.',
        confirmations: 15,
        failures: 0,
        verified_by_runtime: false,
      },
    ],
    fuentes: [
      {
        url: 'https://vitejs.dev/guide/features.html#jsx',
        title: 'Vite Guide · JSX Support',
        excerpt: '.jsx and .tsx files are also supported out of the box via esbuild.',
        verified: true,
      },
      {
        url: 'javascript:alert(1)',
        title: 'Fuente no confiable con esquema javascript bloqueado',
        excerpt: 'Este ítem comprueba que las URLs con esquema javascript: nunca generan un elemento <a>.',
        verified: false,
      },
    ],
  },
];

/**
 * Construye una respuesta de búsqueda simulada según el modo seleccionado.
 *
 * @param {string} texto
 * @param {number} k
 * @param {'normal' | 'degradado' | 'empty' | 'api-error' | 'network-error'} scenario
 */
export function buildMockSearchResponse(texto, k, scenario = 'normal') {
  if (scenario === 'network-error') {
    throw new TypeError('Failed to fetch');
  }

  if (scenario === 'api-error') {
    return {
      status: 400,
      ok: false,
      body: {
        error: 'consulta inválida: debe tener entre 1 y 2000 caracteres',
      },
    };
  }

  if (scenario === 'empty' || texto.toLowerCase().includes('sin_resultados')) {
    return {
      status: 200,
      ok: true,
      body: {
        casos: [],
        duracion_ms: 11.8,
        canales: {
          exacto: { usado: true, resultados: 0, motivo: '', duracion_ms: 1.2 },
          lexico: { usado: true, resultados: 0, motivo: '', duracion_ms: 3.4 },
          semantico: { usado: true, resultados: 0, motivo: '', duracion_ms: 7.2 },
        },
      },
    };
  }

  const limit = Math.max(1, Math.min(20, Number(k) || 5));
  const filtered = MOCK_CASOS.slice(0, limit);

  if (scenario === 'reranker-ok') {
    return {
      status: 200,
      ok: true,
      body: {
        casos: filtered.map((c, idx) => ({
          ...c,
          rangos: { ...c.rangos, reranker: idx + 1 },
        })),
        duracion_ms: 42.1,
        canales: {
          exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.5 },
          lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 4.1 },
          semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 13.0 },
          reranker: { usado: true, resultados: 3, motivo: '', duracion_ms: 23.5 },
        },
      },
    };
  }

  if (scenario === 'reranker-down') {
    return {
      status: 200,
      ok: true,
      body: {
        casos: filtered.map((c) => ({
          ...c,
          rangos: { ...c.rangos, reranker: 0 },
        })),
        duracion_ms: 21.8,
        canales: {
          exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.5 },
          lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 4.1 },
          semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 13.0 },
          reranker: { usado: false, resultados: 0, motivo: 'timeout', duracion_ms: 3.2 },
        },
      },
    };
  }

  if (scenario === 'degradado') {
    return {
      status: 200,
      ok: true,
      body: {
        casos: filtered.map((c) => ({
          ...c,
          rangos: { ...c.rangos, semantico: 0 },
        })),
        duracion_ms: 6.4,
        canales: {
          exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.9 },
          lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 4.5 },
          semantico: { usado: false, resultados: 0, motivo: 'timeout', duracion_ms: 0 },
        },
      },
    };
  }

  return {
    status: 200,
    ok: true,
    body: {
      casos: filtered,
      duracion_ms: 18.6,
      canales: {
        exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.5 },
        lexico: { usado: true, resultados: 2, motivo: '', duracion_ms: 4.1 },
        semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 13.0 },
      },
    },
  };
}

/**
 * Construye una respuesta simulada para POST /feedback según el escenario elegido.
 *
 * @param {{ solucion_id?: string, fingerprint?: string, funciono?: boolean }} payload
 * @param {'200' | '400' | '404' | '409' | '429' | '503'} [scenario='200']
 * @returns {{ status: number, ok: boolean, body: Record<string, any> }}
 */
export function buildMockFeedbackResponse(payload = {}, scenario = '200') {
  const solucionId = String(payload.solucion_id || '').trim();
  const fingerprint = String(payload.fingerprint || '').trim();

  if (
    scenario === '400' ||
    !solucionId ||
    !fingerprint ||
    typeof payload.funciono !== 'boolean'
  ) {
    return {
      status: 400,
      ok: false,
      body: {
        error: 'solicitud inválida: faltan campos obligatorios (solucion_id, fingerprint, funciono)',
      },
    };
  }

  if (scenario === '404') {
    return {
      status: 404,
      ok: false,
      body: {
        error: 'la solución indicada no existe en la base de casos',
      },
    };
  }

  if (scenario === '409') {
    return {
      status: 409,
      ok: false,
      body: {
        error: 'Ya votaste por esta solución desde este navegador',
      },
    };
  }

  if (scenario === '429') {
    return {
      status: 429,
      ok: false,
      body: {
        error: 'demasiados votos seguidos; esperá unos segundos antes de volver a intentar',
      },
    };
  }

  if (scenario === '503') {
    return {
      status: 503,
      ok: false,
      body: {
        error: 'el servidor no acepta votos ahora',
      },
    };
  }

  // Buscar contadores actuales en MOCK_CASOS para sumarle 1 según funciono
  let baseConfirmations = 0;
  let baseFailures = 0;

  for (const caso of MOCK_CASOS) {
    if (!Array.isArray(caso.soluciones)) {
      continue;
    }
    const found = caso.soluciones.find((s) => s.id === solucionId);
    if (found) {
      baseConfirmations = Number(found.confirmations) || 0;
      baseFailures = Number(found.failures) || 0;
      break;
    }
  }

  const confirmations = payload.funciono ? baseConfirmations + 1 : baseConfirmations;
  const failures = payload.funciono ? baseFailures : baseFailures + 1;

  return {
    status: 200,
    ok: true,
    body: {
      solucion_id: solucionId,
      confirmations,
      failures,
    },
  };
}


