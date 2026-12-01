export interface Relacion { desde: string; hacia: string; tipo: 'import' | 'use' | 'mod' }
export interface Indice {
  commit: string; archivos: string[]; relaciones: Relacion[];
  parcial: boolean; omitidos: number; sin_resolver: number;
}
export interface Directorio { activo: boolean; indice: Indice | null }
export function filtrarArchivos(indice: Indice, busqueda: string): string[] {
  const texto = busqueda.trim().toLocaleLowerCase('es');
  return indice.archivos.filter(p => p.toLocaleLowerCase('es').includes(texto));
}
export function relacionesArchivo(indice: Indice, archivo: string) {
  return indice.relaciones.filter(r => r.desde === archivo || r.hacia === archivo);
}
export function agruparArchivos(archivos: string[]) {
  const carpetas = new Map<string, string[]>();
  for (const ruta of archivos) {
    const corte = ruta.lastIndexOf('/');
    const carpeta = corte < 0 ? '' : ruta.slice(0, corte);
    const grupo = carpetas.get(carpeta) ?? [];
    grupo.push(ruta);
    carpetas.set(carpeta, grupo);
  }
  return Array.from(carpetas, ([carpeta, rutas]) => ({ carpeta, rutas }));
}
