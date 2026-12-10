import type { FasePrevista } from '$lib/servicios/vistaFases';

export type TipoOrigen = 'github' | 'carpeta';
export type Origen = { tipo: TipoOrigen; valor: string };
export type Destino = 'predeterminado' | 'existente' | 'alterno';
export type AgenteAnalisis = 'codex' | 'claude' | 'agy' | 'gemini';
export type EtapaAnalisis = 'preparando' | 'leyendo' | 'validando';
export type EstadoInforme = 'pendiente' | 'analizando' | 'listo' | 'error' | 'aceptado';

export interface ProyectoImportado {
  id: string;
  origen: Origen;
  nombre: string;
  repo: string;
  url: string | null;
  rama: string;
  head: string;
  nota: string | null;
}

export interface ImportacionProyecto extends ProyectoImportado {
  estado: EstadoInforme;
  propietarioLocal?: string;
  agente?: AgenteAnalisis;
  error?: string;
}

export type Colision = { estado: 'existe'; ruta: string; utilizable: boolean };
export type ResultadoImportacion = Colision | { estado: 'importado'; proyecto: Omit<ProyectoImportado, 'nombre' | 'repo'> & { label: string; repo_root: string } };

export type SeccionInforme = { titulo: string | null; puntos: string[]; comandos: string[] };
export type Severidad = 'critico' | 'medio' | 'leve';
export type ClasificacionHallazgo = Severidad | 'sinClasificar';

export interface Hallazgo {
  categoria: string;
  archivo: string;
  linea: number;
  detalle: string;
  severidad?: Severidad | null;
}

export interface Informe {
  resumen: string;
  stack: string[];
  ejecucion: string;
  pruebas: string;
  ejecucion_detalle?: SeccionInforme[];
  pruebas_detalle?: SeccionInforme[];
  hallazgos: Hallazgo[];
  hallazgos_descartados?: number;
  fases: FasePrevista[];
  fases_descartadas?: number;
  motivo_fases?: string | null;
}

export interface Analisis {
  revision: string;
  agente: AgenteAnalisis;
  modelo: string | null;
  head: string;
  informe: Informe;
  fecha_ms?: number | null;
  pruebas_base?: { comando: string | null; resultado: string; evidencia: string | null };
}

export function progresoGit(texto: string): { etapa: string; porcentaje?: number } {
  const partes = /^(.+?)\s*·\s*(\d{1,3})\s*%$/.exec(texto.trim());
  if (!partes) return { etapa: texto.trim() };
  const porcentaje = Number(partes[2]);
  return { etapa: partes[1], porcentaje: porcentaje <= 100 ? porcentaje : undefined };
}

export function tiempoAnalisis(inicio: number, ahora: number): string {
  const segundos = Math.max(0, Math.floor((ahora - inicio) / 1000));
  return [Math.floor(segundos / 60), segundos % 60].map(n => String(n).padStart(2, '0')).join(':');
}

export function urlGithub(valor: string): string | undefined {
  const partes = /^https:\/\/github\.com\/([a-zA-Z0-9][a-zA-Z0-9-]{0,38})\/([a-zA-Z0-9_.-]+)$/.exec(valor.trim());
  if (!partes || partes[1].endsWith('-')) return;
  const repo = partes[2].replace(/\.git$/, '');
  if (!repo || repo.length > 100 || repo.startsWith('-') || ['.', '..', '.git'].includes(repo)) return;
  return `https://github.com/${partes[1]}/${repo}`;
}

export function objetivosSeleccionados(
  fases: FasePrevista[], seleccion: Record<string, boolean>, ediciones: Record<string, string>,
): { objetivos: Record<string, string>; error?: string } {
  const elegidas = fases.filter(fase => Object.hasOwn(seleccion, fase.id) && seleccion[fase.id]);
  const ids = new Set(elegidas.map(fase => fase.id));
  if (!elegidas.length) return { objetivos: {}, error: 'Selecciona al menos una fase.' };
  const pares: [string, string][] = [];
  for (const fase of elegidas) {
    const indice = fases.indexOf(fase);
    const dependencias = fase.depende_de ?? (indice > 0 ? [fases[indice - 1].id] : []);
    if (dependencias.some(id => !ids.has(id))) {
      return { objetivos: {}, error: `Selecciona también las dependencias de «${fase.titulo}».` };
    }
    const objetivo = (Object.hasOwn(ediciones, fase.id) ? ediciones[fase.id] : fase.objetivo ?? '').trim();
    if (!objetivo || [...objetivo].length > 600) return { objetivos: {}, error: 'Cada objetivo necesita entre 1 y 600 caracteres.' };
    pares.push([fase.id, objetivo]);
  }
  return { objetivos: Object.fromEntries(pares) };
}


export function buscarHallazgos(hallazgos: Informe['hallazgos'], filtro: string) {
  const consulta = filtro.trim().toLocaleLowerCase('es-CR');
  return consulta ? hallazgos.filter(h => `${h.categoria} ${h.archivo}:${h.linea} ${h.detalle}`.toLocaleLowerCase('es-CR').includes(consulta)) : hallazgos;
}

export const clasificacionesHallazgos = [
  { id: 'critico', etiqueta: 'Crítico', singular: 'crítico', plural: 'críticos' },
  { id: 'medio', etiqueta: 'Medio', singular: 'medio', plural: 'medios' },
  { id: 'leve', etiqueta: 'Leve', singular: 'leve', plural: 'leves' },
  { id: 'sinClasificar', etiqueta: 'Sin clasificar', singular: 'sin clasificar', plural: 'sin clasificar' },
] as const;

function clasificacionHallazgo(hallazgo: Hallazgo): ClasificacionHallazgo {
  return hallazgo.severidad ?? 'sinClasificar';
}

export function contarHallazgos(hallazgos: Hallazgo[]): Record<ClasificacionHallazgo, number> {
  const conteo = { critico: 0, medio: 0, leve: 0, sinClasificar: 0 };
  for (const hallazgo of hallazgos) conteo[clasificacionHallazgo(hallazgo)]++;
  return conteo;
}

export function hallazgosVisibles(hallazgos: Hallazgo[], busqueda: string, severidad: ClasificacionHallazgo | null) {
  const encontrados = buscarHallazgos(hallazgos, busqueda);
  const grupos = clasificacionesHallazgos.filter(grupo => !severidad || grupo.id === severidad);
  return grupos.flatMap(grupo => encontrados.filter(h => clasificacionHallazgo(h) === grupo.id)
    .map(hallazgo => ({ hallazgo, clasificacion: grupo })));
}

export function alternarFiltroSeveridad(actual: ClasificacionHallazgo | null, pulsado: ClasificacionHallazgo) {
  return actual === pulsado ? null : pulsado;
}

export function agruparHallazgos(hallazgos: Informe['hallazgos'], filtro: string) {
  const visibles = buscarHallazgos(hallazgos, filtro);
  const categorias = new Set(['Error', 'Seguridad', 'Rendimiento', 'Accesibilidad', 'Deuda', ...visibles.map(h => h.categoria)]);
  return [...categorias].map(categoria => ({
    categoria, hallazgos: visibles.filter(h => h.categoria === categoria),
  })).filter(grupo => grupo.hallazgos.length);
}

const comando = /^(?:(?:npm|npx|bun|bunx|cargo|pnpm|yarn|node|make|deno|docker|uv|pip3?|cd)\s|go\s+test(?:\s|$)|(?:python3?|pytest)(?:\s|$))/;
const claveComandos = /^(comandos|commands|scripts)$/i;
const claveSeccion = /^([\p{L}][\p{L}\p{N}_ -]{0,39}):(?:[ \t]+(.*)|[ \t]*)$/u;

function tituloSeccion(clave: string) {
  if (/^limitacion$/i.test(clave.trim())) return 'Limitación';
  return clave.replaceAll('_', ' ').trim().replace(/\b(api|ui|cli|sql)\b/gi, sigla => sigla.toUpperCase())
    .replace(/^./u, letra => letra.toLocaleUpperCase('es-CR'));
}

export function seccionesInforme(texto: string, detalle?: SeccionInforme[]): SeccionInforme[] {
  if (detalle?.length) return detalle.map(seccion => /^limitacion$/i.test(seccion.titulo ?? '')
    ? { ...seccion, titulo: tituloSeccion(seccion.titulo!) } : seccion);
  if (!texto.trim()) return [];
  const secciones: SeccionInforme[] = [];
  let actual: SeccionInforme = { titulo: null, puntos: [], comandos: [] };
  let soloComandos = false;
  let estructurado = false;
  const guardar = () => {
    if (actual.puntos.length || actual.comandos.length) secciones.push(actual);
  };

  for (const original of texto.split(/\r?\n/)) {
    let linea = original.trim().replace(/^[-*]\s+/, '');
    if (!linea) continue;
    const cabecera = comando.test(linea) ? null : claveSeccion.exec(linea);
    if (cabecera) {
      guardar();
      actual = { titulo: tituloSeccion(cabecera[1]), puntos: [], comandos: [] };
      soloComandos = claveComandos.test(cabecera[1].trim());
      estructurado = true;
      linea = cabecera[2]?.trim() ?? '';
    }
    if (!linea) continue;
    if (soloComandos || comando.test(linea)) {
      actual.comandos.push(linea);
      estructurado = true;
    } else actual.puntos.push(linea);
  }

  if (!estructurado) return [{ titulo: null, puntos: [texto], comandos: [] }];
  guardar();
  return secciones;
}

export function recortarComandos(secciones: SeccionInforme[], expandido: boolean) {
  const limite = 5;
  let usados = 0;
  const visibles = secciones.map(seccion => {
    const comandos = expandido ? seccion.comandos : seccion.comandos.slice(0, Math.max(0, limite - usados));
    usados += seccion.comandos.length;
    return { ...seccion, comandos };
  });
  return { visibles, adicionales: Math.max(0, usados - limite) };
}

export function partesConRutas(texto: string) {
  const ruta = /(?<![\p{L}\p{N}:/@])(?:https?:\/\/[^\s<>`"'),;]+|(?:\.{1,2}|~)?\/[\w.-]+(?:\/[\w.-]+)*\/?|[\w.-]+(?:\/[\w.-]+)+\/?|[\w.-]+\.(?:md|mdx|json|jsonc|toml|lock|ya?ml|xml|tsx?|jsx?|mjs|cjs|rs|py|sql|sh|env|svelte|vue|html|css|txt)|Dockerfile|Makefile)(?![\w/-])/gu;
  let inicio = 0;
  const partes: { texto: string; ruta?: true }[] = [];
  for (const coincidencia of texto.matchAll(ruta)) {
    const valor = coincidencia[0].replace(/\.+$/, '');
    // Nombres de tecnologías como «Node.js» o «Vue.js» no son rutas.
    if (/^[A-Z][A-Za-z]*\.js$/.test(valor)) continue;
    if (coincidencia.index > inicio) partes.push({ texto: texto.slice(inicio, coincidencia.index) });
    partes.push({ texto: valor, ruta: true });
    inicio = coincidencia.index + valor.length;
  }
  if (inicio < texto.length) partes.push({ texto: texto.slice(inicio) });
  return partes;
}

export function rechazoFases(informe: Informe): string | undefined {
  const omitidas = informe.fases_descartadas ?? 0;
  const motivo = informe.motivo_fases?.trim();
  if (informe.fases.length || (!omitidas && !motivo)) return;
  const propuestas = omitidas === 1 ? '1 fase' : omitidas > 1 ? `${omitidas} fases` : 'fases';
  if (!motivo) return `El agente propuso ${propuestas}, pero no pasaron la revisión del plan. Este informe se guardó antes de que Quimera registrara el motivo: vuelve a analizar para verlo.`;
  const razon = motivo.replace(/[.!?]$/, '').replace(/^./u, letra => letra.toLocaleLowerCase('es-CR'));
  return `El agente propuso ${propuestas}, pero el plan no pasó la revisión: ${razon}. Vuelve a analizar o elige otro agente.`;
}
