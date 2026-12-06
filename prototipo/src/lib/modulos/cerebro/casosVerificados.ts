import { servicioObjetivos, validarShaGit } from '$lib/servicios/objetivos';
import { gitHead } from '$lib/servicios/vistaFases';

export async function resolverBaseCasos(repo: string, base: string) {
  const commit = base.trim() || (await gitHead(repo)).trim();
  if (!validarShaGit(commit)) throw new Error('No se obtuvo un SHA de Git válido.');
  return commit;
}

export function leerCasosVerificados(proyecto: string, commit: string) {
  return servicioObjetivos.memoria(proyecto, commit);
}
