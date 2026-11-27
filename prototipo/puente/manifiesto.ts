// Generador de manifiestos de misión para Fiber a partir de la plantilla E2E_MANIFEST_006.
import { readFileSync } from 'node:fs';

export const MAX_OBJETIVO_MANIFIESTO = 1200;

export type AsignacionManifiesto = {
  id: string;
  agent: 'codex' | 'antigravity';
  write_scope: string[];
};

export type ManifiestoMision = {
  schema?: string;
  name?: string;
  project: {
    id: string;
    repo: string;
    base_commit: string;
    test_command?: string;
    base_branch?: string;
  };
  objective: string;
  assignments: AsignacionManifiesto[];
  authorized_files: string[];
  [clave: string]: unknown;
};

export type ParametrosManifiesto = {
  proyectoId: string;
  repoPath: string;
  baseCommit: string;
  objetivo: string;
  nombreTrabajo: string;
};

/** Convierte un título o identificador en un slug ASCII seguro para nombres de archivo. */
export function slugDesdeTexto(texto: string): string {
  const limpio = (texto ?? '')
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 32)
    .replace(/-+$/g, '');
  return limpio || 'trabajo';
}

/** Limpia y limita el objetivo a un máximo de 1200 caracteres. */
export function normalizarObjetivo(objetivo: string): string {
  const limpio = (objetivo ?? '').trim().replace(/\s+/g, ' ');
  if (!limpio) throw new Error('El objetivo del manifiesto no puede estar vacío.');
  if (limpio.length <= MAX_OBJETIVO_MANIFIESTO) return limpio;
  const corte = limpio.slice(0, MAX_OBJETIVO_MANIFIESTO);
  const ultimoEspacio = corte.lastIndexOf(' ');
  return ultimoEspacio > MAX_OBJETIVO_MANIFIESTO - 80 ? corte.slice(0, ultimoEspacio).trim() : corte;
}

/**
 * Genera un manifiesto nuevo clonando la plantilla y reemplazando proyecto,
 * commit base, objetivo (máx. 1200), asignaciones genéricas y archivos autorizados.
 */
export function generarManifiestoDesdeObjeto(
  plantilla: Record<string, unknown>,
  params: ParametrosManifiesto
): ManifiestoMision {
  const copia = JSON.parse(JSON.stringify(plantilla)) as ManifiestoMision;
  const slug = slugDesdeTexto(params.nombreTrabajo);
  const objetivo = normalizarObjetivo(params.objetivo);

  const archivosCodex = [`src/${slug}-nucleo.js`, `tests/${slug}-nucleo.test.js`];
  const archivosAntigravity = [`src/${slug}-extras.js`, `tests/${slug}-extras.test.js`];

  copia.name = `Quimera · ${slug}`;
  copia.project = {
    ...(copia.project ?? {}),
    id: params.proyectoId,
    repo: params.repoPath,
    base_commit: params.baseCommit,
  };
  copia.objective = objetivo;
  copia.assignments = [
    {
      id: `codex-${slug}-nucleo`,
      agent: 'codex',
      write_scope: archivosCodex,
    },
    {
      id: `antigravity-${slug}-extras`,
      agent: 'antigravity',
      write_scope: archivosAntigravity,
    },
  ];
  copia.authorized_files = [...archivosCodex, ...archivosAntigravity];

  return copia;
}

/** Carga la plantilla JSON desde disco y genera el manifiesto del lanzamiento. */
export function generarManifiestoDesdeArchivo(
  rutaPlantilla: string,
  params: ParametrosManifiesto
): ManifiestoMision {
  const contenido = readFileSync(rutaPlantilla, 'utf8');
  const plantilla = JSON.parse(contenido) as Record<string, unknown>;
  return generarManifiestoDesdeObjeto(plantilla, params);
}
