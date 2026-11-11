/**
 * Módulo de detección de consultas vagas y normalización de herramientas
 * para el buscador técnico Castor (B8-UI).
 *
 * Funciones puras, sin dependencias externas ni llamadas de red.
 */

/**
 * Diccionario de herramientas técnicas conocidas y sus sinónimos/variantes.
 * Cubre más de 80 herramientas populares del desarrollo de software.
 */
export const CANONICAL_FAMILIES = {
  // Gestores de paquetes y entornos de ejecución
  npm: 'npm',
  pnpm: 'pnpm',
  yarn: 'Yarn',
  bun: 'Bun',
  node: 'Node.js',
  nodejs: 'Node.js',
  'node.js': 'Node.js',
  deno: 'Deno',

  // Lenguajes y compiladores
  typescript: 'TypeScript',
  ts: 'TypeScript',
  tsc: 'TypeScript',
  'type script': 'TypeScript',
  'type-script': 'TypeScript',
  javascript: 'JavaScript',
  js: 'JavaScript',
  'java script': 'JavaScript',
  'java-script': 'JavaScript',
  python: 'Python',
  python3: 'Python',
  pip: 'Python',
  pip3: 'Python',
  poetry: 'Python',
  uv: 'Python',
  go: 'Go',
  golang: 'Go',
  rust: 'Rust',
  rustc: 'Rust',
  cargo: 'Rust',
  java: 'Java',
  javac: 'Java',
  maven: 'Java',
  mvn: 'Java',
  gradle: 'Java',
  spring: 'Spring',
  'c++': 'C++',
  cpp: 'C++',
  gcc: 'GCC',
  clang: 'Clang',
  'c#': 'C#',
  csharp: 'C#',
  dotnet: '.NET',
  php: 'PHP',
  composer: 'PHP',
  ruby: 'Ruby',
  gem: 'Ruby',
  rubygems: 'Ruby',
  bundler: 'Ruby',
  'bundler-audit': 'Ruby',

  // Formatos y estándares
  json: 'JSON',
  'json-rpc': 'JSON',
  'json-schema': 'JSON',
  jwt: 'JWT',
  'json web token': 'JWT',

  // Frontend y frameworks
  react: 'React',
  next: 'Next.js',
  nextjs: 'Next.js',
  'next.js': 'Next.js',
  vite: 'Vite',
  vue: 'Vue',
  vuejs: 'Vue',
  'vue.js': 'Vue',
  angular: 'Angular',
  svelte: 'Svelte',
  sveltekit: 'Svelte',
  remix: 'Remix',
  astro: 'Astro',
  nuxt: 'Nuxt',
  nuxtjs: 'Nuxt',
  webpack: 'Webpack',
  rollup: 'Rollup',
  turbopack: 'Turbopack',
  esbuild: 'esbuild',
  babel: 'Babel',
  tailwind: 'Tailwind',
  tailwindcss: 'Tailwind',
  bootstrap: 'Bootstrap',

  // Bases de datos y ORMs
  postgres: 'PostgreSQL',
  postgresql: 'PostgreSQL',
  psql: 'PostgreSQL',
  mysql: 'MySQL',
  mariadb: 'MariaDB',
  sqlite: 'SQLite',
  sqlite3: 'SQLite',
  redis: 'Redis',
  mongodb: 'MongoDB',
  mongo: 'MongoDB',
  prisma: 'Prisma',
  drizzle: 'Drizzle',
  typeorm: 'TypeORM',
  sequelize: 'Sequelize',
  mongoose: 'Mongoose',
  supabase: 'Supabase',
  gotrue: 'Supabase',
  postgrest: 'Supabase',
  firebase: 'Firebase',

  // DevOps, contenedores y servidores
  docker: 'Docker',
  'docker-compose': 'Docker',
  'docker-cli': 'Docker',
  compose: 'Docker',
  podman: 'Podman',
  kubernetes: 'Kubernetes',
  k8s: 'Kubernetes',
  kubectl: 'Kubernetes',
  helm: 'Kubernetes',
  nginx: 'Nginx',
  apache: 'Apache',
  apache2: 'Apache',
  httpd: 'Apache',
  caddy: 'Caddy',
  traefik: 'Traefik',
  terraform: 'Terraform',
  terragrunt: 'Terraform',
  ansible: 'Ansible',

  // Cloud y mensajería
  google: 'Google Cloud',
  'google-cloud': 'Google Cloud',
  'google cloud': 'Google Cloud',
  gcloud: 'Google Cloud',
  gcp: 'Google Cloud',
  aws: 'AWS',
  azure: 'Azure',
  cloudflare: 'Cloudflare',
  vercel: 'Vercel',
  netlify: 'Netlify',
  kafka: 'Kafka',
  'apache-kafka': 'Kafka',
  rabbitmq: 'RabbitMQ',
  graphql: 'GraphQL',

  // Control de versiones y CI/CD
  git: 'Git',
  github: 'Git',
  'github-actions': 'GitHub Actions',
  'github actions': 'GitHub Actions',
  gitlab: 'GitLab',
  'gitlab-ci': 'GitLab',
  'gitlab ci': 'GitLab',
  bitbucket: 'Bitbucket',

  // Pruebas
  playwright: 'Playwright',
  cypress: 'Cypress',
  jest: 'Jest',
  vitest: 'Vitest',
  mocha: 'Mocha',
  pytest: 'Pytest',
};

/**
 * Lista corta y fija de palabras vacías (stopwords) en español e inglés.
 */
export const STOPWORDS = new Set([
  // Español
  'el', 'la', 'los', 'las', 'un', 'una', 'unos', 'unas',
  'de', 'del', 'a', 'al', 'en', 'con', 'por', 'para', 'sobre', 'sin', 'hacia',
  'y', 'e', 'ni', 'o', 'u', 'pero', 'mas', 'más', 'aunque', 'sino',
  'si', 'no', 'que', 'qué', 'como', 'cómo', 'cuando', 'cuándo', 'donde', 'dónde',
  'mi', 'mis', 'tu', 'tus', 'su', 'sus', 'nuestro', 'nuestra',
  'es', 'son', 'fue', 'fueron', 'era', 'eran', 'ser', 'estar', 'está', 'estan', 'están',
  'este', 'esta', 'estos', 'estas', 'esto', 'ese', 'esa', 'esos', 'esas', 'eso', 'aquel',
  'me', 'te', 'se', 'nos', 'le', 'les', 'lo',
  'hay', 'habia', 'había', 'hubo', 'algo', 'nada', 'todo', 'todos', 'toda', 'todas',
  'muy', 'bien', 'mal', 'hacer', 'hace', 'haciendo', 'porque', 'ya', 'tan',

  // Inglés
  'the', 'a', 'an',
  'of', 'in', 'to', 'for', 'with', 'on', 'at', 'by', 'from', 'about', 'into', 'over', 'after',
  'and', 'or', 'but', 'if', 'then', 'else', 'when', 'where', 'why', 'how', 'all', 'any', 'both',
  'not', 'no', 'nor', 'too', 'very',
  'is', 'are', 'was', 'were', 'be', 'been', 'being', 'have', 'has', 'had', 'do', 'does', 'did',
  'can', 'could', 'should', 'would', 'will', 'shall', 'may', 'might', 'must',
  'my', 'your', 'his', 'her', 'its', 'our', 'their',
  'i', 'you', 'he', 'she', 'it', 'we', 'they', 'them', 'us',
  'this', 'that', 'these', 'those', 'there', 'here',
]);

/**
 * Líneas o prefijos típicos de mensajes de error de terminal/consola.
 */
const ERROR_LINE_PATTERNS = [
  /\berror\s*:/i,
  /\bexception\b/i,
  /\btraceback\b/i,
  /\bFATAL\b/,
  /\bfatal\s*:/i,
  /\bnpm\s+err!/i,
  /\[vite\]/i,
  /\bpanic\s*:/i,
  /\bfailed\s*:/i,
  /\bwarning\s*:/i,
  /\bsqlstate\b/i,
  /\bexit\s+status\s+\d+/i,
  /\bexit\s+code\s+\d+/i,
  /\b(errno|errcode)\b/i,
];

/**
 * Patrones de códigos de error exactos (mayúsculas, dígitos, guiones bajos o sintaxis de tool).
 */
const ERROR_CODE_PATTERNS = [
  // ERR_... (Node, V8, etc.)
  /\bERR[A-Z0-9_]{2,60}\b/,
  // ERESOLVE, EADDRINUSE, ECONNREFUSED, ENOENT, ENOTFOUND, etc.
  /\bE[A-Z0-9_]{5,60}\b/,
  // Códigos estilo E0382 (Rust) o TS2307 (TypeScript)
  /\b(?:E|TS|CS|PY|GO|ORA|ORA-|PG-)[0-9]{3,8}\b/i,
  // Códigos SQLSTATE de 5 caracteres como 42P01, 28P01, 08006, 23505
  /\b[0-9]{2}[0-9A-Z]{3}\b/,
  // Códigos de salida como EXIT_137, SIGSEGV, SIGKILL
  /\b(?:EXIT_\d+|SIG[A-Z]{3,8})\b/,
  // HTTP status codes en contexto de error si vienen acompañados de HTTP / error
  /\b(?:HTTP|status)\s+[45]\d{2}\b/i,
];

/**
 * Cuenta las palabras útiles en un texto, ignorando signos y palabras vacías.
 *
 * @param {string} texto
 * @returns {string[]} Lista de palabras útiles en minúsculas
 */
export function contarPalabrasUtiles(texto) {
  if (typeof texto !== 'string') {
    return [];
  }
  const rawTokens = texto
    .toLowerCase()
    .replace(/[^\p{L}\p{N}+#_.-]+/gu, ' ')
    .split(/\s+/);

  const utiles = [];
  for (const raw of rawTokens) {
    const clean = raw.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, '');
    if (!clean || clean.length < 2) {
      continue;
    }
    if (!STOPWORDS.has(clean)) {
      utiles.push(clean);
    }
  }
  return utiles;
}

/**
 * Detecta si el texto nombra alguna de las herramientas conocidas o sus sinónimos.
 * Compara sin distinguir mayúsculas, respetando límites de palabras compuestas.
 *
 * @param {string} texto
 * @returns {string | null} Nombre canónico de la herramienta detectada o null si no hay
 */
export function detectarHerramienta(texto) {
  if (typeof texto !== 'string' || !texto.trim()) {
    return null;
  }
  const lower = texto.toLowerCase();

  // 1. Revisar herramientas compuestas primero (ej. 'google cloud', 'github actions', 'docker-compose')
  const multiWordTools = [
    'google cloud',
    'google-cloud',
    'github actions',
    'github-actions',
    'gitlab ci',
    'gitlab-ci',
    'java script',
    'java-script',
    'type script',
    'type-script',
    'docker-compose',
    'docker compose',
    'docker-cli',
    'apache-kafka',
    'apache kafka',
    'bundler-audit',
    'json web token',
    'json-rpc',
    'json-schema',
    'node.js',
    'vue.js',
    'next.js',
    'sqlite3',
    'c++',
    'c#',
  ];
  for (const multi of multiWordTools) {
    const escaped = multi.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const regex = new RegExp(`(?:^|[\\s.,;:()!?/\\-])${escaped}(?:$|[\\s.,;:()!?/\\-])`, 'i');
    if (regex.test(lower)) {
      const aliasKey = multi.replace(/\s+/g, ' ');
      return CANONICAL_FAMILIES[aliasKey] || aliasKey;
    }
  }

  // 2. Extraer palabras individuales y buscar en el mapa con el mismo límite de palabra que normalización
  const words = lower
    .replace(/[^\p{L}\p{N}+#_.-]+/gu, ' ')
    .split(/\s+/)
    .map((w) => w.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, ''))
    .filter(Boolean);

  for (const word of words) {
    const matched = coincidirFamiliaCanonica(word);
    if (matched) {
      return matched;
    }
  }

  return null;
}

/**
 * Detecta si el texto contiene un código o mensaje de error estructurado.
 *
 * @param {string} texto
 * @returns {boolean}
 */
export function detectarCodigoOMensajeError(texto) {
  if (typeof texto !== 'string' || !texto.trim()) {
    return false;
  }

  // Comprobar líneas típicas de error
  for (const pattern of ERROR_LINE_PATTERNS) {
    if (pattern.test(texto)) {
      return true;
    }
  }

  // Comprobar tokens de código de error exacto
  for (const pattern of ERROR_CODE_PATTERNS) {
    if (pattern.test(texto)) {
      return true;
    }
  }

  return false;
}

/**
 * Evalúa si una consulta es vaga.
 *
 * Una consulta es VAGA si y solo si se cumplen LAS TRES condiciones:
 * 1. Tiene MENOS de 8 palabras útiles.
 * 2. NO nombra ninguna herramienta conocida.
 * 3. NO trae un código ni un mensaje de error.
 *
 * @param {string} texto
 * @returns {{ vaga: boolean, motivos: string[] }}
 */
export function esConsultaVaga(texto) {
  if (typeof texto !== 'string' || !texto.trim()) {
    return {
      vaga: true,
      motivos: [
        'No mencionás la herramienta',
        'No hay un mensaje ni un código de error',
      ],
    };
  }

  const utiles = contarPalabrasUtiles(texto);
  const tienePocasPalabras = utiles.length < 8;

  const herramienta = detectarHerramienta(texto);
  const noTieneHerramienta = !herramienta;

  const tieneCodigoOMensaje = detectarCodigoOMensajeError(texto);
  const noTieneCodigoOMensaje = !tieneCodigoOMensaje;

  const esVaga = tienePocasPalabras && noTieneHerramienta && noTieneCodigoOMensaje;

  const motivos = [];
  if (noTieneHerramienta) {
    motivos.push('No mencionás la herramienta');
  }
  if (noTieneCodigoOMensaje) {
    motivos.push('No hay un mensaje ni un código de error');
  }

  return {
    vaga: esVaga,
    motivos,
  };
}

/**
 * Busca si un texto o token coincide con alguna familia canónica por prefijo,
 * exigiendo límite de palabra ('-', '_', '.', '/', ':', espacio o fin de texto)
 * y quedándose con la clave más larga coincidente.
 *
 * @param {string} token
 * @returns {string | null}
 */
export function coincidirFamiliaCanonica(token) {
  if (typeof token !== 'string' || !token) {
    return null;
  }
  const lower = token.toLowerCase();
  let bestMatch = null;
  let maxKeyLen = 0;

  for (const [key, canonical] of Object.entries(CANONICAL_FAMILIES)) {
    if (lower.startsWith(key)) {
      const isBoundary =
        lower.length === key.length ||
        /[-_./:\s]/.test(lower.charAt(key.length));

      if (isBoundary && key.length > maxKeyLen) {
        maxKeyLen = key.length;
        bestMatch = canonical;
      }
    }
  }

  return bestMatch;
}

/**
 * Normaliza el campo `tool` de un caso a su familia canónica.
 * Compara con las herramientas conocidas respetando límites de palabra
 * (`-`, `_`, `.`, `/`, `:`, espacio o fin de texto) y selecciona la clave más larga.
 *
 * @param {unknown} rawTool
 * @returns {string} Familia normalizada (por ej. 'Docker', 'Google Cloud', 'PostgreSQL', 'Ruby')
 */
export function normalizarFamiliaHerramienta(rawTool) {
  if (typeof rawTool !== 'string') {
    return 'General';
  }
  const trimmed = rawTool.trim();
  if (!trimmed) {
    return 'General';
  }

  const match = coincidirFamiliaCanonica(trimmed);
  if (match) {
    return match;
  }

  // Capitalización por defecto si no está en la tabla
  const firstWord = trimmed.split(/[\/\s]+/)[0];
  if (!firstWord) {
    return 'General';
  }
  return firstWord.charAt(0).toUpperCase() + firstWord.slice(1);
}

/**
 * Extrae las familias de herramientas de todos los casos devueltos por la búsqueda,
 * ordenadas por frecuencia descendente.
 *
 * @param {Array<any>} casos Lista completa de casos devueltos (idealmente K=20)
 * @param {number} [limit=6] Máximo número de familias a retornar
 * @returns {string[]} Lista de nombres de familias ordenadas
 */
export function extraerFamiliasHerramientas(casos, limit = 6) {
  if (!Array.isArray(casos) || casos.length === 0) {
    return [];
  }

  const counts = new Map();
  for (const caso of casos) {
    const rawTool = caso && caso.tool;
    const family = normalizarFamiliaHerramienta(rawTool);
    if (!family || family === 'General') {
      continue;
    }
    counts.set(family, (counts.get(family) || 0) + 1);
  }

  const sorted = [...counts.entries()].sort((a, b) => {
    // Frecuencia descendente
    if (b[1] !== a[1]) {
      return b[1] - a[1];
    }
    // Desempate alfabético
    return a[0].localeCompare(b[0]);
  });

  const max = Math.max(1, Number(limit) || 6);
  return sorted.slice(0, max).map((entry) => entry[0]);
}

/**
 * Determina si se deben mostrar los botones «¿Tu error es de…?» para una búsqueda.
 *
 * Se muestran si:
 * - La consulta fue vaga (`esVaga === true`)
 *   Ó
 * - Entre los primeros 5 resultados hay 3 o más herramientas/familias distintas (sin contar General).
 *
 * @param {{
 *   esVaga?: boolean,
 *   casosPrimeros5?: Array<any>
 * }} params
 * @returns {boolean}
 */
export function debeMostrarSelectorHerramientas({ esVaga = false, casosPrimeros5 = [] } = {}) {
  if (esVaga === true) {
    return true;
  }

  if (!Array.isArray(casosPrimeros5) || casosPrimeros5.length === 0) {
    return false;
  }

  const top5 = casosPrimeros5.slice(0, 5);
  const families = new Set();
  for (const caso of top5) {
    const fam = normalizarFamiliaHerramienta(caso && caso.tool);
    if (fam && fam !== 'General') {
      families.add(fam);
    }
  }

  return families.size >= 3;
}

/**
 * Determina el motivo por el cual debe mostrarse el aviso explicativo sobre los resultados.
 *
 * Devuelve:
 * - null: si no debe mostrarse el aviso (por ej. si hay filtro activo, o si no es vaga ni dispersa).
 * - 'vaga': si la consulta es vaga por texto pero los resultados no están dispersos (< 3 familias en top 5).
 * - 'dispersa': si la consulta no es vaga, pero los resultados están dispersos (>= 3 familias en top 5, sin contar General).
 * - 'ambas': si la consulta es vaga y además los resultados están dispersos.
 *
 * @param {{
 *   vaga?: boolean,
 *   casosPrimeros5?: Array<any>,
 *   filtroActivo?: boolean
 * }} [params]
 * @returns {'vaga' | 'dispersa' | 'ambas' | null}
 */
export function motivoDelAviso({ vaga = false, casosPrimeros5 = [], filtroActivo = false } = {}) {
  // Con un filtro de familia activo, el usuario ya especificó la herramienta; no se muestra aviso.
  if (filtroActivo) {
    return null;
  }

  const esVaga = Boolean(vaga);

  let esDispersa = false;
  if (Array.isArray(casosPrimeros5) && casosPrimeros5.length > 0) {
    const top5 = casosPrimeros5.slice(0, 5);
    const families = new Set();
    for (const caso of top5) {
      const fam = normalizarFamiliaHerramienta(caso && caso.tool);
      if (fam && fam !== 'General') {
        families.add(fam);
      }
    }
    esDispersa = families.size >= 3;
  }

  if (esVaga && esDispersa) {
    return 'ambas';
  }
  if (esVaga) {
    return 'vaga';
  }
  if (esDispersa) {
    return 'dispersa';
  }
  return null;
}

