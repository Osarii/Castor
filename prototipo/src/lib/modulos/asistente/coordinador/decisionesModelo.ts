import type { FasePrevista } from '$lib/servicios/vistaFases';

export const camposTecnicos = {
  lenguaje: 'Lenguaje',
  stack: 'Framework y stack',
  gestor: 'Gestor de paquetes',
  comando_correr: 'Comando para correr',
  test_command: 'Comando para probar',
} as const;
type Campo = keyof typeof camposTecnicos;
export type StackDetectado = Partial<Record<Campo, string>> & { archivos: string[] };
export type SkillDisponible = {
  id: string;
  nombre: string;
  descripcion: string;
  tipo: 'skills' | 'plugins';
  estado: 'instalada' | 'disponible' | 'inactiva';
};
export type Decisiones = Record<Campo, string> & {
  motivo: string;
  skills: (SkillDisponible & { motivo: string; elegida: boolean; fases: string[] })[];
  otras: { tema: string; eleccion: string; motivo: string }[];
};

const registro = (valor: unknown): Record<string, unknown> =>
  valor && typeof valor === 'object' && !Array.isArray(valor) ? valor as Record<string, unknown> : {};
const lista = (valor: unknown): unknown[] => Array.isArray(valor) ? valor : [];
const texto = (valor: unknown, max = 180) => typeof valor === 'string' ? valor.trim().replace(/\s+/g, ' ').slice(0, max) : '';
export const sinDecidir = 'Sin decidir';

export function leerDecisiones(valor: unknown, disponibles: SkillDisponible[], detectado?: StackDetectado, fases: FasePrevista[] = []) {
  const datos = registro(valor);
  const ids = new Set<string>();
  const descartadas = new Set<string>();
  const skills = lista(datos.skills).flatMap(valorSkill => {
    const dato = registro(valorSkill);
    const id = texto(dato.id, 240);
    const real = disponibles.find(s => s.id === id);
    if (!real) {
      descartadas.add(id || 'Sin identificador');
      return [];
    }
    if (ids.has(id)) return [];
    ids.add(id);
    return [{ ...real, motivo: texto(dato.motivo) || 'Sin motivo indicado.', elegida: true,
      fases: fases.filter(f => lista(dato.fases).includes(f.id)).map(f => f.id) }];
  });
  const campos = Object.fromEntries(Object.keys(camposTecnicos).map(k => {
    const campo = k as Campo;
    const propuesta = texto(datos[campo]);
    return [campo, detectado?.[campo] || propuesta || ''];
  })) as Record<Campo, string>;
  const decisiones: Decisiones = {
    ...campos,
    lenguaje: campos.lenguaje || sinDecidir,
    stack: campos.stack || sinDecidir,
    motivo: detectado?.archivos.length ? `Stack detectado en ${detectado.archivos.join(', ')}.` : texto(datos.motivo) || 'Sin motivo indicado.',
    skills,
    otras: lista(datos.otras).flatMap(valorOtra => {
      const dato = registro(valorOtra);
      const tema = texto(dato.tema, 60), eleccion = texto(dato.eleccion);
      return tema && eleccion ? [{ tema, eleccion, motivo: texto(dato.motivo) || 'Sin motivo indicado.' }] : [];
    }).slice(0, 8),
  };
  return { decisiones, aviso: descartadas.size ? `Se descartaron skills ajenas a la lista disponible (${[...descartadas].join(', ')}).` : '' };
}

const palabras = (s: string) => [...new Set(s.toLowerCase().normalize('NFD').replace(/\p{M}/gu, '').match(/[a-z0-9]{3,}/g) ?? [])];

export function terminosSkills(pedido: string, detectado?: StackDetectado): string[] {
  const tema = palabras(pedido);
  const ignorar = new Set(['para', 'con', 'una', 'los', 'las', 'del', 'que', 'por', 'como', 'desde', 'esta', 'este', 'crear', 'crea', 'proyecto']);
  return [...new Set([
    ...palabras([detectado?.lenguaje, detectado?.stack].join(' ')),
    ...tema.filter(t => !ignorar.has(t)),
  ])].slice(0, 8);
}

export function ordenarSkills(skills: SkillDisponible[], contexto: string): SkillDisponible[] {
  const terminos = palabras(contexto);
  return skills.map(skill => {
    const nombre = palabras(`${skill.id} ${skill.nombre}`);
    const descripcion = palabras(skill.descripcion);
    const relevancia = terminos.reduce((total, t) => total + (nombre.includes(t) ? 4 : descripcion.includes(t) ? 1 : 0), 0);
    return { skill, relevancia };
  }).sort((a, b) => b.relevancia - a.relevancia || Number(b.skill.estado === 'instalada') - Number(a.skill.estado === 'instalada'))
    .map(({ skill }) => skill);
}

// shortcut: manifiestos de raíz y Tauri, ampliar cuando se pueda seleccionar un paquete de un monorrepositorio.
export const manifiestosStack = ['package.json', 'Cargo.toml', 'src-tauri/Cargo.toml', 'pyproject.toml', 'requirements.txt', 'go.mod'];

export function detectarStack(archivos: Record<string, string>, rutas: string[]): StackDetectado | undefined {
  const existe = (ruta: string) => Object.hasOwn(archivos, ruta);
  const fuentes = manifiestosStack.filter(existe);
  if (!fuentes.length) return;
  const lenguajes: string[] = [], stack: string[] = [], gestores: string[] = [], correr: string[] = [], pruebas: string[] = [];
  if (existe('package.json')) {
    let paquete: Record<string, unknown> = {};
    try { paquete = registro(JSON.parse(archivos['package.json'])); } catch { /* El archivo sigue indicando un proyecto JavaScript. */ }
    const dependencias = { ...registro(paquete.dependencies), ...registro(paquete.devDependencies) };
    const scripts = registro(paquete.scripts);
    const esperaNode = !!registro(paquete.engines).node || Object.values(scripts).some(s => /\bnode /.test(texto(s)));
    const configurado = texto(paquete.packageManager).split('@')[0];
    const lock = [['bun.lock', 'bun'], ['bun.lockb', 'bun'], ['package-lock.json', 'npm'], ['npm-shrinkwrap.json', 'npm'], ['pnpm-lock.yaml', 'pnpm'], ['yarn.lock', 'yarn']]
      .find(([archivo]) => rutas.includes(archivo));
    const gestor = ['bun', 'npm', 'pnpm', 'yarn'].includes(configurado) ? configurado : lock?.[1];
    lenguajes.push(Object.hasOwn(dependencias, 'typescript') || rutas.includes('tsconfig.json') ? 'TypeScript' : 'JavaScript');
    const frameworks = [['@sveltejs/kit', 'SvelteKit'], ['svelte', 'Svelte'], ['next', 'Next.js'], ['react', 'React'], ['nuxt', 'Nuxt'], ['vue', 'Vue'], ['@angular/core', 'Angular'], ['astro', 'Astro'], ['express', 'Express'], ['fastify', 'Fastify'], ['@tauri-apps/api', 'Tauri'], ['vite', 'Vite']];
    const detectados = frameworks.filter(([dep]) => Object.hasOwn(dependencias, dep)).map(([, nombre]) => nombre);
    stack.push(...detectados);
    if (gestor === 'bun') stack.push('Bun');
    if (esperaNode || (gestor && gestor !== 'bun')) stack.push('Node.js');
    if (!stack.length) stack.push('JavaScript');
    if (gestor) {
      gestores.push(gestor);
      const inicio = ['dev', 'start', 'serve'].find(k => texto(scripts[k]));
      if (inicio) correr.push(`${gestor} run ${inicio}`);
      if (texto(scripts.test) && !texto(scripts.test).includes('no test specified')) pruebas.push(`${gestor} run test`);
      else if (gestor === 'bun') pruebas.push('bun test');
    }
  }
  const cargo = fuentes.find(r => r.endsWith('Cargo.toml'));
  if (cargo) {
    lenguajes.push('Rust'); gestores.push('Cargo');
    stack.push(/\btauri\s*=/.test(archivos[cargo]) || existe('src-tauri/Cargo.toml') ? 'Tauri' : 'Rust');
    const entrada = cargo === 'Cargo.toml' ? '' : '--manifest-path src-tauri/Cargo.toml ';
    if (rutas.includes('src/main.rs') || /^\s*\[\[bin\]\]/m.test(archivos[cargo])) correr.push(`cargo run ${entrada.trimEnd()}`.trim());
    pruebas.push(`cargo test ${entrada}--offline`);
  }
  if (existe('pyproject.toml') || existe('requirements.txt')) {
    lenguajes.push('Python');
    const config = `${archivos['pyproject.toml'] ?? ''}\n${archivos['requirements.txt'] ?? ''}`;
    const frameworks = ['Django', 'Flask', 'FastAPI'].filter(nombre => new RegExp(`\\b${nombre}\\b`, 'i').test(config));
    stack.push(...frameworks.length ? frameworks : ['Python']);
    gestores.push(rutas.includes('uv.lock') ? 'uv' : rutas.includes('poetry.lock') || config.includes('[tool.poetry]') ? 'Poetry' : 'pip');
    if (/\bpytest\b/.test(config) || rutas.includes('pytest.ini')) pruebas.push('python3 -m pytest');
  }
  if (existe('go.mod')) {
    lenguajes.push('Go'); stack.push('Go'); gestores.push('Go Modules'); pruebas.push('go test ./...');
    if (rutas.includes('main.go')) correr.push('go run .');
  }
  return { archivos: fuentes, lenguaje: lenguajes.join(' + '), stack: [...new Set(stack)].join(' + '),
    gestor: gestores.join(' + '), comando_correr: correr[0], test_command: pruebas[0] };
}

export function aplicarDecisiones(fases: FasePrevista[], decisiones: Decisiones): FasePrevista[] {
  const tecnica = (Object.entries(camposTecnicos) as [Campo, string][]).flatMap(([clave, nombre]) =>
    decisiones[clave]?.trim() ? [`${nombre}: ${decisiones[clave].trim()}`] : []).join(' · ');
  const otras = decisiones.otras.filter(o => o.eleccion.trim()).map(o => `${o.tema}: ${o.eleccion.trim()} (${o.motivo})`);
  return fases.map(fase => {
    const skills = decisiones.skills.filter(s => s.elegida && (!s.fases.length || s.fases.includes(fase.id)))
      .map(s => `${s.nombre} [${s.id}]: ${s.motivo}`);
    return { ...fase, detalle: `Stack: ${decisiones.stack.trim() || sinDecidir}. ${fase.detalle}`,
      objetivo: [fase.objetivo || fase.detalle, tecnica, ...otras, skills.length ? `Skills aprobadas para esta fase: ${skills.join(' · ')}` : ''].filter(Boolean).join('\n'),
      comando_pruebas: undefined };
  });
}

export function ajustarSkillsPorFase(decisiones: Decisiones, origen: string, destino: string, accion: 'unir' | 'partir') {
  for (const skill of decisiones.skills) {
    if (!skill.fases.includes(origen)) continue;
    const fases = accion === 'unir' ? skill.fases.map(id => id === origen ? destino : id) : [...skill.fases, destino];
    skill.fases = [...new Set(fases)];
  }
}

export function validarDecisionesAprobadas(decisiones: Decisiones, fases: FasePrevista[], implementador?: string) {
  for (const skill of decisiones.skills.filter(s => s.elegida)) {
    if (skill.estado !== 'instalada') throw new Error(`Prepara «${skill.nombre}» en la biblioteca o quítala del plan.`);
    if (skill.fases.length && !fases.some(f => skill.fases.includes(f.id))) {
      throw new Error(`Elige una fase para «${skill.nombre}» o quítala del plan.`);
    }
    if (skill.tipo === 'plugins' && fases.some(f => (!skill.fases.length || skill.fases.includes(f.id)) && (f.agente ?? implementador) !== 'claude')) {
      throw new Error(`Usa «${skill.nombre}» en fases con Claude o quítalo del plan.`);
    }
  }
  const comando = decisiones.test_command.trim();
  const pruebas = [
    /^(?:npm|pnpm|yarn) (?:run )?test$/,
    /^go test \.\/\.\.\.$/,
    /^(?:python3?|uv run python) -m pytest(?: -q)?(?: [\w./-]+)*$/,
    /^python3? -m unittest discover(?: -s tests)?(?: -t \.)?$/,
    /^make test$/,
    /^cargo test(?: --manifest-path src-tauri\/Cargo\.toml)?(?: --(?:offline|locked|frozen|workspace|all-targets|all-features|lib|bins|tests|doc)| [a-zA-Z0-9][a-zA-Z0-9_./-]*)*$/,
    /^bun(?: --bun)? (?:run )?test(?: --(?:timeout|bail|coverage|only|todo|test-name-pattern)| -t| [a-zA-Z0-9][a-zA-Z0-9_./-]*)*$/,
  ];
  if (comando && !pruebas.some(patron => patron.test(comando))) {
    throw new Error('Indica un comando directo de pruebas compatible, sin operadores de shell ni descargas.');
  }
}
