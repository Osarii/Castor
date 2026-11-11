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
 * Casos dispersos que abarcan 5 herramientas distintas para probar
 * consultas vagas y la botonera «¿Tu error es de alguna de estas herramientas?».
 */
export const MOCK_CASOS_DISPERSOS = [
  {
    id: 4001,
    fingerprint: 'docker:137:container-oom-killed',
    tool: 'docker',
    error_class: 'ResourceExhaustionError',
    error_code: 'EXIT_137',
    mensaje: 'Container killed with exit code 137: out of memory (OOMKilled)',
    ejemplo: 'docker run: container process exited with code 137 (OOMKilled). Out of memory in cgroup.',
    score: 0.18,
    rangos: { exacto: 0, lexico: 1, semantico: 1 },
    soluciones: [
      {
        id: 'sol-docker-oom',
        summary: 'Incrementá la memoria asignada al contenedor con el flag `--memory="2g"` o ajustá el límite en docker-compose.yml.',
        confirmations: 24,
        failures: 1,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 4002,
    fingerprint: 'nginx:502:bad-gateway-upstream-websocket',
    tool: 'nginx / websockets',
    error_class: 'BadGatewayError',
    error_code: 'HTTP_502',
    mensaje: '502 Bad Gateway: failed to connect to upstream WebSocket backend on 127.0.0.1:3000',
    ejemplo: '[error] 1421#0: *12 connect() failed (111: Connection refused) while connecting to upstream, request: "GET /ws"',
    score: 0.15,
    rangos: { exacto: 0, lexico: 2, semantico: 2 },
    soluciones: [
      {
        id: 'sol-nginx-502',
        summary: 'Verificá que el servicio backend esté escuchando en el puerto configurado y agregá las directivas `proxy_http_version 1.1;` y `proxy_set_header Upgrade $http_upgrade;`.',
        confirmations: 19,
        failures: 0,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 4003,
    fingerprint: 'postgres:28P01:password-authentication-failed',
    tool: 'PostgreSQL',
    error_class: 'InvalidAuthorizationSpecification',
    error_code: '28P01',
    mensaje: 'FATAL: password authentication failed for user "postgres" (SQLSTATE 28P01)',
    ejemplo: 'psql: error: connection to server at "localhost" (127.0.0.1), port 5432 failed: FATAL: password authentication failed',
    score: 0.12,
    rangos: { exacto: 0, lexico: 3, semantico: 3 },
    soluciones: [
      {
        id: 'sol-pg-auth',
        summary: 'Revisá la contraseña en tu archivo .env y el método de autenticación configurado en pg_hba.conf para conexiones locales.',
        confirmations: 31,
        failures: 2,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 4004,
    fingerprint: 'redis:WRONGTYPE:operation-against-wrong-kind',
    tool: 'redis',
    error_class: 'RedisCommandError',
    error_code: 'WRONGTYPE',
    mensaje: 'WRONGTYPE Operation against a key holding the wrong kind of value',
    ejemplo: '(error) WRONGTYPE Operation against a key holding the wrong kind of value when calling HSET on a string key',
    score: 0.09,
    rangos: { exacto: 0, lexico: 4, semantico: 4 },
    soluciones: [
      {
        id: 'sol-redis-wrongtype',
        summary: 'Usá `TYPE <clave>` en redis-cli para verificar el tipo de dato asignado antes de llamar al comando.',
        confirmations: 14,
        failures: 1,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 4005,
    fingerprint: 'nodejs:ERR_REQUIRE_ESM:must-use-import',
    tool: 'node.js',
    error_class: 'ModuleLoadError',
    error_code: 'ERR_REQUIRE_ESM',
    mensaje: 'Error [ERR_REQUIRE_ESM]: require() of ES Module not supported',
    ejemplo: 'Error [ERR_REQUIRE_ESM]: require() of ES Module /app/index.js from /app/server.js not supported.',
    score: 0.07,
    rangos: { exacto: 0, lexico: 5, semantico: 5 },
    soluciones: [
      {
        id: 'sol-node-esm',
        summary: 'Cambiá la llamada `require()` por `import` dinámico `await import(...)` o agregá `"type": "module"` en package.json.',
        confirmations: 42,
        failures: 3,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 4006,
    fingerprint: 'git:conflict:local-changes-overwritten',
    tool: 'git',
    error_class: 'WorkingTreeConflict',
    error_code: 'MERGE_CONFLICT',
    mensaje: 'error: Your local changes to the following files would be overwritten by merge',
    ejemplo: 'error: Your local changes to the following files would be overwritten by merge:\n  src/index.js\nPlease commit your changes or stash them before you merge.',
    score: 0.05,
    rangos: { exacto: 0, lexico: 6, semantico: 6 },
    soluciones: [
      {
        id: 'sol-git-stash',
        summary: 'Ejecutá `git stash` para guardar temporalmente tus cambios locales, hacé `git pull` y luego `git stash pop`.',
        confirmations: 38,
        failures: 0,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
];

/**
 * Casos específicos de una sola herramienta (Docker) para probar
 * búsquedas que no son vagas y donde los resultados no están dispersos.
 */
export const MOCK_CASOS_DOCKER = [
  {
    id: 5001,
    fingerprint: 'docker:137:oom-container',
    tool: 'docker',
    error_class: 'OOMKilled',
    error_code: 'EXIT_137',
    mensaje: 'docker run: container killed with exit code 137 (OOMKilled)',
    ejemplo: 'docker run: container process exited with code 137 (OOMKilled). Out of memory in cgroup.',
    score: 0.28,
    rangos: { exacto: 1, lexico: 1, semantico: 1 },
    soluciones: [
      {
        id: 'sol-docker-1',
        summary: 'Incrementá la memoria asignada al contenedor con `--memory="2g"` o en docker-compose.yml.',
        confirmations: 24,
        failures: 1,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 5002,
    fingerprint: 'docker:port:bind-failed-already-allocated',
    tool: 'docker',
    error_class: 'PortBindingError',
    error_code: 'PORT_ALLOC',
    mensaje: 'docker: Error response from daemon: Bind for 0.0.0.0:8080 failed: port is already allocated',
    ejemplo: 'docker: Error response from daemon: driver failed programming external connectivity on endpoint web (0.0.0.0:8080): Bind for 0.0.0.0:8080 failed: port is already allocated.',
    score: 0.22,
    rangos: { exacto: 0, lexico: 2, semantico: 2 },
    soluciones: [
      {
        id: 'sol-docker-2',
        summary: 'Buscá qué proceso está ocupando el puerto con `lsof -i :8080` y cerralo, o cambiá el puerto externo a `-p 8081:8080`.',
        confirmations: 18,
        failures: 0,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
  },
  {
    id: 5003,
    fingerprint: 'docker:daemon:cannot-connect-sock',
    tool: 'docker',
    error_class: 'DaemonConnectionError',
    error_code: 'DAEMON_DOWN',
    mensaje: 'Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?',
    ejemplo: 'Cannot connect to the Docker daemon at unix:///var/run/docker.sock. Is the docker daemon running?',
    score: 0.19,
    rangos: { exacto: 0, lexico: 3, semantico: 3 },
    soluciones: [
      {
        id: 'sol-docker-3',
        summary: 'Iniciá el servicio Docker Desktop o corré `sudo systemctl start docker` en Linux.',
        confirmations: 33,
        failures: 2,
        verified_by_runtime: true,
      },
    ],
    fuentes: [],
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
  const lowerText = String(texto || '').toLowerCase();

  if (lowerText.startsWith('docker:') || scenario === 'docker') {
    const list = MOCK_CASOS_DOCKER.slice(0, limit);
    return {
      status: 200,
      ok: true,
      body: {
        casos: list,
        duracion_ms: 15.2,
        canales: {
          exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.1 },
          lexico: { usado: true, resultados: 3, motivo: '', duracion_ms: 3.2 },
          semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 8.5 },
        },
      },
    };
  }

  if (
    scenario === 'vaga' ||
    scenario === 'especifica-dispersa' ||
    lowerText.includes('no funciona') ||
    lowerText.includes('la base no conecta') ||
    lowerText.includes('algo no está bien') ||
    lowerText.includes('algo no esta bien')
  ) {
    const list = MOCK_CASOS_DISPERSOS.slice(0, limit);
    return {
      status: 200,
      ok: true,
      body: {
        casos: list,
        duracion_ms: 22.4,
        canales: {
          exacto: { usado: false, resultados: 0, motivo: 'sin código exacto', duracion_ms: 0 },
          lexico: { usado: true, resultados: 6, motivo: '', duracion_ms: 4.5 },
          semantico: { usado: true, resultados: 6, motivo: '', duracion_ms: 14.1 },
        },
      },
    };
  }

  if (scenario === 'especifica' || lowerText.includes('docker no levanta')) {
    const list = MOCK_CASOS_DOCKER.slice(0, limit);
    return {
      status: 200,
      ok: true,
      body: {
        casos: list,
        duracion_ms: 12.1,
        canales: {
          exacto: { usado: true, resultados: 1, motivo: '', duracion_ms: 1.0 },
          lexico: { usado: true, resultados: 3, motivo: '', duracion_ms: 2.8 },
          semantico: { usado: true, resultados: 3, motivo: '', duracion_ms: 7.2 },
        },
      },
    };
  }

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


