const conflictos = new Set(['DD', 'AU', 'UD', 'UA', 'DU', 'AA', 'UU']);
const etiquetas: Record<string, string> = {
  A: 'Agregado',
  C: 'Copiado',
  D: 'Eliminado',
  M: 'Modificado',
  R: 'Renombrado',
  T: 'Tipo cambiado',
};

/** Git porcelain v1: primera columna del índice, segunda del árbol de trabajo. */
export function etiquetaEstadoGit(estado: string): string {
  if (estado === '??') return 'Sin seguimiento';
  if (estado === '!!') return 'Ignorado';
  if (conflictos.has(estado)) return 'En conflicto';

  const [indice, proyecto] = [...estado].map(codigo => codigo === ' ' ? '' : etiquetas[codigo] ?? 'Estado desconocido');
  if (indice && proyecto) return `Índice: ${indice} · Proyecto: ${proyecto}`;
  if (indice) return `Índice: ${indice}`;
  return proyecto || 'Estado desconocido';
}
