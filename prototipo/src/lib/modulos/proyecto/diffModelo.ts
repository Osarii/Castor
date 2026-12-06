import type { DiffArchivoFase } from '$lib/servicios/objetivos';

type Archivo = Pick<DiffArchivoFase, 'path' | 'patch' | 'added_lines' | 'removed_lines'>;

export function esGenerado(ruta: string) {
  const partes = ruta.split('/');
  const nombre = partes.pop() ?? '';
  return ['package-lock.json', 'bun.lock', 'bun.lockb', 'yarn.lock', 'pnpm-lock.yaml', 'Cargo.lock'].includes(nombre)
    || partes.some(carpeta => ['dist', 'build', 'node_modules', '.serena'].includes(carpeta))
    || nombre.endsWith('.min.js');
}

export function esImagen(ruta: string) {
  return /\.(?:svg|png|jpe?g|gif|webp|avif|ico|bmp|tiff?|heic)$/i.test(ruta);
}

export function esBinario(archivo: Archivo) {
  return /^(?:Binary files .* differ|GIT binary patch)\r?$/m.test(archivo.patch)
    || archivo.patch.startsWith(`${archivo.path} | +? / −? | `)
    || (archivo.added_lines === 0 && archivo.removed_lines === 0 &&
      /\.(?:png|jpe?g|gif|webp|avif|ico|bmp|tiff?|heic|woff2?|ttf|otf|eot|pdf|zip|gz|exe|wasm|mp[34])$/i.test(archivo.path));
}

export function miniaturaSvg(archivo: Archivo & { truncated: boolean }) {
  // El parche de un SVG nuevo conserva el archivo completo, incluso cuando el worktree ya se eliminó.
  if (!archivo.path.toLowerCase().endsWith('.svg') || archivo.truncated ||
      !/^new file mode 100(?:644|755)$/m.test(archivo.patch)) return '';
  const lineas = lineasDiff(archivo.patch);
  const agregadas = lineas.filter(linea => linea.tipo === 'agregada');
  if (!agregadas.length || agregadas.length !== archivo.added_lines || agregadas[0].numero !== 1) return '';
  const svg = agregadas.map(linea => linea.texto.slice(1)).join('\n');
  return `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
}

export function agruparArchivos<T extends Archivo>(archivos: readonly T[]) {
  const carpetas = new Map<string, T[]>();
  const imagenes: T[] = [];
  const generados: T[] = [];
  for (const archivo of archivos) {
    const carpeta = archivo.path.slice(0, Math.max(0, archivo.path.lastIndexOf('/')));
    if (esGenerado(archivo.path)) generados.push(archivo);
    else if (esImagen(archivo.path) || esBinario(archivo)) imagenes.push(archivo);
    else {
      const grupo = carpetas.get(carpeta);
      if (grupo) grupo.push(archivo);
      else carpetas.set(carpeta, [archivo]);
    }
  }
  return { carpetas: [...carpetas].sort(([a], [b]) => a.localeCompare(b, 'es-CR')), imagenes, generados };
}

export type LineaDiff = { numero: number; texto: string; tipo: 'cabecera' | 'contexto' | 'agregada' | 'quitada'; ancla: string };
export type ComentarioDiff = { id: string; archivo: string; ancla: string; texto: string; resuelto: boolean };
export const TANDA_DIFF = 200;

export function indexarComentarios(comentarios: ComentarioDiff[]) {
  const indice = new Map<string, Map<string, ComentarioDiff[]>>();
  for (const comentario of comentarios) {
    let archivo = indice.get(comentario.archivo);
    if (!archivo) indice.set(comentario.archivo, archivo = new Map());
    const linea = archivo.get(comentario.ancla);
    if (linea) linea.push(comentario);
    else archivo.set(comentario.ancla, [comentario]);
  }
  return indice;
}

export function borradorComentarios(titulo: string, comentarios: ComentarioDiff[]) {
  return `Revisa estos comentarios del diff de «${titulo}»:\n\n${comentarios.filter((c) => !c.resuelto).map((c) => `- ${c.archivo}:${c.ancla}: ${c.texto}`).join('\n')}`;
}

export function paginaDiff(patch: string, limite: number) {
  const lineas = lineasDiff(patch);
  return { lineas: lineas.slice(0, limite), total: lineas.length };
}

export function lineasDiff(patch: string): LineaDiff[] {
  let anterior = 0, nueva = 0;
  return patch.split('\n').map((texto, indice) => {
    const cabecera = /^@@ -(\d+)(?:,\d+)? \+(\d+)(?:,\d+)? @@/.exec(texto);
    if (cabecera) { anterior = Number(cabecera[1]); nueva = Number(cabecera[2]); return { numero: indice, texto, tipo: 'cabecera' as const, ancla: `h${indice}` }; }
    if (texto.startsWith('+') && !texto.startsWith('+++')) return { numero: nueva++, texto, tipo: 'agregada' as const, ancla: `n${nueva - 1}` };
    if (texto.startsWith('-') && !texto.startsWith('---')) return { numero: anterior++, texto, tipo: 'quitada' as const, ancla: `a${anterior - 1}` };
    if (texto.startsWith(' ') && anterior) { anterior++; return { numero: nueva++, texto, tipo: 'contexto' as const, ancla: `n${nueva - 1}` }; }
    return { numero: indice, texto, tipo: 'cabecera' as const, ancla: `h${indice}` };
  });
}
