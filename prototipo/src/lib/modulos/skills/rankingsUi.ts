import type { NombreIcono } from '$lib/iconos';
import {
  nombreTipo,
  tiposExtra,
  tiposPrincipales,
  type TipoElemento,
} from './catalogoModelo';
import type { TipoRanking } from './rankingsModelo';

const ORDEN_TIPOS: readonly TipoElemento[] = [
  ...tiposPrincipales.map(t => t.id),
  ...tiposExtra.map(t => t.id),
];

export function iconoListaRanking(lista: TipoRanking): NombreIcono {
  switch (lista) {
    case 'dia':
      return 'fijar';
    case 'semana':
      return 'cal';
    case 'subida':
      return 'onda';
    case 'instalados':
      return 'descargar';
  }
}

export function inicialesEmpresa(nombre: string): string {
  const partes = nombre
    .trim()
    .split(/[\s/_-]+/)
    .map(p => p.replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, ''))
    .filter(Boolean);
  if (partes.length === 0) return '?';
  if (partes.length === 1) {
    return Array.from(partes[0]).slice(0, 2).join('').toUpperCase();
  }
  const primera = Array.from(partes[0])[0] ?? '';
  const segunda = Array.from(partes[1])[0] ?? '';
  return `${primera}${segunda}`.toUpperCase() || '?';
}

export function tiposFiltroRanking(
  disponibles: readonly TipoElemento[],
): { id: TipoElemento; nombre: string }[] {
  const conjunto = new Set<TipoElemento>(disponibles);
  const ordenados: TipoElemento[] = [];
  for (const tipo of ORDEN_TIPOS) {
    if (conjunto.has(tipo)) {
      ordenados.push(tipo);
      conjunto.delete(tipo);
    }
  }
  for (const restante of conjunto) {
    ordenados.push(restante);
  }
  return ordenados.map(id => ({ id, nombre: nombreTipo(id) }));
}

export function esErrorSinConexion(mensaje: string, sinConexionNavegador: boolean): boolean {
  if (sinConexionNavegador) return true;
  const texto = mensaje.toLowerCase();
  return (
    texto.includes('sin conexión') ||
    texto.includes('sin conexion') ||
    texto.includes('no se pudo conectar') ||
    texto.includes('offline')
  );
}
