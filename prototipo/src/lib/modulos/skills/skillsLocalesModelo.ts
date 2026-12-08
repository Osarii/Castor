import type { ArchivoTextoLocal, RevisionCopia } from './seguridadBibliotecaModelo';

export type SkillDetectada = {
  name: string;
  description: string;
  origenes: string[];
  bytesTotales: number;
  sha256Total: string;
  conflicto: boolean;
};

export type SkillActiva = { name: string; sha256Total: string; origen: string };
export type CambioSkillLocal = { name: string; sha256Total: string | null };

export type RespuestaSkillsLocales = {
  proyectoId: string | null;
  skills: SkillDetectada[];
  activas: SkillActiva[];
  problemas: string[];
  agentes: string[];
  seguridad?: { revisiones: RevisionCopia[]; archivosTexto: ArchivoTextoLocal[] };
};

export function validarSkillsLocales(valor: unknown): RespuestaSkillsLocales {
  const v = valor as Partial<RespuestaSkillsLocales> | null;
  const textos = (lista: unknown) => Array.isArray(lista) && lista.every(x => typeof x === 'string');
  const skill = (s: SkillActiva | SkillDetectada) => s && typeof s.name === 'string'
    && typeof s.sha256Total === 'string';
  if (!v || (v.proyectoId !== null && typeof v.proyectoId !== 'string')
    || !Array.isArray(v.skills) || !v.skills.every(s => skill(s) && typeof s.description === 'string'
      && textos(s.origenes) && typeof s.bytesTotales === 'number' && typeof s.conflicto === 'boolean')
    || !Array.isArray(v.activas) || !v.activas.every(s => skill(s) && typeof s.origen === 'string')
    || !textos(v.problemas) || !textos(v.agentes)) {
    throw new Error('La respuesta de skills locales no es válida.');
  }
  return v as RespuestaSkillsLocales;
}

export function filasSkillsLocales(respuesta: RespuestaSkillsLocales) {
  const activas = new Map(respuesta.activas.map(s => [s.name.toLowerCase(), s]));
  const detectadas = respuesta.skills.map(skill => {
    const clave = skill.name.toLowerCase();
    const activa = activas.get(clave);
    activas.delete(clave);
    return { name: skill.name, skill, activa };
  });
  return [
    ...detectadas,
    ...Array.from(activas.values(), activa => ({ name: activa.name, skill: undefined, activa })),
  ];
}

export function cambiosActivarTodas(respuesta: RespuestaSkillsLocales): CambioSkillLocal[] {
  const bloqueadas = new Set(respuesta.seguridad?.revisiones
    .filter(copia => copia.tipo === 'skills' && copia.bloqueada)
    .map(copia => copia.nombre.toLowerCase()));
  return filasSkillsLocales(respuesta).flatMap(({ skill, activa }) =>
    !skill || skill.conflicto || bloqueadas.has(skill.name.toLowerCase()) || activa?.sha256Total === skill.sha256Total
      ? [] : [{ name: skill.name, sha256Total: skill.sha256Total }],
  );
}
