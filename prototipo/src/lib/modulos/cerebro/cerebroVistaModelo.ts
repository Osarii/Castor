import { validarShaGit } from '$lib/modulos/persistente/modelo';

export function baseCasos(...candidatas: (string | undefined)[]): string {
  return candidatas.map(base => base?.trim() ?? '').find(validarShaGit) ?? '';
}

export function permiteLeerHead(repo: string, referencia: string | undefined): boolean {
  const nombre = referencia?.trim();
  return !!repo && (!nombre || nombre === 'HEAD');
}

export function coincideConsulta(consulta: string, ...campos: string[]): boolean {
  const normalizar = (texto: string) => texto.toLocaleLowerCase('es-CR').normalize('NFD').replace(/\p{Diacritic}/gu, '');
  return normalizar(campos.join(' ')).includes(normalizar(consulta.trim()));
}

export function filaActual<T extends { id: string }>(filas: readonly T[], seleccion?: string): T | undefined {
  return filas.find(fila => fila.id === seleccion) ?? filas[0];
}
